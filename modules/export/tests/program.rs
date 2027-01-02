//! `kitokey-export`, the program `exporting/v1` describes, run as the shell runs it: the session's
//! folder and the choices of form in its arguments, where to write and the file's words on its input,
//! one JSON line on its output, one sentence on its error stream when it fails.

use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use kitokey_export::{Include, Labels, Meeting, docx, html, markdown, srt, vtt};
use serde_json::{Value, json};

const MINUTES: &str = "---\ncontract: minutes/v4\nmade: 2026-11-20T10:05:00+01:00\nprovider: \"local\"\nmodel: \"qwen3:8b\"\ncontext: null\ntitle: \"Prix & essai\"\n---\n\n## Points forts\n\nLe prix est fixé.\n\n## Actions\n\n- Écrire la page — Sam — vendredi\n\n## Points clés\n\n- 49 €\n";

const TRANSCRIPT: &str = concat!(
    r#"{"type":"segment","speaker":"me","track":"local","voice":null,"start":1.0,"end":3.0,"text":"Bonjour à tous."}"#,
    "\n",
);

/// A meeting's folder named as a session's is (`session-audio`), with its minutes and transcript.
fn meeting(dir: &Path) -> std::path::PathBuf {
    let folder = dir.join("2026-11-20_09-30");
    fs::create_dir(&folder).unwrap();
    fs::write(folder.join("minutes.md"), MINUTES).unwrap();
    fs::write(folder.join("transcript.jsonl"), TRANSCRIPT).unwrap();
    folder
}

fn words(to: &Path) -> Value {
    json!({"to": to, "name": "Réunion du 20 nov. 2026", "transcript": "Transcription", "me": "Moi",
           "others": "Les autres", "time": "Heure", "speaker": "Qui", "text": "Texte"})
}

struct Ran {
    success: bool,
    code: Option<i32>,
    lines: Vec<Value>,
    said: String,
}

fn run(args: &[&str], input: &str) -> Ran {
    let child = Command::new(env!("CARGO_BIN_EXE_kitokey-export"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    ran(child, input)
}

/// The program started, given its input, judged by its exit, its lines and its sentence.
fn ran(mut child: std::process::Child, input: &str) -> Ran {
    // A program that refuses its arguments ends before reading its input: a pipe closed under the write is
    // that end, and the run is judged by its exit and its sentence, as `exporting/v1` judges a refusal (#1068).
    if let Err(error) = child.stdin.take().unwrap().write_all(input.as_bytes()) {
        assert_eq!(
            error.kind(),
            std::io::ErrorKind::BrokenPipe,
            "the input could not be written: {error}"
        );
    }
    let output = child.wait_with_output().unwrap();
    let stdout = String::from_utf8(output.stdout).expect("its output is UTF-8");
    Ran {
        success: output.status.success(),
        code: output.status.code(),
        lines: stdout
            .lines()
            .map(|line| serde_json::from_str(line).expect("each line one JSON object"))
            .collect(),
        said: String::from_utf8_lossy(&output.stderr).into_owned(),
    }
}

fn labels() -> Labels {
    Labels {
        transcript: "Transcription".into(),
        me: "Moi".into(),
        others: "Les autres".into(),
        time: "Heure".into(),
        speaker: "Qui".into(),
        text: "Texte".into(),
    }
}

#[test]
fn it_writes_the_file_whole_where_the_input_says_and_says_so_in_one_line() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let out = dir.path().join("out");
    fs::create_dir(&out).unwrap();
    let to = out.join("réunion.md");
    fs::write(&to, "an older file, replaced").unwrap();

    let ran = run(
        &[folder.to_str().unwrap(), "--format", "md", "--lang", "fr"],
        &words(&to).to_string(),
    );

    assert!(ran.success, "{}", ran.said);
    let written = fs::read_to_string(&to).unwrap();
    let expected = markdown(&Meeting::read(&folder).unwrap(), Include::all(), &labels());
    assert_eq!(written, expected);
    assert_eq!(ran.lines, [json!({"event": "written", "file": to, "bytes": written.len()})]);
    assert!(ran.said.is_empty(), "nothing on the error stream: {}", ran.said);
    let left: Vec<_> = fs::read_dir(&out).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(left, [to.file_name().unwrap()], "no file beside it left behind");
}

#[test]
fn html_is_written_its_language_the_options_and_its_name_the_inputs() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    // No title from the summary: the page is named by the input's `name`.
    fs::write(folder.join("minutes.md"), MINUTES.replace("title: \"Prix & essai\"\n", "")).unwrap();
    let to = dir.path().join("réunion.html");

    let ran = run(
        &[folder.to_str().unwrap(), "--format", "html", "--lang", "fr-CA"],
        &words(&to).to_string(),
    );

    assert!(ran.success, "{}", ran.said);
    let written = fs::read_to_string(&to).unwrap();
    let expected = html(
        &Meeting::read(&folder).unwrap(),
        Include::all(),
        &labels(),
        "fr-CA",
        "Réunion du 20 nov. 2026",
    );
    assert_eq!(written, expected);
    assert!(written.contains("<html lang=\"fr-CA\">") && written.contains("<title>Réunion du 20 nov. 2026</title>"));
    assert_eq!(ran.lines, [json!({"event": "written", "file": to, "bytes": written.len()})]);
}

