//! « Vérifier le son » (D88), tried with a program played here: a script that says what
//! `contracts/recording/v1`'s `listen` says. No sound, no device, nobody heard.
#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    sync::Mutex,
    time::{Duration, Instant},
};

use kitokey_shell::sound_check::{Heard, SoundCheck};

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

/// Held across every script written and every program started here: a program started while
/// another thread's script is open for writing inherits that descriptor until it execs, and the
/// script then cannot be run — "text file busy" (ETXTBSY, the fork/exec race). A test that fails
/// does not poison it for the others.
fn spawning() -> std::sync::MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The program played here, given what `listen` is given. One at a time: a script still open for
/// writing in one thread while another starts a program cannot be run — "text file busy".
fn played(folder: &Path, script: &str, microphone: Option<&str>) -> SoundCheck {
    let _held = spawning();
    let path = folder.join("kitokey-capture");
    fs::write(&path, format!("#!/bin/bash\nhere=$(dirname \"$0\")\n{script}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    SoundCheck::start(&path, microphone).unwrap()
}

/// What the check has heard once `until` holds, or after three seconds.
fn once(check: &SoundCheck, until: impl Fn(&Heard) -> bool) -> Heard {
    let given = Instant::now();
    loop {
        let heard = check.now();
        if until(&heard) || given.elapsed() > Duration::from_secs(3) {
            return heard;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_check_listens_and_says_each_device_its_level_and_a_headset_then_stops_as_asked() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(
        folder.path(),
        r#"printf '%s\n' "$*" > "$here/args"
echo '{"event":"device","source":"me","device":"AirPods Pro","headset":true}'
echo '{"event":"device","source":"others","device":"AirPods Pro"}'
echo '{"event":"level","source":"me","level":0.61}'
echo '{"event":"level","source":"others","level":0.38}'
read line
echo "$line" > "$here/told""#,
        Some("bluez_input.unknown#3f6a"),
    );
    let heard = once(&check, |heard| heard.levels[1] > 0.0);
    assert_eq!(heard.devices, [Some("AirPods Pro".into()), Some("AirPods Pro".into())]);
    assert_eq!(heard.levels, [0.61, 0.38]);
    assert!(heard.headset, "the Bluetooth sentence is owed");
    assert_eq!(heard.failed, None);
    let asked = Instant::now();
    check.stop();
    assert!(asked.elapsed() < Duration::from_secs(1), "{:?}", asked.elapsed());
    assert_eq!(
        fs::read_to_string(folder.path().join("args")).unwrap(),
        "listen --microphone bluez_input.unknown#3f6a\n"
    );
    assert_eq!(fs::read_to_string(folder.path().join("told")).unwrap(), "stop\n");
}

#[test]
fn no_headset_is_said_unless_capture_says_one() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(
        folder.path(),
        r#"[ "$*" = listen ] || exit 9
echo '{"event":"device","source":"me","device":"Digital Microphone","headset":false}'
echo '{"event":"device","source":"others","device":"Speaker","headset":true}'
echo '{"event":"level","source":"me","level":0.2}'
read line"#,
        None,
    );
    let heard = once(&check, |heard| heard.levels[0] > 0.0);
    assert!(!heard.ended && heard.failed.is_none(), "{heard:?}");
    // `others`' is no microphone's: only `me`'s says the panel's sentence.
    assert!(!heard.headset, "{heard:?}");
    check.stop();
}

#[test]
fn a_source_that_could_not_be_opened_is_said_unavailable() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(
        folder.path(),
        r#"echo '{"event":"unavailable","source":"me","reason":"the system names no default device"}'
echo '{"event":"device","source":"others","device":"Speaker"}'
read line"#,
        None,
    );
    let heard = once(&check, |heard| heard.devices[1].is_some());
    assert_eq!(heard.unavailable, [true, false]);
    assert_eq!(heard.devices, [None, Some("Speaker".into())]);
    check.stop();
}

#[test]
fn the_test_sound_is_heard_when_the_meeting_s_side_rises_above_silence_after_it_was_asked() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(
        folder.path(),
        r#"echo '{"event":"device","source":"others","device":"Speaker"}'
while ! read -t 0.05 line; do
  if [ -e "$here/loud" ]; then level=0.8; else level=0.1; fi
  echo '{"event":"level","source":"others","level":'$level'}'
done"#,
        None,
    );
    let heard = once(&check, |heard| heard.levels[1] > 0.0);
    assert_eq!(heard.test, None, "no test sound asked yet");
    check.mark();
    let heard = once(&check, |heard| heard.test.is_some());
    assert_eq!(heard.test, Some(false), "under silence's threshold: not heard");
    fs::write(folder.path().join("loud"), "").unwrap();
    assert_eq!(once(&check, |heard| heard.test == Some(true)).test, Some(true));
    // Asked again: what was heard before counts for nothing.
    fs::remove_file(folder.path().join("loud")).unwrap();
    std::thread::sleep(Duration::from_millis(150));
    check.mark();
    std::thread::sleep(Duration::from_millis(200));
    assert_eq!(check.now().test, Some(false));
    check.stop();
}

#[test]
fn a_check_that_cannot_listen_says_its_program_s_sentence() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(
        folder.path(),
        r#"echo "kitokey-capture: no source could be opened: nothing to listen to" >&2
exit 1"#,
        None,
    );
    let heard = once(&check, |heard| heard.ended);
    assert!(heard.ended);
    // Its sentence is the log's, never the page's: the panel says its own.
    assert!(serde_json::to_value(&heard).unwrap().get("failed").is_none());
    assert_eq!(
        heard.failed.as_deref(),
        Some("kitokey-capture: no source could be opened: nothing to listen to")
    );
    check.stop();
}

