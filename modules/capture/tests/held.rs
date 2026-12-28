//! A track kept as FLAC while another program holds the `.flac.part` open (#2038): handed to it at its start, as Windows
//! and Unix hand a child what libFLAC opened. Alone in its file: another test's file would be handed to that child too.

use std::{
    fs,
    process::{Command, Stdio},
};

use kitokey_capture::{
    keep::{self, Kept, Step},
    v2,
};

/// Whatever the system refuses then, no sound is lost, and the next `keep` ends the work.
#[test]
fn a_flac_held_open_by_another_program_costs_no_sound_and_is_kept_the_next_time() {
    let folder = tempfile::tempdir().unwrap();
    let [wav, part, flac] = ["local.wav", "local.flac.part", "local.flac"].map(|name| folder.path().join(name));
    let mut track = v2::Track::create(&wav, 48_000, 1).unwrap();
    let sound: Vec<f32> = (0..48_000).map(|at| (at as f32 * 0.05).sin() * 0.3).collect();
    track.push(&sound).unwrap();
    track.finish().unwrap();
    let before = fs::read(&wav).unwrap();

    // It lives until its input closes.
    let (mut child, mut refused) = (None, None);
    let kept = keep::keep(folder.path(), &["local"], |_, step| {
        if step == Step::Writing && child.is_none() {
            let (program, asked) = if cfg!(windows) { ("findstr", "x") } else { ("cat", "-") };
            let started = Command::new(program).arg(asked).stdin(Stdio::piped()).stdout(Stdio::null()).spawn();
            child = Some(started.unwrap());
        }
        if step == Step::Checking && refused.is_none() {
            // What the system says of the rename to come, by its own code.
            let other = part.with_extension("tried");
            refused = Some(fs::rename(&part, &other).err().and_then(|error| error.raw_os_error()));
            let _ = fs::rename(&other, &part);
        }
        true
    });
    let mut child = child.unwrap();
    assert!(child.try_wait().unwrap().is_none(), "the child had ended: it held nothing");
    println!("the system's code: {refused:?}; kept: {kept:?}; .part left: {}", part.exists());
    if cfg!(windows) {
        // ERROR_SHARING_VIOLATION
        assert_eq!(refused, Some(Some(32)));
        assert!(
            matches!(&kept[..], [(_, Kept::Wav(why))] if why.contains("(os error 32)")),
            "{kept:?}"
        );
        assert!(!flac.exists() && fs::read(&wav).unwrap() == before);
    } else {
        assert_eq!(kept, [("local".to_string(), Kept::Flac)]);
    }

    drop(child.stdin.take());
    child.wait().unwrap();
    keep::keep(folder.path(), &["local"], |_, _| true);
    assert!(flac.exists() && !wav.exists() && !part.exists());
}