#[test]
fn docx_is_written_its_name_the_inputs_and_read_back_as_the_library_writes_it() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    // No title from the summary: the document is named by the input's `name`.
    fs::write(folder.join("minutes.md"), MINUTES.replace("title: \"Prix & essai\"\n", "")).unwrap();
    let to = dir.path().join("réunion.docx");

    let ran = run(
        &[folder.to_str().unwrap(), "--format", "docx", "--lang", "fr"],
        &words(&to).to_string(),
    );

    assert!(ran.success, "{}", ran.said);
    let written = fs::read(&to).unwrap();
    let expected = docx(
        &Meeting::read(&folder).unwrap(),
        Include::all(),
        &labels(),
        "Réunion du 20 nov. 2026",
        "fr",
    )
    .unwrap();
    let body = |bytes: &[u8]| -> Value {
        serde_json::from_str::<Value>(&docx_rs::read_docx(bytes).expect("a document Word's format reads").json()).unwrap()["document"]
            .clone()
    };
    assert_eq!(body(&written), body(&expected));
    let first = &body(&written)["children"][0]["data"];
    assert_eq!(first["property"]["style"], "Heading1");
    assert_eq!(
        first["children"][0]["data"]["children"][0]["data"]["text"],
        "Réunion du 20 nov. 2026"
    );
    assert_eq!(ran.lines, [json!({"event": "written", "file": to, "bytes": written.len()})]);
}

#[test]
fn subtitles_are_written_the_transcript_alone_as_the_library_writes_them() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    for (format, expected) in [
        ("srt", srt(&Meeting::read(&folder).unwrap(), Include::all(), &labels())),
        ("vtt", vtt(&Meeting::read(&folder).unwrap(), Include::all(), &labels(), "fr")),
    ] {
        let to = dir.path().join(format!("réunion.{format}"));
        let ran = run(
            &[folder.to_str().unwrap(), "--format", format, "--lang", "fr", "--without-summary"],
            &words(&to).to_string(),
        );
        assert!(ran.success, "{format}: {}", ran.said);
        let written = fs::read_to_string(&to).unwrap();
        assert_eq!(written, expected, "{format}");
        assert!(written.contains("Bonjour à tous."), "{format}: the transcript's words");
        assert!(!written.contains("49 €"), "{format}: no word of the summary");
        assert_eq!(ran.lines, [json!({"event": "written", "file": to, "bytes": written.len()})]);
    }
}

#[test]
fn what_is_left_out_is_the_options_choice_in_any_order() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let to = dir.path().join("m.md");
    let ran = run(
        &[
            "--without-speakers",
            "--lang",
            "en",
            folder.to_str().unwrap(),
            "--without-times",
            "--format",
            "md",
        ],
        &words(&to).to_string(),
    );
    assert!(ran.success, "{}", ran.said);
    let include = Include {
        speakers: false,
        times: false,
        ..Include::all()
    };
    assert_eq!(
        fs::read_to_string(&to).unwrap(),
        markdown(&Meeting::read(&folder).unwrap(), include, &labels())
    );
}