/// A program that says its sentence and fails, while a child of its own keeps its streams open until
/// `close` is there, or the folder gone: the order a loaded machine gives by chance (#916).
const ENDS_BEFORE_ITS_STREAMS: &str = r#"echo $$ > "$here/pid"
echo "kitokey-capture: no source could be opened: nothing to listen to" >&2
(while [ -d "$here" ] && [ ! -e "$here/close" ]; do sleep 0.02; done) &
exit 1"#;

/// Returns once the program that wrote its number in `folder` has ended, not yet waited for.
fn ended(folder: &Path) {
    let given = Instant::now();
    let state = || {
        let pid = fs::read_to_string(folder.join("pid")).ok()?;
        let stat = fs::read_to_string(format!("/proc/{}/stat", pid.trim())).ok()?;
        stat.rsplit(')').next()?.trim().chars().next()
    };
    while state() != Some('Z') {
        assert!(given.elapsed() < Duration::from_secs(3), "the program has not ended");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_check_is_said_ended_only_once_all_its_program_said_is_read() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(folder.path(), ENDS_BEFORE_ITS_STREAMS, None);
    ended(folder.path());
    let seen = Instant::now();
    let heard = check.now();
    assert!(!heard.ended && heard.failed.is_none(), "its streams are still open: {heard:?}");
    fs::write(folder.path().join("close"), "").unwrap();
    let heard = once(&check, |heard| heard.ended);
    // Said as its streams close, not at the second they are waited for at most, counted from its end first seen.
    assert!(seen.elapsed() < Duration::from_secs(1), "said {:?} after its end", seen.elapsed());
    assert_eq!(
        heard.failed.as_deref(),
        Some("kitokey-capture: no source could be opened: nothing to listen to")
    );
    check.stop();
}

/// Its output closes first; its sentence comes later on its error stream, after another line and before a blank one.
const SAYS_ITS_SENTENCE_LAST: &str = r#"echo $$ > "$here/pid"
echo "a line before" >&2
(exec >&-; while [ -d "$here" ] && [ ! -e "$here/close" ]; do sleep 0.02; done
echo "kitokey-capture: no source could be opened: nothing to listen to" >&2
echo "" >&2) &
exit 1"#;

#[test]
fn a_check_is_said_ended_with_the_last_line_said_after_its_output_closed() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(folder.path(), SAYS_ITS_SENTENCE_LAST, None);
    ended(folder.path());
    std::thread::sleep(Duration::from_millis(100));
    let heard = check.now();
    assert!(!heard.ended && heard.failed.is_none(), "its error stream is still open: {heard:?}");
    fs::write(folder.path().join("close"), "").unwrap();
    let heard = once(&check, |heard| heard.ended);
    assert_eq!(
        heard.failed.as_deref(),
        Some("kitokey-capture: no source could be opened: nothing to listen to")
    );
    check.stop();
}

/// Its error stream closes first; a device is said later on its output.
const SAYS_A_DEVICE_LAST: &str = r#"echo $$ > "$here/pid"
echo "kitokey-capture: no source could be opened: nothing to listen to" >&2
(exec 2>&-; while [ -d "$here" ] && [ ! -e "$here/close" ]; do sleep 0.02; done
echo '{"event":"device","source":"others","device":"Speaker"}') &
exit 1"#;

