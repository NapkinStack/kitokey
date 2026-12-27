//! A transcript made from less sound than was recorded (D269): one report, on both sides of the written margin; and
//! what changes a length without a loss of sound makes none. The instants are given, so no test waits.

use std::{
    fs,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use kitokey_shell::{
    errors::{
        codes::{Whose, step, whose},
        reports,
        shorter::{CODE, RECORDED, Recorded, judged, margin},
    },
    model,
    recording::{Said, Source},
};

const HOUR: Duration = Duration::from_secs(3600);

/// A meeting of `folder` whose transcript says it was made from `sound`; none, one that is not complete.
fn meeting(folder: &Path, sound: Option<Duration>) -> PathBuf {
    let meeting = folder.join("2025-02-03_10-00");
    fs::create_dir_all(&meeting).unwrap();
    let mut text = "{\"type\":\"header\",\"contract\":\"transcript/v1\"}\n".to_string();
    if let Some(sound) = sound {
        text += &format!("{{\"type\":\"complete\",\"duration\":{:.2}}}\n", sound.as_secs_f64());
    }
    fs::write(meeting.join("transcript.jsonl"), text).unwrap();
    meeting
}

fn started(folder: &Path) -> Said {
    Said::Started(folder.into(), None, None)
}

/// A recording of `lasted`, its transcript made from `sound`.
fn shorter(lasted: Duration, sound: Duration) -> bool {
    let folder = tempfile::tempdir().unwrap();
    let meeting = meeting(folder.path(), Some(sound));
    let (recorded, zero) = (Recorded::default(), Instant::now());
    recorded.heard(&started(&meeting), zero);
    recorded.heard(&Said::Stopped(meeting.clone(), sound.as_secs_f64()), zero + lasted);
    recorded.shorter(&meeting)
}

#[test]
fn shorter_is_past_the_written_margin_and_not_at_it() {
    assert_eq!(margin(HOUR), Duration::from_secs(46));
    let hundredth = Duration::from_millis(10);
    for lasted in [Duration::from_secs(60), HOUR, 5 * HOUR] {
        assert!(!shorter(lasted, lasted), "whole");
        assert!(!shorter(lasted, lasted - margin(lasted)), "at the margin");
        assert!(shorter(lasted, lasted - margin(lasted) - hundredth), "past it");
        assert!(!shorter(lasted, lasted + HOUR), "longer");
    }
    assert!(!shorter(Duration::from_secs(9), Duration::ZERO), "a few seconds are never judged");
}

#[test]
fn a_loss_is_reported_once_with_its_step_and_its_model_and_not_again() {
    let folder = tempfile::tempdir().unwrap();
    reports::keep_in(&folder.path().join("reports"));
    let meeting = meeting(folder.path(), Some(HOUR / 2));
    let zero = Instant::now();
    RECORDED.heard(&started(&meeting), zero);
    RECORDED.heard(&Said::Stopped(meeting.clone(), 1800.0), zero + HOUR);
    let model = model::file(&model::DEFAULT);
    judged(&meeting, Some(model));
    // Made again, it is made from the same sound.
    judged(&meeting, Some(model));
    let kept = reports::kept();
    assert_eq!(kept.len(), 1, "{kept:?}");
    let report = &kept[0];
    assert_eq!((report.code.as_str(), report.count), (CODE, 1));
    assert_eq!((report.step.as_deref(), report.model.as_deref()), (Some("transcript"), Some(model)));
    assert_eq!(
        (report.program.as_str(), report.ended.as_str(), &report.place),
        ("kitokey", "", &None)
    );
    assert_eq!((whose(CODE), step("step.failed")), (Some(Whose::Kitokey), None));
}

#[test]
fn a_computer_that_slept_or_a_clock_set_makes_no_report() {
    let folder = tempfile::tempdir().unwrap();
    let meeting = meeting(folder.path(), Some(HOUR));
    // Three hours by the clock on the wall, two of them asleep or the clock moved: the instants count one.
    fs::write(
        meeting.join("session.json"),
        r#"{"contract":"session-audio/v3","started":"2025-02-03T10:00:00+01:00","stopped":"2025-02-03T13:00:00+01:00","tracks":{}}"#,
    )
    .unwrap();
    let (recorded, zero) = (Recorded::default(), Instant::now());
    recorded.heard(&started(&meeting), zero);
    recorded.heard(&Said::Stopped(meeting.clone(), 3600.0), zero + HOUR);
    assert!(!recorded.shorter(&meeting));
}

#[test]
fn a_track_opened_late_or_a_source_that_stopped_for_a_moment_makes_no_report() {
    let folder = tempfile::tempdir().unwrap();
    // The sound is placed on the session's clock: up to a second and a half may miss at its end.
    let meeting = meeting(folder.path(), Some(HOUR - Duration::from_millis(1500)));
    let (recorded, zero) = (Recorded::default(), Instant::now());
    let at = |minutes: u32| zero + minutes * Duration::from_secs(60);
    recorded.heard(&Said::Unavailable(Source::Me, String::new()), zero);
    recorded.heard(&started(&meeting), zero);
    recorded.heard(&Said::Moved(Source::Me, None), at(5));
    recorded.heard(&Said::Lost(Source::Others), at(20));
    recorded.heard(&Said::Moved(Source::Others, None), at(21));
    recorded.heard(&Said::Stopped(meeting.clone(), 3598.5), at(60));
    assert!(!recorded.shorter(&meeting));
}

#[test]
fn a_recording_not_seen_from_start_to_stop_is_not_judged() {
    let folder = tempfile::tempdir().unwrap();
    let meeting = meeting(folder.path(), Some(Duration::from_secs(60)));
    let zero = Instant::now();
    let after = |said: &[(Said, Duration)]| {
        let recorded = Recorded::default();
        said.iter().for_each(|(said, at)| recorded.heard(said, zero + *at));
        recorded.shorter(&meeting)
    };
    let stopped = || Said::Stopped(meeting.clone(), 60.0);
    // Seen whole, it would be: the cases below are what spares it.
    assert!(after(&[(started(&meeting), Duration::ZERO), (stopped(), HOUR)]));
    assert!(!after(&[(started(&meeting), Duration::ZERO)]), "still running");
    assert!(!after(&[(stopped(), HOUR)]), "found running");
    let crashed = (Said::Failed("killed".into()), HOUR / 2);
    assert!(!after(&[(started(&meeting), Duration::ZERO), crashed.clone()]), "ended by a crash");
    assert!(
        !after(&[(started(&meeting), Duration::ZERO), crashed, (stopped(), HOUR)]),
        "a stop after it"
    );
    let other = folder.path().join("2025-02-03_09-00");
    assert!(!after(&[(started(&other), Duration::ZERO), (stopped(), HOUR)]), "another's start");
}

#[test]
fn a_transcript_that_is_not_complete_is_not_judged() {
    let folder = tempfile::tempdir().unwrap();
    let meeting = meeting(folder.path(), None);
    let (recorded, zero) = (Recorded::default(), Instant::now());
    recorded.heard(&started(&meeting), zero);
    recorded.heard(&Said::Stopped(meeting.clone(), 0.0), zero + HOUR);
    assert!(!recorded.shorter(&meeting));
}