#[test]
fn a_cause_a_person_acts_on_is_its_one_line_and_a_sentence_and_nothing_is_written() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let empty = dir.path().join("2026-11-20_10-00");
    fs::create_dir(&empty).unwrap();
    let nowhere = dir.path().join("gone").join("m.md");
    let to = dir.path().join("m.md");
    for (args, to, code) in [
        (
            vec![folder.to_str().unwrap(), "--format", "md", "--lang", "fr"],
            &nowhere,
            "file.unwritable",
        ),
        (
            vec![dir.path().join("absent").to_str().unwrap(), "--format", "md", "--lang", "fr"],
            &to,
            "meeting.unreadable",
        ),
        (
            vec![empty.to_str().unwrap(), "--format", "md", "--lang", "fr"],
            &to,
            "meeting.empty",
        ),
        (
            vec![
                folder.to_str().unwrap(),
                "--format",
                "md",
                "--lang",
                "fr",
                "--without-summary",
                "--without-transcript",
            ],
            &to,
            "meeting.empty",
        ),
        // Subtitles are the transcript alone: a summary does not make one.
        (
            vec![folder.to_str().unwrap(), "--format", "srt", "--lang", "fr", "--without-transcript"],
            &to,
            "meeting.empty",
        ),
    ] {
        let ran = run(&args, &words(to).to_string());
        assert_eq!(ran.code, Some(1), "{code}: a cause of the contract ends at 1");
        assert_eq!(ran.lines, [json!({"event": "failed", "code": code})], "{code}");
        assert!(
            ran.said.starts_with("kitokey-export: ") && ran.said.lines().count() == 1,
            "{code}: {}",
            ran.said
        );
        assert!(!to.exists(), "{code}: nothing written");
    }
}

#[test]
fn a_file_that_cannot_take_its_place_leaves_nothing_beside_it() {
    // `to` an existing folder: the file is written beside it, and cannot be renamed over a folder.
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let out = dir.path().join("out");
    let taken = out.join("taken.md");
    fs::create_dir_all(&taken).unwrap();
    let ran = run(
        &[folder.to_str().unwrap(), "--format", "md", "--lang", "fr"],
        &words(&taken).to_string(),
    );
    assert_eq!(ran.lines, [json!({"event": "failed", "code": "file.unwritable"})]);
    let left: Vec<_> = fs::read_dir(&out).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(left, [taken.file_name().unwrap()], "no file left half written beside it");
    assert!(fs::read_dir(&taken).unwrap().next().is_none(), "the folder in its place untouched");
}

#[test]
fn a_wrong_argument_or_input_is_a_sentence_alone() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let to = dir.path().join("m.md");
    let folder = folder.to_str().unwrap();
    let good = words(&to);
    let mut two_lines = good.clone();
    two_lines["name"] = json!("deux\nlignes");
    let mut missing = good.clone();
    missing.as_object_mut().unwrap().remove("speaker");
    for (args, input) in [
        (vec![folder, "--format", "odt", "--lang", "fr"], good.to_string()),
        (vec![folder, "--format", "md"], good.to_string()),
        (
            vec![folder, "--format", "md", "--lang", "fr", "--to", to.to_str().unwrap()],
            good.to_string(),
        ),
        (vec![folder, "--format", "md", "--lang", "fr\nx"], good.to_string()),
        // An option given twice, as kitokey-summary refuses it (#1042).
        (vec![folder, "--format", "md", "--format", "md", "--lang", "fr"], good.to_string()),
        // An option this program does not know, never taken for the folder.
        (vec!["--format", "md", "--lang", "fr", "--without-everything"], good.to_string()),
        (vec![folder, "--format", "md", "--lang", "fr"], "not JSON".into()),
        (vec![folder, "--format", "md", "--lang", "fr"], two_lines.to_string()),
        (vec![folder, "--format", "md", "--lang", "fr"], missing.to_string()),
    ] {
        let ran = run(&args, &input);
        assert_eq!(
            ran.code,
            Some(2),
            "a wrong argument or input ends at 2, as a usage error: {args:?} {input}"
        );
        assert!(ran.lines.is_empty(), "no line names a wrong argument: {args:?} {:?}", ran.lines);
        assert!(ran.said.starts_with("kitokey-export: "), "{args:?}: {}", ran.said);
        assert!(!to.exists(), "{args:?}: nothing written");
    }
}