#[test]
fn a_check_is_said_ended_with_the_device_said_after_its_error_stream_closed() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(folder.path(), SAYS_A_DEVICE_LAST, None);
    ended(folder.path());
    std::thread::sleep(Duration::from_millis(100));
    let heard = check.now();
    assert!(!heard.ended && heard.failed.is_none(), "its output is still open: {heard:?}");
    fs::write(folder.path().join("close"), "").unwrap();
    let heard = once(&check, |heard| heard.ended);
    assert!(heard.ended && heard.devices[1].as_deref() == Some("Speaker"), "{heard:?}");
    check.stop();
}

#[test]
fn a_check_whose_streams_never_close_is_said_ended_all_the_same_with_what_was_read() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(folder.path(), ENDS_BEFORE_ITS_STREAMS, None);
    let heard = once(&check, |heard| heard.ended);
    assert!(heard.ended, "{heard:?}");
    assert_eq!(
        heard.failed.as_deref(),
        Some("kitokey-capture: no source could be opened: nothing to listen to")
    );
    check.stop();
}

#[test]
fn a_program_that_does_not_stop_is_ended_within_a_second_and_a_half() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(
        folder.path(),
        r#"trap '' TERM INT
echo $$ > "$here/pid"
echo '{"event":"device","source":"others","device":"Speaker"}'
exec 0<&-
while true; do sleep 0.05; done"#,
        None,
    );
    once(&check, |heard| heard.devices[1].is_some());
    let pid = fs::read_to_string(folder.path().join("pid")).unwrap().trim().to_string();
    let asked = Instant::now();
    check.stop();
    assert!(asked.elapsed() < Duration::from_millis(1500), "{:?}", asked.elapsed());
    assert!(!Path::new(&format!("/proc/{pid}")).exists(), "the program is gone");
}

#[test]
fn a_later_microphone_said_without_headset_is_not_known_to_be_one() {
    let folder = tempfile::tempdir().unwrap();
    let check = played(
        folder.path(),
        r#"echo '{"event":"device","source":"me","device":"AirPods Pro","headset":true}'
while [ ! -e "$here/moved" ]; do sleep 0.02; done
echo '{"event":"device","source":"me","device":"Digital Microphone"}'
read line"#,
        None,
    );
    assert!(once(&check, |heard| heard.headset).headset);
    fs::write(folder.path().join("moved"), "").unwrap();
    let heard = once(&check, |heard| heard.devices[0].as_deref() == Some("Digital Microphone"));
    // recording/v1: absent, not known — the Bluetooth sentence is no longer owed.
    assert!(!heard.headset, "{heard:?}");
    check.stop();
}

// ---- One listening at a time, never beside a recording (ADR-0015's amendment), and never left behind.

use kitokey_shell::sound_check::{Refused, Slot, open};

/// A program that listens until told, as `listen` does.
const LISTENS: &str = r#"echo '{"event":"device","source":"others","device":"Speaker"}'
read line"#;

