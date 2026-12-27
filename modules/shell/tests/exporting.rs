//! The dates ticked on a meeting's page, written as an `.ics` by `kitokey-export` (D115, `exporting/v1`'s
//! `ics` and `dates`): the program started as the contract says, the dates on its input, each on one line where
//! the contract wants one; and the Markdown export unchanged, no `dates` on its input.
#![cfg(unix)]

use std::{
    fs,
    os::unix::fs::PermissionsExt,
    path::Path,
    sync::{Mutex, atomic::Ordering},
    time::{Duration, Instant},
};

use kitokey_shell::{
    errors::frozen::SHORTER,
    exporting::{self, Dated, Input, Why},
    words::Failure,
};
use serde_json::{Value, json};

/// One test at a time writes its program and starts it: a test's fork while another's program is still open for
/// writing makes that program « Text file busy » (ETXTBSY), as #1194's first attest met it.
static ONE: Mutex<()> = Mutex::new(());

/// A `kitokey-export` that keeps its arguments and its input beside it, writes the file and says `written`.
fn program(dir: &Path) -> std::path::PathBuf {
    let path = dir.join("kitokey-export");
    fs::write(
        &path,
        "#!/bin/sh\nhere=$(dirname \"$0\")\nprintf '%s\\n' \"$*\" > \"$here/args\"\ncat > \"$here/input\"\n\
         to=$(python3 -c 'import json,sys; print(json.load(open(sys.argv[1]))[\"to\"])' \"$here/input\")\n\
         printf 'BEGIN:VCALENDAR' > \"$to\"\necho '{\"event\": \"written\", \"file\": \"'\"$to\"'\", \"bytes\": 15}'\n",
    )
    .unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    path
}

fn input<'a>(to: &'a Path, dates: Option<&'a [Dated]>) -> Input<'a> {
    Input {
        to,
        name: "Point client",
        transcript: "Transcription",
        me: "Moi",
        others: "Les autres",
        time: "Heure",
        speaker: "Qui",
        text: "Texte",
        dates,
    }
}

#[test]
fn the_ticked_dates_go_to_kitokey_export_as_an_ics_each_on_one_line_where_the_contract_wants_one() {
    let _one = ONE.lock().unwrap_or_else(|held| held.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("2026-11-24_23-30");
    fs::create_dir(&folder).unwrap();
    let to = dir.path().join("dates.ics");
    let dates = [
        Dated::new(
            1,
            "2026-11-26",
            "Envoyer le devis\nvite",
            Some("Inès\r"),
            Some("Tu envoies le devis jeudi ?\nOui, jeudi."),
        ),
        Dated::new(3, "2026-12-12", "Rappeler Jiří", None, None),
    ];
    exporting::ics(&program(dir.path()), &folder, "fr", &input(&to, Some(&dates))).unwrap();
    let args = fs::read_to_string(dir.path().join("args")).unwrap();
    assert_eq!(args.trim(), format!("{} --format ics --lang fr", folder.display()));
    let given: Value = serde_json::from_str(&fs::read_to_string(dir.path().join("input")).unwrap()).unwrap();
    assert_eq!(
        given["dates"],
        json!([
            {"id": "a1", "date": "2026-11-26", "what": "Envoyer le devis vite", "who": "Inès", "passage": "Tu envoies le devis jeudi ?\nOui, jeudi."},
            {"id": "a3", "date": "2026-12-12", "what": "Rappeler Jiří", "who": null, "passage": null},
        ])
    );
    assert_eq!(given["name"], "Point client");
    assert!(to.is_file());
}

#[test]
fn the_markdown_export_gives_no_dates() {
    let _one = ONE.lock().unwrap_or_else(|held| held.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("2026-11-24_23-30");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("minutes.md"), "x").unwrap();
    let to = dir.path().join("x.md");
    exporting::markdown(&program(dir.path()), &folder, "fr", &input(&to, None)).unwrap();
    let given: Value = serde_json::from_str(&fs::read_to_string(dir.path().join("input")).unwrap()).unwrap();
    assert!(given.get("dates").is_none(), "{given}");
    assert!(fs::read_to_string(dir.path().join("args")).unwrap().contains("--format md"));
}

#[test]
fn dates_as_the_page_sends_them_reach_the_program_on_one_line_where_the_contract_wants_one() {
    // The page's dates come straight into `dates_ics`, never through `Dated::new` (marc, #1194).
    let _one = ONE.lock().unwrap_or_else(|held| held.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("2026-11-24_23-30");
    fs::create_dir(&folder).unwrap();
    let to = dir.path().join("dates.ics");
    let dates = [Dated {
        id: "a2".into(),
        date: "2026-11-26".into(),
        what: "Envoyer\nle devis".into(),
        who: Some("\r\n".into()),
        passage: Some("Ligne une\nligne deux".into()),
    }];
    exporting::ics(&program(dir.path()), &folder, "fr", &input(&to, Some(&dates))).unwrap();
    let given: Value = serde_json::from_str(&fs::read_to_string(dir.path().join("input")).unwrap()).unwrap();
    assert_eq!(
        given["dates"],
        json!([{"id": "a2", "date": "2026-11-26", "what": "Envoyer le devis", "who": null, "passage": "Ligne une\nligne deux"}])
    );
}

/// `kitokey-export` stood in by a Python script, its own process: what it computes is the program's (#1884). The minute it
/// is given without computing is made three seconds.
fn exported_by(dir: &Path, script: &str, to: &Path) -> Result<(), Why> {
    SHORTER.store(20, Ordering::Relaxed);
    let (path, folder) = (dir.join("kitokey-export"), dir.join("2026-11-24_23-30"));
    fs::create_dir(&folder).unwrap();
    fs::write(
        dir.join("script.py"),
        format!("import json, os, sys, time\nto = json.load(sys.stdin)['to']\n{script}"),
    )
    .unwrap();
    fs::write(&path, "#!/bin/sh\nexec python3 \"$(dirname \"$0\")/script.py\"\n").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o755)).unwrap();
    exporting::markdown(&path, &folder, "fr", &input(to, None))
}