#[test]
fn without_an_argument_it_says_its_usage_as_the_other_programs_do() {
    // The package's e2e starts each program bare and reads « <program>: usage » (install's scripts/e2e.sh).
    let ran = run(&[], "");
    assert_eq!(ran.code, Some(2));
    assert!(ran.lines.is_empty());
    assert!(ran.said.starts_with("kitokey-export: usage: kitokey-export "), "{}", ran.said);
}

#[test]
fn it_says_its_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_kitokey-export"))
        .arg("--version")
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).starts_with("kitokey-export "));
}

/// A system whose fonts are these test fonts alone: fontconfig's file names their folder, as a system's
/// names its own. Linux reads it; macOS and Windows have no such file, and `tests/pdf.rs` judges the choice.
#[cfg(target_os = "linux")]
fn system(dir: &Path, fonts: &[&str]) -> std::path::PathBuf {
    let folder = dir.join("fonts");
    fs::create_dir(&folder).unwrap();
    for name in fonts {
        fs::copy(format!("{}/tests/fonts/{name}", env!("CARGO_MANIFEST_DIR")), folder.join(name)).unwrap();
    }
    let conf = dir.join("fonts.conf");
    fs::write(
        &conf,
        format!(
            "<?xml version=\"1.0\"?>\n<fontconfig><dir>{}</dir></fontconfig>\n",
            folder.display()
        ),
    )
    .unwrap();
    conf
}

/// A PDF typst cannot lay out is `pdf.failed`, and its detail is for the logs: the kind of typst's error and its
/// place, never a word of the meeting (`exporting/v1`, ADR-0007; lina's B2 on #1279). A language tag typst
/// does not take, the arguments' check letting it through, is such a failure.
#[cfg(target_os = "linux")]
#[test]
fn a_pdf_typst_cannot_lay_out_is_pdf_failed_its_detail_in_the_log_without_the_meeting() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let conf = system(dir.path(), &["NotoSans-Regular-subset.ttf", "NotoSans-Bold-subset.ttf"]);
    let to = dir.path().join("réunion.pdf");

    let ran = run_on(
        &conf,
        &[folder.to_str().unwrap(), "--format", "pdf", "--lang", "zzzzzzzz"],
        &words(&to).to_string(),
    );

    assert!(!ran.success);
    assert_eq!(ran.lines, [json!({"event": "failed", "code": "pdf.failed"})]);
    assert!(ran.said.contains("the PDF could not be laid out (typst: "), "{}", ran.said);
    assert!(ran.said.contains(", line "), "the place of typst's error: {}", ran.said);
    for witness in ["Prix", "essai", "Bonjour", "Réunion"] {
        assert!(!ran.said.contains(witness), "« {witness} » in the log: {}", ran.said);
    }
    assert!(!to.exists());
}

#[cfg(target_os = "linux")]
fn run_on(conf: &Path, args: &[&str], input: &str) -> Ran {
    let child = Command::new(env!("CARGO_BIN_EXE_kitokey-export"))
        .env("FONTCONFIG_FILE", conf)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    ran(child, input)
}

/// The names of the fonts a PDF embeds, its subset's tag taken off.
#[cfg(target_os = "linux")]
fn embedded(bytes: &[u8]) -> Vec<String> {
    let document = lopdf::Document::load_mem(bytes).unwrap();
    let mut names: Vec<String> = document
        .objects
        .values()
        .filter_map(|object| object.as_dict().ok())
        .filter(|dict| dict.get(b"Type").and_then(|t| t.as_name()).is_ok_and(|t| t == b"FontDescriptor"))
        .filter_map(|dict| dict.get(b"FontName").and_then(|n| n.as_name()).ok())
        .map(|name| {
            let name = String::from_utf8_lossy(name).into_owned();
            name.split_once('+').map_or(name.clone(), |(_, name)| name.to_string())
        })
        .collect();
    names.sort();
    names.dedup();
    names
}

