//! When the tracks a recording left as WAV are kept as FLAC (D278, #1215), tried with a program played here: a script that
//! does what `contracts/recording/v1`, *Keeping later*, says of `kitokey-capture keep`; then with that program itself, where
//! it is built (`real_`). No sound, no device.
#![cfg(unix)]

mod shell_sources;

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard,
        atomic::{AtomicBool, AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use kitokey_shell::keeping::Keeping;

/// One at a time: a script still open for writing in one thread while another starts a program cannot be run.
static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// What the program played here does with each WAV once it has begun, `$wav` and `$flac` its files.
const KEEPS: &str = r#"mv "$wav" "$flac""#;
/// It works until it is told to stop, then leaves the track as it was, as the contract says; told once, it keeps the next
/// time. Never told, it fails after eight seconds: a test that waits for its end fails, and does not hang.
const LONG: &str = r#"if [ -e "$2/../stopped-once" ]; then mv "$wav" "$flac"; else
  : > "$flac.part"; (sleep 8; kill $$) > /dev/null 2>&1 & end=$!; read line; kill $end; echo "told $line" >> "$2/../ran"; rm "$flac.part"; : > "$2/../stopped-once"; exit 0; fi"#;

struct Tried {
    _one: MutexGuard<'static, ()>,
    root: tempfile::TempDir,
    keeping: Keeping,
    busy: AtomicBool,
}

impl Tried {
    fn new(does: &str) -> Tried {
        let one = ONE_AT_A_TIME.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        let root = tempfile::tempdir().unwrap();
        fs::create_dir(root.path().join("sessions")).unwrap();
        let program = root.path().join("kitokey-capture");
        fs::write(
            &program,
            format!(
                "#!/bin/sh\necho \"$*\" >> \"$2/../ran\"\nfor wav in \"$2\"/*/*.wav; do\n[ -e \"$wav\" ] || continue\nflac=\"${{wav%.wav}}.flac\"\n{does}\ndone\n"
            ),
        )
        .unwrap();
        fs::set_permissions(&program, fs::Permissions::from_mode(0o755)).unwrap();
        Tried {
            _one: one,
            root,
            keeping: Keeping::default(),
            busy: AtomicBool::new(false),
        }
    }

    fn sessions(&self) -> PathBuf {
        self.root.path().join("sessions")
    }

    /// A meeting of `form`, its end said or not, holding `files`.
    fn meeting(&self, name: &str, form: &str, stopped: bool, files: &[&str]) -> PathBuf {
        let folder = self.sessions().join(name);
        fs::create_dir(&folder).unwrap();
        let end = if stopped { r#","stopped":"2026-12-26T10:01:00+01:00""# } else { "" };
        let said = format!(
            r#"{{"contract":"session-audio/{form}","started":"2026-12-26T10:00:00+01:00"{end},"tracks":{{"local":{{"device":"Mic"}}}}}}"#
        );
        fs::write(folder.join("session.json"), said).unwrap();
        for file in files {
            fs::write(folder.join(file), "sound").unwrap();
        }
        folder
    }

    fn take_up(&self) {
        let program = self.root.path().join("kitokey-capture");
        self.keeping
            .take_up(&program, &|| self.sessions(), &|| self.busy.load(Ordering::SeqCst));
    }

    /// Each time the program was started, and each order it was told.
    fn ran(&self) -> Vec<String> {
        let said = fs::read_to_string(self.root.path().join("ran")).unwrap_or_default();
        said.lines()
            .map(|line| line.replace(self.sessions().to_str().unwrap(), "<sessions>"))
            .collect()
    }
}

/// Waits for what is to come, ten seconds at most: past them the test has failed.
fn until(what: &str, holds: impl Fn() -> bool) {
    let end = Instant::now() + Duration::from_secs(10);
    while !holds() {
        assert!(Instant::now() < end, "still waited for: {what}");
        thread::sleep(Duration::from_millis(10));
    }
}

fn holds(folder: &Path, files: [&str; 3]) -> [bool; 3] {
    files.map(|file| folder.join(file).exists())
}

const FILES: [&str; 3] = ["local.wav", "local.flac", "local.flac.part"];

#[test]
fn a_track_left_as_wav_is_kept_once_nothing_is_under_way() {
    let tried = Tried::new(KEEPS);
    let folder = tried.meeting("a", "v3", true, &["local.wav"]);
    tried.busy.store(true, Ordering::SeqCst);
    thread::scope(|scope| {
        let taken = scope.spawn(|| tried.take_up());
        thread::sleep(Duration::from_millis(900));
        let (early, ended) = (tried.ran(), taken.is_finished());
        tried.busy.store(false, Ordering::SeqCst);
        taken.join().unwrap();
        assert!(early.is_empty(), "started while work was under way: {early:?}");
        assert!(!ended, "the track was given up while work was under way");
    });
    assert_eq!(tried.ran(), ["keep <sessions>"]);
    assert_eq!(holds(&folder, FILES), [false, true, false]);
}

#[test]
fn work_that_starts_stops_it_at_once_and_it_is_taken_up_after() {
    let tried = Tried::new(LONG);
    let folder = tried.meeting("a", "v3", true, &["local.wav"]);
    thread::scope(|scope| {
        let taken = scope.spawn(|| tried.take_up());
        until("the FLAC begun", || folder.join("local.flac.part").exists());
        tried.busy.store(true, Ordering::SeqCst);
        let asked = Instant::now();
        until("the program told to stop", || tried.ran().contains(&"told stop".to_string()));
        assert!(asked.elapsed() < Duration::from_secs(1), "told after {:?}", asked.elapsed());
        thread::sleep(Duration::from_millis(900));
        let meanwhile = (tried.ran().len(), holds(&folder, FILES));
        tried.busy.store(false, Ordering::SeqCst);
        taken.join().unwrap();
        assert_eq!(
            meanwhile,
            (2, [true, false, false]),
            "the track is left as it was until the work is over"
        );
    });
    assert_eq!(tried.ran(), ["keep <sessions>", "told stop", "keep <sessions>"]);
    assert_eq!(holds(&folder, FILES), [false, true, false]);
}

#[test]
fn nothing_is_started_where_no_track_is_left() {
    let tried = Tried::new(KEEPS);
    tried.meeting("before-flac", "v2", true, &["local.wav"]);
    tried.meeting("ended-by-a-crash", "v3", false, &["local.wav"]);
    tried.meeting("kept", "v3", true, &["local.flac"]);
    tried.meeting("freed", "v3", true, &[]);
    fs::create_dir(tried.sessions().join("no-meeting")).unwrap();
    fs::write(tried.sessions().join("no-meeting/local.wav"), "sound").unwrap();
    tried.take_up();
    assert_eq!(tried.ran(), [""; 0]);
    // The one side of the call left is enough.
    tried.meeting("left", "v3", true, &["local.flac", "remote.wav"]);
    tried.take_up();
    assert_eq!(tried.ran(), ["keep <sessions>"]);
}

#[test]
fn a_track_it_could_not_keep_is_not_tried_again_and_again() {
    // Its FLAC could not be made: it ends well, the WAV there. Then it fails, then it is not there.
    // Started a third time, it takes the WAV away: tried again and again, this test ends all the same.
    let third = r#"[ "$(wc -l < "$2/../ran")" -lt 3 ] || rm "$wav""#;
    for does in [third, "exit 1"] {
        let tried = Tried::new(does);
        tried.meeting("a", "v3", true, &["local.wav"]);
        tried.take_up();
        assert_eq!(tried.ran(), ["keep <sessions>"], "{does}");
    }
    let tried = Tried::new(KEEPS);
    let folder = tried.meeting("a", "v3", true, &["local.wav"]);
    fs::remove_file(tried.root.path().join("kitokey-capture")).unwrap();
    tried.take_up();
    assert_eq!(holds(&folder, FILES), [true, false, false]);
}

#[test]
fn whoever_deletes_the_audio_waits_for_its_end_and_nothing_comes_back() {
    let tried = Tried::new(LONG);
    let folder = tried.meeting("a", "v3", true, &["local.wav"]);
    thread::scope(|scope| {
        let taken = scope.spawn(|| tried.take_up());
        until("the FLAC begun", || folder.join("local.flac.part").exists());
        let held = tried.keeping.held();
        // Its end was waited for: what the folder holds now is all there is to delete.
        let found = holds(&folder, FILES);
        let told = tried.ran();
        thread::sleep(Duration::from_millis(900));
        let during = tried.ran().len();
        fs::remove_file(folder.join("local.wav")).unwrap();
        drop(held);
        taken.join().unwrap();
        assert_eq!(told, ["keep <sessions>", "told stop"]);
        assert_eq!(found, [true, false, false]);
        assert_eq!(during, 2, "started again while the audio was being deleted");
    });
    assert_eq!(holds(&folder, FILES), [false; 3], "a file came back");
}

#[test]
fn the_audio_deleted_the_tracks_of_the_others_are_kept_undisturbed() {
    // It works for a second, listening for an order meanwhile.
    let tried = Tried::new(
        r#"exec 3<&0; (read line <&3; echo "told $line" >> "$2/../ran") > /dev/null 2>&1 & hears=$!; sleep 1; kill $hears; mv "$wav" "$flac""#,
    );
    let folder = tried.meeting("a", "v3", true, &["local.wav"]);
    drop(tried.keeping.held());
    tried.take_up();
    assert_eq!(tried.ran(), ["keep <sessions>"], "still giving way to a deletion that is over");
    assert_eq!(holds(&folder, FILES), [false, true, false]);
}

#[test]
fn a_program_deaf_to_its_order_is_ended_before_the_audio_is_deleted_and_the_rest_is_taken_up() {
    // Told to stop, it goes on, and would put its FLAC in place later. Never told, it fails after eight seconds, as LONG does.
    // Started again, it keeps what is left.
    let tried = Tried::new(
        r#"if [ -e "$2/../deaf-once" ]; then mv "$wav" "$flac"; else
  : > "$2/../deaf-once"; : > "$flac.part"; (sleep 8; kill $$) > /dev/null 2>&1 & end=$!; read line; kill $end; sleep 8; mv "$flac.part" "$flac"; fi"#,
    );
    let folder = tried.meeting("a", "v3", true, &["local.wav"]);
    let other = tried.meeting("b", "v3", true, &["local.wav"]);
    thread::scope(|scope| {
        let taken = scope.spawn(|| tried.take_up());
        until("the FLAC begun", || folder.join("local.flac.part").exists());
        let asked = Instant::now();
        let held = tried.keeping.held();
        let waited = asked.elapsed();
        for file in ["local.wav", "local.flac.part"] {
            fs::remove_file(folder.join(file)).unwrap();
        }
        drop(held);
        taken.join().unwrap();
        assert!(waited < Duration::from_secs(7), "the deletion waited {waited:?}");
        thread::sleep(Duration::from_secs(9).saturating_sub(asked.elapsed()));
    });
    assert_eq!(holds(&folder, FILES), [false; 3], "a file came back");
    assert_eq!(holds(&other, FILES), [false, true, false], "the other meeting's track was given up");
}

/// Each of the shell's deletions of audio holds the keeping off before it lists what goes: a FLAC put in place after the
/// list was made would come back (`recording/v1`). Read from the source: a test cannot make that race happen at will.
#[test]
fn each_deletion_of_audio_holds_the_keeping_off_before_it_lists_the_files() {
    let source = shell_sources::shell();
    let mut deletions = Vec::new();
    for (at, _) in source.match_indices("trash::delete_all(&gone)") {
        let from = source[..at].rfind("\nfn ").unwrap() + 1;
        let body = &source[from..at];
        let name = &body[3..body.find('(').unwrap()];
        let held = body
            .find("let _held = shell.keeping.held();")
            .unwrap_or_else(|| panic!("{name} deletes audio while it may be kept"));
        let listed = body
            .rfind("sessions::audio_of(")
            .or(body.rfind("let gone = sessions::expired_audio("))
            .unwrap();
        assert!(held < listed, "{name} lists the files, then stops what may add one");
        deletions.push(name.to_string());
    }
    assert_eq!(deletions, ["freed", "expire"]);
}

/// The program itself: the one `KITOKEY_CAPTURE` names, else the one capture's build leaves beside this module.
fn real() -> Option<PathBuf> {
    let named = std::env::var_os("KITOKEY_CAPTURE").map(PathBuf::from);
    let beside = || Path::new(env!("CARGO_MANIFEST_DIR")).join("../capture/target/debug/kitokey-capture");
    let program = named.unwrap_or_else(beside);
    if !program.exists() {
        eprintln!("NOT RUN: kitokey-capture is not built, the keeping is not tried with it");
        return None;
    }
    Some(program)
}

/// A track of `seconds`, mono, 24 bits, 48 kHz: a tone and a little noise, so that compressing it takes work.
fn wav(file: &Path, seconds: u32) {
    let length = 3 * 48_000 * seconds;
    let mut bytes = Vec::with_capacity(44 + length as usize);
    bytes.extend(b"RIFF");
    bytes.extend((36 + length).to_le_bytes());
    bytes.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    bytes.extend(48_000u32.to_le_bytes());
    bytes.extend(144_000u32.to_le_bytes());
    bytes.extend(b"\x03\0\x18\0data");
    bytes.extend(length.to_le_bytes());
    let mut noise = 1u32;
    for at in 0..48_000 * seconds {
        noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let sample = ((at as f32 * 0.05).sin() * 3e6) as i32 + (noise >> 18) as i32;
        bytes.extend(&sample.to_le_bytes()[..3]);
    }
    fs::write(file, bytes).unwrap();
}

/// What the folder holds beside its `session.json`.
fn tracks(folder: &Path) -> Vec<String> {
    let names = fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap());
    let mut names: Vec<String> = names.filter(|name| name != "session.json").collect();
    names.sort();
    names
}

#[test]
fn real_work_that_starts_stops_it_every_track_whole_and_it_is_taken_up_after() {
    let Some(program) = real() else { return };
    let tried = Tried::new("");
    let folder = tried.meeting("a", "v3", true, &[]);
    for track in ["local.wav", "remote.wav"] {
        wav(&folder.join(track), 120);
    }
    let busy = || tried.busy.load(Ordering::SeqCst);
    thread::scope(|scope| {
        let taken = scope.spawn(|| tried.keeping.take_up(&program, &|| tried.sessions(), &busy));
        until("the FLAC begun", || folder.join("local.flac.part").exists());
        tried.busy.store(true, Ordering::SeqCst);
        until("the program stopped", || tracks(&folder) == ["local.wav", "remote.wav"]);
        thread::sleep(Duration::from_millis(900));
        let meanwhile = (tracks(&folder), taken.is_finished());
        tried.busy.store(false, Ordering::SeqCst);
        taken.join().unwrap();
        assert_eq!(meanwhile, (vec!["local.wav".into(), "remote.wav".into()], false));
    });
    assert_eq!(tracks(&folder), ["local.flac", "remote.flac"]);
}

#[test]
fn real_audio_deleted_while_it_is_kept_never_comes_back_and_the_rest_is_kept() {
    let Some(program) = real() else { return };
    let tried = Tried::new("");
    let folder = tried.meeting("a", "v3", true, &[]);
    let other = tried.meeting("b", "v3", true, &[]);
    wav(&folder.join("local.wav"), 120);
    wav(&other.join("local.wav"), 1);
    thread::scope(|scope| {
        let taken = scope.spawn(|| tried.keeping.take_up(&program, &|| tried.sessions(), &|| false));
        until("the FLAC begun", || folder.join("local.flac.part").exists());
        let held = tried.keeping.held();
        let found = tracks(&folder);
        for track in &found {
            fs::remove_file(folder.join(track)).unwrap();
        }
        thread::sleep(Duration::from_millis(900));
        let during = (tracks(&folder), tracks(&other));
        drop(held);
        taken.join().unwrap();
        assert_eq!(found, ["local.wav"], "listed before the program had ended");
        assert_eq!(during, (vec![], vec!["local.wav".into()]), "it works while audio is deleted");
    });
    assert_eq!(tracks(&folder), [""; 0], "a file came back");
    assert_eq!(tracks(&other), ["local.flac"]);
}

#[test]
fn real_a_track_no_flac_can_be_made_of_is_not_tried_again_and_again() {
    let Some(program) = real() else { return };
    let tried = Tried::new("");
    let folder = tried.meeting("a", "v3", true, &["local.wav"]);
    let none = tempfile::tempdir().unwrap();
    // Asked where the meetings are twice a try: past the first, nowhere, so that this test ends all the same.
    let asked = AtomicUsize::new(0);
    let sessions = || match asked.fetch_add(1, Ordering::SeqCst) {
        0 | 1 => tried.sessions(),
        _ => none.path().into(),
    };
    tried.keeping.take_up(&program, &sessions, &|| false);
    assert_eq!(asked.load(Ordering::SeqCst), 2, "tried again");
    assert_eq!(tracks(&folder), ["local.wav"]);
}