#[test]
fn an_export_that_computes_past_its_minute_ends_well_and_its_file_is_there() {
    let _one = ONE.lock().unwrap_or_else(|held| held.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let to = dir.path().join("x.md");
    let computes = "until = time.monotonic() + 6\nwhile time.monotonic() < until: pass\nopen(to, 'w').write('whole')\nprint(json.dumps({'event': 'written'}))\n";
    assert_eq!(exported_by(dir.path(), computes, &to), Ok(()));
    assert_eq!(fs::read_to_string(to).unwrap(), "whole");
}

#[test]
fn an_export_that_no_longer_works_is_ended_and_leaves_the_earlier_file_alone() {
    let _one = ONE.lock().unwrap_or_else(|held| held.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let chosen = dir.path().join("chosen");
    fs::create_dir(&chosen).unwrap();
    let to = chosen.join("x.md");
    fs::write(&to, "earlier").unwrap();
    // As `kitokey-export` writes it: beside the file, then renamed.
    let hangs =
        "folder, name = os.path.split(to)\nopen(os.path.join(folder, f'.{name}.{os.getpid()}.part'), 'w').write('half')\ntime.sleep(60)\n";
    let began = Instant::now();
    assert_eq!(exported_by(dir.path(), hangs, &to), Err(Why::TooLong));
    assert!(
        began.elapsed() < Duration::from_secs(20),
        "ended by the shell: {:?}",
        began.elapsed()
    );
    let left: Vec<_> = fs::read_dir(&chosen).unwrap().map(|one| one.unwrap().file_name()).collect();
    assert_eq!(left, ["x.md"], "no file left half written");
    assert_eq!(fs::read_to_string(to).unwrap(), "earlier");
}

#[test]
fn an_export_too_long_is_told_of_its_time_any_other_failure_of_where_it_is_written() {
    let failed = Why::Failed("file.unwritable".into());
    for otherwise in [Failure::ExportNotWritten, Failure::DatesNotSaved] {
        assert_eq!(Why::TooLong.told(otherwise), Failure::ExportTooLong);
        assert_eq!(failed.told(otherwise), otherwise);
    }
    assert!(Why::TooLong.late() && !failed.late());
}