#[cfg(target_os = "linux")]
#[test]
fn pdf_is_written_with_the_systems_static_faces_before_a_variable_one() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    fs::write(
        folder.join("transcript.jsonl"),
        TRANSCRIPT.replace("Bonjour à tous.", "Bonjour, 会议纪要."),
    )
    .unwrap();
    let conf = system(
        dir.path(),
        &[
            "NotoSansSC-VF-subset.otf",
            "NotoSans-Regular-subset.ttf",
            "NotoSans-Bold-subset.ttf",
            "NotoSansSC-Regular-subset.otf",
            "NotoSansSC-Bold-subset.otf",
        ],
    );
    let to = dir.path().join("réunion.pdf");

    let ran = run_on(
        &conf,
        &[folder.to_str().unwrap(), "--format", "pdf", "--lang", "fr"],
        &words(&to).to_string(),
    );

    assert!(ran.success, "{}", ran.said);
    let written = fs::read(&to).unwrap();
    assert!(written.starts_with(b"%PDF-"));
    assert_eq!(ran.lines, [json!({"event": "written", "file": to, "bytes": written.len()})]);
    let text = pdf_extract::extract_text_from_mem(&written).unwrap();
    assert!(text.contains("会议纪要") && text.contains("Prix & essai"), "{text}");
    let fonts = embedded(&written);
    assert!(
        fonts.iter().any(|f| f.starts_with("NotoSansCJKSC-")),
        "the static CJK face: {fonts:?}"
    );
    assert!(
        !fonts.iter().any(|f| f.ends_with("-Thin")),
        "never the variable face's default: {fonts:?}"
    );
}

#[cfg(target_os = "linux")]
#[test]
fn a_letter_only_a_variable_face_has_is_pdf_no_font_never_its_thin_default() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    fs::write(
        folder.join("transcript.jsonl"),
        TRANSCRIPT.replace("Bonjour à tous.", "Bonjour, 会议纪要."),
    )
    .unwrap();
    let conf = system(
        dir.path(),
        &[
            "NotoSans-Regular-subset.ttf",
            "NotoSans-Bold-subset.ttf",
            "NotoSansSC-VF-subset.otf",
        ],
    );
    let to = dir.path().join("m.pdf");

    let ran = run_on(
        &conf,
        &[folder.to_str().unwrap(), "--format", "pdf", "--lang", "fr"],
        &words(&to).to_string(),
    );

    // The decider, 2026-11-25: refused rather than written in the variable face's default, Thin.
    assert_eq!(ran.code, Some(1));
    assert_eq!(ran.lines, [json!({"event": "failed", "code": "pdf.no_font"})]);
    assert!(ran.said.contains("static"), "the sentence says what is missing: {}", ran.said);
    assert!(!ran.said.contains('会'), "the sentence says no word of the meeting: {}", ran.said);
    assert!(!to.exists(), "nothing written");
}

#[cfg(target_os = "linux")]
#[test]
fn no_font_of_the_system_with_the_letters_is_pdf_no_font_and_nothing_written() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    fs::write(
        folder.join("transcript.jsonl"),
        TRANSCRIPT.replace("Bonjour à tous.", "Bonjour, 会议纪要."),
    )
    .unwrap();
    let conf = system(dir.path(), &["NotoSans-Regular-subset.ttf", "NotoSans-Bold-subset.ttf"]);
    let to = dir.path().join("m.pdf");

    let ran = run_on(
        &conf,
        &[folder.to_str().unwrap(), "--format", "pdf", "--lang", "fr"],
        &words(&to).to_string(),
    );

    assert_eq!(ran.code, Some(1));
    assert_eq!(ran.lines, [json!({"event": "failed", "code": "pdf.no_font"})]);
    assert!(
        ran.said.starts_with("kitokey-export: ") && ran.said.lines().count() == 1,
        "{}",
        ran.said
    );
    assert!(!ran.said.contains('会'), "the sentence says no word of the meeting: {}", ran.said);
    assert!(!to.exists());
}