/// The script alone; whoever runs it holds `spawning` across the start.
fn script(folder: &Path) -> std::path::PathBuf {
    let _held = spawning();
    let path = folder.join("kitokey-capture");
    fs::write(&path, format!("#!/bin/bash\n{LISTENS}\n")).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[test]
fn no_listening_opens_while_a_recording_runs() {
    let recording = Mutex::new(Some(()));
    let slot = Mutex::new(Slot::default());
    let refused = open(&recording, &slot, "main", || panic!("nothing is started"));
    assert!(matches!(refused, Err(Refused::Recording)));
    assert!(!slot.lock().unwrap().is_open());
}

#[test]
fn a_recording_that_starts_while_a_listening_opens_finds_it_to_stop() {
    let folder = tempfile::tempdir().unwrap();
    let program = script(folder.path());
    let recording: Mutex<Option<()>> = Mutex::new(None);
    let slot = Mutex::new(Slot::default());
    std::thread::scope(|scope| {
        let opening = scope.spawn(|| {
            open(&recording, &slot, "main", || {
                // Slow to start, as a program is: a recording asked meanwhile waits for it.
                std::thread::sleep(Duration::from_millis(300));
                let _held = spawning();
                SoundCheck::start(&program, None)
            })
        });
        std::thread::sleep(Duration::from_millis(50));
        // A recording's start, as `start_recording` does it: the recording's lock, then the listening's.
        let started = recording.lock().unwrap();
        let found = slot.lock().unwrap().take();
        drop(started);
        assert!(found.is_some(), "the listening was stored before the recording could start");
        found.unwrap().stop();
        assert!(matches!(opening.join().unwrap(), Ok(None)));
    });
}

#[test]
fn a_listening_unasked_too_long_is_given_up_and_one_asked_is_kept() {
    let folder = tempfile::tempdir().unwrap();
    let program = script(folder.path());
    let (recording, slot) = (Mutex::new(None::<()>), Mutex::new(Slot::default()));
    open(&recording, &slot, "main", || {
        let _held = spawning();
        SoundCheck::start(&program, None)
    })
    .unwrap();
    let unasked = Duration::from_millis(200);
    std::thread::sleep(Duration::from_millis(120));
    assert!(slot.lock().unwrap().asked().is_some());
    std::thread::sleep(Duration::from_millis(120));
    assert!(slot.lock().unwrap().abandoned(unasked).is_none(), "asked 120 ms ago");
    std::thread::sleep(Duration::from_millis(150));
    let gone = slot.lock().unwrap().abandoned(unasked).expect("unasked 270 ms: given up");
    gone.stop();
    assert!(!slot.lock().unwrap().is_open());
}

#[test]
fn a_listening_ends_with_the_window_that_opened_it_alone() {
    let folder = tempfile::tempdir().unwrap();
    let program = script(folder.path());
    let (recording, slot) = (Mutex::new(None::<()>), Mutex::new(Slot::default()));
    open(&recording, &slot, "main", || {
        let _held = spawning();
        SoundCheck::start(&program, None)
    })
    .unwrap();
    assert!(
        slot.lock().unwrap().of_window("small").is_none(),
        "another window's end is not its own"
    );
    slot.lock().unwrap().of_window("main").expect("its window gone: it goes").stop();
    assert!(!slot.lock().unwrap().is_open());
}

#[test]
fn a_close_while_a_listening_opens_wins() {
    let folder = tempfile::tempdir().unwrap();
    let program = script(folder.path());
    let recording: Mutex<Option<()>> = Mutex::new(None);
    let slot = Mutex::new(Slot::default());
    std::thread::scope(|scope| {
        let opening = scope.spawn(|| {
            open(&recording, &slot, "main", || {
                std::thread::sleep(Duration::from_millis(300));
                let _held = spawning();
                SoundCheck::start(&program, None)
            })
        });
        std::thread::sleep(Duration::from_millis(50));
        // The panel closed while its listening starts: nothing to take yet.
        assert!(slot.lock().unwrap().take().is_none());
        assert!(matches!(opening.join().unwrap(), Err(Refused::Closed)));
    });
    assert!(!slot.lock().unwrap().is_open(), "the listening started meanwhile is not kept");
}

#[test]
fn a_listening_started_for_a_panel_closed_meanwhile_is_gone_when_the_opening_answers() {
    let folder = tempfile::tempdir().unwrap();
    let program = {
        let _held = spawning();
        let path = folder.path().join("kitokey-capture");
        fs::write(&path, format!("#!/bin/bash\necho $$ > \"$(dirname \"$0\")/pid\"\n{LISTENS}\n")).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
        path
    };
    let recording: Mutex<Option<()>> = Mutex::new(None);
    let slot = Mutex::new(Slot::default());
    std::thread::scope(|scope| {
        let opening = scope.spawn(|| {
            open(&recording, &slot, "main", || {
                let _held = spawning();
                let started = SoundCheck::start(&program, None);
                // Its program running, the panel closes before it is stored.
                std::thread::sleep(Duration::from_millis(300));
                started
            })
        });
        std::thread::sleep(Duration::from_millis(100));
        assert!(slot.lock().unwrap().take().is_none());
        assert!(matches!(opening.join().unwrap(), Err(Refused::Closed)));
    });
    let pid = fs::read_to_string(folder.path().join("pid")).unwrap().trim().to_string();
    assert!(
        !Path::new(&format!("/proc/{pid}")).exists(),
        "the program started meanwhile is gone"
    );
}

#[test]
fn no_test_sound_is_marked_while_a_call_holds_a_microphone() {
    let folder = tempfile::tempdir().unwrap();
    let program = script(folder.path());
    let (recording, slot) = (Mutex::new(None::<()>), Mutex::new(Slot::default()));
    open(&recording, &slot, "main", || {
        let _held = spawning();
        SoundCheck::start(&program, None)
    })
    .unwrap();
    // A call holds a microphone: refused, nothing listened to for a sound that must not play.
    assert!(!slot.lock().unwrap().mark(true));
    assert_eq!(slot.lock().unwrap().asked().unwrap().test, None);
    // None: marked.
    assert!(slot.lock().unwrap().mark(false));
    assert_eq!(slot.lock().unwrap().asked().unwrap().test, Some(false));
    slot.lock().unwrap().take().unwrap().stop();
    // Nothing open: nothing marked.
    assert!(!slot.lock().unwrap().mark(false));
}