/// The dates the shell hands over for an `.ics` (D117), as `exporting/v1`'s input carries them.
fn dates() -> Value {
    json!([
        {"id": "a1", "date": "2026-11-27", "what": "Écrire la page, vite; bien", "who": "Sam", "passage": "Sam écrit la page.\nVendredi."},
        {"id": "a2", "date": "2026-12-31", "what": "Clore", "who": null, "passage": null},
        {"id": "a3", "date": "2027-01-04", "what": "Relire"}
    ])
}

#[test]
fn ics_is_written_one_event_per_date_named_by_the_minutes_title() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let to = dir.path().join("dates.ics");
    let mut input = words(&to);
    input["dates"] = dates();

    let ran = run(&[folder.to_str().unwrap(), "--format", "ics", "--lang", "fr"], &input.to_string());

    assert!(ran.success, "{}", ran.said);
    let written = fs::read_to_string(&to).unwrap();
    assert_eq!(ran.lines, [json!({"event": "written", "file": to, "bytes": written.len()})]);
    let calendar = icalendar::parser::read_calendar(&icalendar::parser::unfold(&written))
        .unwrap()
        .components
        .into_iter()
        .map(|event| {
            let get = |name: &str| {
                let property = event.properties.iter().find(|p| p.name.as_str() == name).unwrap();
                property.val.as_str().to_string()
            };
            (get("UID"), get("DTSTART"), get("SUMMARY"), get("DESCRIPTION"))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        calendar,
        [
            (
                "a1-2026-11-20_09-30@kitokey".into(),
                "20261127".into(),
                "Écrire la page, vite; bien — Sam".into(),
                "Sam écrit la page.\nVendredi.\n\nPrix & essai".into()
            ),
            (
                "a2-2026-11-20_09-30@kitokey".into(),
                "20261231".into(),
                "Clore".into(),
                "Prix & essai".into()
            ),
            (
                "a3-2026-11-20_09-30@kitokey".into(),
                "20270104".into(),
                "Relire".into(),
                "Prix & essai".into()
            ),
        ]
    );
}

#[test]
fn ics_of_a_folder_with_neither_summary_nor_transcript_is_named_by_the_input() {
    let dir = tempfile::tempdir().unwrap();
    let folder = dir.path().join("2026-11-20_09-30");
    fs::create_dir(&folder).unwrap();
    let to = dir.path().join("dates.ics");
    let mut input = words(&to);
    input["dates"] = json!([{"id": "a1", "date": "2026-11-27", "what": "Relire"}]);

    let ran = run(
        &[folder.to_str().unwrap(), "--format", "ics", "--lang", "en", "--without-summary"],
        &input.to_string(),
    );

    assert!(ran.success, "the dates are the file: meeting.empty does not apply ({})", ran.said);
    assert!(
        fs::read_to_string(&to)
            .unwrap()
            .contains("\r\nDESCRIPTION:Réunion du 20 nov. 2026\r\n")
    );
}

#[test]
fn ics_without_its_dates_or_with_dates_not_exporting_v1s_is_a_sentence_alone_and_nothing_written() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let to = dir.path().join("dates.ics");
    let item = json!({"id": "a1", "date": "2026-11-27", "what": "Relire"});
    let mut cases = vec![Value::Null, json!([]), json!("a1"), json!([item, item])];
    for (field, wrong) in [
        ("id", json!("A 1")),
        ("id", json!("")),
        ("id", json!("-a")),
        ("id", json!("a".repeat(65))),
        ("date", json!("2026-02-30")),
        ("date", json!("27/11/2026")),
        ("what", json!("")),
        ("what", json!("deux\nlignes")),
        ("what", Value::Null),
        ("who", json!("")),
        ("who", json!("deux\nlignes")),
        ("who", json!(3)),
        ("passage", json!("")),
        ("passage", json!(["a"])),
    ] {
        let mut wrong_item = item.clone();
        wrong_item[field] = wrong;
        cases.push(json!([wrong_item]));
    }
    cases.push(json!([{"date": "2026-11-27", "what": "Relire"}]));

    for dates in cases {
        let mut input = words(&to);
        if !dates.is_null() {
            input["dates"] = dates.clone();
        }
        let ran = run(&[folder.to_str().unwrap(), "--format", "ics", "--lang", "fr"], &input.to_string());
        assert_eq!(ran.code, Some(2), "{dates}: {}", ran.said);
        assert!(ran.lines.is_empty(), "{dates}: no line, no code: the caller's error");
        assert!(ran.said.starts_with("kitokey-export: "), "{}", ran.said);
        assert!(
            !ran.said.contains("Relire") && !ran.said.contains("lignes"),
            "no word of the input: {}",
            ran.said
        );
        assert!(!to.exists(), "{dates}: nothing written");
    }
}

#[test]
fn another_format_ignores_the_dates() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let to = dir.path().join("réunion.md");
    let mut input = words(&to);
    input["dates"] = json!("not even an array");

    let ran = run(&[folder.to_str().unwrap(), "--format", "md", "--lang", "fr"], &input.to_string());

    assert!(ran.success, "{}", ran.said);
    assert_eq!(
        fs::read_to_string(&to).unwrap(),
        markdown(&Meeting::read(&folder).unwrap(), Include::all(), &labels())
    );
}

/// D210 (#1024): the Word document says the language `--lang` gives, as the page and the PDF do, so a
/// screen reader reads it with that language's voice: `w:lang` in the document's defaults, a region
/// added to a bare language as Word names it.
#[test]
fn docx_says_its_language_in_its_defaults_as_lang_gives_it() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    for (lang, said) in [("fr", "fr-FR"), ("en", "en-US"), ("fr-CA", "fr-CA")] {
        let to = dir.path().join(format!("réunion-{lang}.docx"));
        let ran = run(
            &[folder.to_str().unwrap(), "--format", "docx", "--lang", lang],
            &words(&to).to_string(),
        );
        assert!(ran.success, "{lang}: {}", ran.said);
        let mut archive = zip::ZipArchive::new(fs::File::open(&to).unwrap()).unwrap();
        let styles = std::io::read_to_string(archive.by_name("word/styles.xml").unwrap()).unwrap();
        let defaults = styles
            .split_once("<w:docDefaults>")
            .and_then(|(_, rest)| rest.split_once("</w:docDefaults>"))
            .map(|(inside, _)| inside)
            .unwrap_or_else(|| panic!("{lang}: no w:docDefaults: {styles}"));
        let run = defaults
            .split_once("<w:rPrDefault>")
            .and_then(|(_, rest)| rest.split_once("</w:rPrDefault>"))
            .map(|(inside, _)| inside)
            .unwrap_or_else(|| panic!("{lang}: no w:rPrDefault: {defaults}"));
        assert!(
            run.contains(&format!("<w:lang w:val=\"{said}\" />")) || run.contains(&format!("<w:lang w:val=\"{said}\"/>")),
            "{lang}: the defaults' run says no {said}: {run}"
        );
        assert_eq!(
            styles.matches("<w:lang ").count(),
            1,
            "{lang}: one language, the defaults': {styles}"
        );
    }
}

/// The program started as the shell starts it under a making's id (ADR-0007), its logs in `logs`.
fn run_logged(args: &[&str], input: &str, trace: Option<&str>, logs: &Path) -> Ran {
    let mut command = Command::new(env!("CARGO_BIN_EXE_kitokey-export"));
    command
        .args(args)
        .env("KITOKEY_LOG_DIR", logs)
        .env_remove("KITOKEY_LOG")
        .env_remove("KITOKEY_TRACE");
    if let Some(trace) = trace {
        command.env("KITOKEY_TRACE", trace);
    }
    let child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the program starts");
    ran(child, input)
}

/// Every line the logs' folder holds, each file's, as JSON; and their text whole.
fn logged(logs: &Path) -> (Vec<Value>, String) {
    let mut text = String::new();
    for entry in fs::read_dir(logs).unwrap() {
        text += &fs::read_to_string(entry.unwrap().path()).unwrap();
    }
    let lines = text.lines().map(|line| serde_json::from_str(line).expect(line)).collect();
    (lines, text)
}

/// A meeting that cannot be read is logged with the file and the reason, and none of its text.
#[test]
fn a_meeting_that_cannot_be_read_is_logged_with_its_file_and_why() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    fs::write(folder.join("session.json"), "Hirondelle").unwrap();
    let logs = tempfile::tempdir().unwrap();
    let ran = run_logged(
        &[folder.to_str().unwrap(), "--format", "md", "--lang", "fr"],
        &words(&dir.path().join("m.md")).to_string(),
        Some("making-42"),
        logs.path(),
    );
    assert!(!ran.success);
    let (lines, text) = logged(logs.path());
    let last = lines.last().expect("the failure is logged");
    assert_eq!(last["code"], "meeting.unreadable", "{text}");
    let why = last["detail"].as_str().unwrap_or_default();
    assert!(why.contains("session.json") && why.contains("line 1"), "{text}");
    assert!(
        !text.contains("Hirondelle") && !text.contains(&*dir.path().to_string_lossy()),
        "{text}"
    );
}

/// D213 (#1176): `exporting/v1`'s promise — its logs follow ADR-0007 under `KITOKEY_TRACE` when it is
/// given —: a line under the making's id says the format and the outcome, a failure its code; no word of
/// the meeting, no path beyond its folder's name; without `KITOKEY_TRACE`, nothing is logged.
#[test]
fn an_export_logs_its_format_and_outcome_under_the_makings_id_and_nothing_of_the_meeting() {
    let dir = tempfile::tempdir().unwrap();
    let folder = meeting(dir.path());
    let to = dir.path().join("réunion.docx");
    let nowhere = dir.path().join("gone").join("m.md");
    for (format, to, outcome) in [("docx", &to, None), ("md", &to, None), ("md", &nowhere, Some("file.unwritable"))] {
        let logs = tempfile::tempdir().unwrap();
        let ran = run_logged(
            &[folder.to_str().unwrap(), "--format", format, "--lang", "fr"],
            &words(to).to_string(),
            Some("making-42"),
            logs.path(),
        );
        assert_eq!(ran.success, outcome.is_none(), "{format}: {}", ran.said);
        let (lines, text) = logged(logs.path());
        assert!(!lines.is_empty(), "{format}: nothing logged under KITOKEY_TRACE");
        for line in &lines {
            assert_eq!(line["span"]["trace"], "making-42", "{line}");
            assert_eq!(line["span"]["program"], "export", "{line}");
        }
        let last = lines.last().unwrap();
        assert_eq!(last["format"], format, "{format}: the format said: {text}");
        match outcome {
            None => assert_eq!(last["message"], "export.written", "{format}: {text}"),
            Some(code) => {
                assert_eq!(last["message"], "export.failed", "{format}: {text}");
                assert_eq!(last["code"], code, "{format}: {text}");
                let why = last["detail"].as_str().unwrap_or_default();
                assert!(why.contains("(os error "), "{format}: the system's own reason: {text}");
            }
        }
        assert!(
            text.contains("2026-11-20_09-30"),
            "{format}: the folder's name, to tell meetings apart: {text}"
        );
        for said in [
            "Bonjour",
            "Prix",
            "49 €",
            "Points forts",
            "Réunion du 20 nov",
            "réunion.docx",
            &*dir.path().to_string_lossy(),
        ] {
            assert!(!text.contains(said), "{format}: the log holds {said:?}: {text}");
        }
    }
    // Without a making's id, nothing: a person's run in a terminal leaves no log.
    let logs = tempfile::tempdir().unwrap();
    let ran = run_logged(
        &[folder.to_str().unwrap(), "--format", "md", "--lang", "fr"],
        &words(&to).to_string(),
        None,
        logs.path(),
    );
    assert!(ran.success, "{}", ran.said);
    assert_eq!(fs::read_dir(logs.path()).unwrap().count(), 0, "a log without KITOKEY_TRACE");
}
