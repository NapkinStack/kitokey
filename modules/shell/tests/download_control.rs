//! D222: a model on disk deleted, the model in use giving way to the recommended one, and a service not set up said
//! « To set up » — what the window's download control and engine cards rest on (D218's screens 8 and 10) —, and the
//! sidebar's line while the engines arrive drawn by its own rules alone (screen 9). Pressed, the control is its progress
//! at once, and the time left is this fetch's.

mod page;
mod shell_sources;

use std::{fs, io, path::Path, process::Command};

use kitokey_shell::{
    model,
    settings::Settings,
    words::{Failure, Language, window},
};

#[test]
fn a_model_deleted_leaves_the_disk_with_its_part_and_says_the_bytes_it_freed() {
    // D222 2: confirmed, the file leaves the disk — and a part a cut fetch left beside it, never resumed after —; the
    // bytes freed are the file's, as the dialog said them. Not on disk, there is nothing to delete.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml-small.bin");
    fs::write(&to, vec![7u8; 4096]).unwrap();
    fs::write(model::part(&to), b"cut").unwrap();
    model::ask(folder.path(), &["ggml-small.bin".into(), "waits.bin".into()]);
    assert_eq!(model::delete(&to).unwrap(), 4096);
    assert!(!to.exists() && !model::part(&to).exists());
    assert!(model::delete(&to).is_err(), "a model not on disk is not deleted again");
    assert!(
        model::delete(&folder.path().join("waits.bin")).is_err(),
        "nor one that waits its turn"
    );
    assert_eq!(
        model::asked(folder.path()),
        ["waits.bin"],
        "the deleted one never comes back by the queue"
    );
}

#[test]
fn a_part_the_system_keeps_refuses_the_deletion_the_model_still_whole() {
    // D222 2: never an error said for a model already gone, still asked for and still in the settings.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml-kept.bin");
    fs::write(&to, b"whole").unwrap();
    fs::create_dir(model::part(&to)).unwrap();
    assert!(model::delete(&to).is_err());
    assert_eq!(fs::read(&to).unwrap(), b"whole");
}

#[test]
fn the_files_stopped_short_are_told_once_each_until_asked_for_again() {
    // D222 3: cancelled then ended is one file short of the sidebar's total, and none once it is asked for again.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml-short.bin");
    model::cancel(&to);
    model::ended(&to, &Err(model::Failed::Cancelled));
    model::cancel(Path::new("/elsewhere/ggml-other.bin"));
    assert_eq!(model::stopped_in(folder.path()), ["ggml-short.bin"]);
    model::ask(folder.path(), &["ggml-short.bin".into()]);
    assert!(model::stopped_in(folder.path()).is_empty());
}

#[test]
fn a_file_cancelled_as_it_came_whole_is_not_said_stopped() {
    // #1828: the sidebar offers « Resume » for each file stopped short; one on disk has nothing left to come.
    let folder = tempfile::tempdir().unwrap();
    let to = folder.path().join("ggml-came.bin");
    model::cancel(&to);
    fs::write(&to, b"whole").unwrap();
    model::ended(&to, &Ok(()));
    assert!(model::stopped_in(folder.path()).is_empty());
    // Deleted since, on the person's word: it did not stop short either.
    model::delete(&to).unwrap();
    assert!(model::stopped_in(folder.path()).is_empty());
}

#[test]
fn the_files_stopped_are_told_in_the_order_they_were_asked_for() {
    // #1811: « Resume » takes them up in that order, never by name.
    let folder = tempfile::tempdir().unwrap();
    let files = ["ggml-second.bin", "a-first-by-name.bin"];
    for file in files {
        model::cancel(&folder.path().join(file));
    }
    model::ended(&folder.path().join(files[0]), &Err(model::Failed::Cancelled));
    assert_eq!(model::stopped_in(folder.path()), files);
}

#[test]
fn a_deletion_the_system_refuses_never_says_the_model_is_not_installed() {
    // D222 2: the file still on disk — no right on its folder, a program holding it —, the row says to check the folder.
    let folder = tempfile::tempdir().unwrap();
    let absent = model::delete(&folder.path().join("gone.bin")).unwrap_err();
    assert_eq!(model::undeleted(&absent), Failure::ModelAbsent);
    let refused = io::Error::from(io::ErrorKind::PermissionDenied);
    assert_eq!(model::undeleted(&refused), Failure::MeetingFile);
}

#[test]
fn the_model_in_use_deleted_gives_way_to_the_recommended_one_and_another_changes_nothing() {
    // D222 2: the transcription model in use deleted, the default — the list's « Recommended » — takes its place.
    let recommended = Settings::default().model;
    let small = recommended.with_file_name("ggml-small.bin");
    let using = Settings {
        model: small.clone(),
        ..Settings::default()
    };
    assert_eq!(using.clone().model_deleted(&small).model, recommended);
    assert_eq!(using.clone().model_deleted(Path::new("/elsewhere/ggml-base.bin")), using);
}

#[test]
fn a_service_not_set_up_says_to_set_up_never_that_a_key_is_missing() {
    // D222 4, D218's screen 10: the online card not set up is something to do, not a fault.
    let english = window(Language::English);
    let french = window(Language::French);
    assert_eq!(english.list.engine_to_set_up, "To set up");
    assert_eq!(french.list.engine_to_set_up, "À configurer");
    let json = format!(
        "{}{}",
        serde_json::to_string(&english).unwrap(),
        serde_json::to_string(&french).unwrap()
    );
    for gone in ["Key missing", "Clé manquante"] {
        assert!(!json.contains(gone), "« {gone} » is still said");
    }
}

#[test]
fn the_sidebars_line_shares_its_class_with_nothing_else() {
    // One class for two things: the line fades as a page does, and a page that arrives is laid out as the line.
    let read = |file: &str| fs::read_to_string(format!("{}/ui/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let page = read("index.html");
    let line = page
        .lines()
        .find(|line| line.contains("id=\"engines-arriving\""))
        .expect("the sidebar's line");
    let class = line.split("class=\"").nth(1).and_then(|rest| rest.split('"').next()).unwrap();
    assert!(read("components.css").contains(&format!("\n.{class} {{")));
    assert!(
        !read("window.css").contains(&format!(".{class} ")),
        "window.css styles .{class} for something else"
    );
    assert!(
        !read("window/draw.js").contains(&format!("\"{class}\"")),
        "the page is given .{class} too"
    );
}

#[test]
fn a_fetch_asked_is_taken_before_the_page_is_answered() {
    // D165: the page reads how far the fetch came as soon as its press is answered. Taken later, by the thread that
    // fetches, that reading found none on: the button stayed as pressed until the next one, a second and a half after.
    // Read from the source: the race is not one a test can make happen at will.
    let shell = shell_sources::shell();
    for name in ["fetch", "llm_fetch"] {
        let start = shell.find(&format!("\nfn {name}(")).unwrap_or_else(|| panic!("no fn {name}"));
        let body = &shell[start..start + shell[start..].find("\n}").unwrap()];
        let thread = body.find("thread::spawn(").expect("it fetches on a thread of its own");
        assert!(
            body.find("taken(").is_some_and(|taken| taken < thread),
            "{name} leaves its thread to take the fetch:{body}"
        );
    }
}

#[test]
fn the_time_left_is_measured_on_this_fetch_never_on_the_one_before() {
    // D143: refused, then asked again: its speed counted from the refused one's start said « environ 23 s » for three.
    let script = r#"
// A Windows checkout ends its lines in CRLF.
const src = require("fs").readFileSync(process.argv[1], "utf8").replace(/\r\n/g, "\n");
const cut = (from, to = "\n}\n") => { const at = src.indexOf(from), end = src.indexOf(to, at); if (at < 0 || end < 0) throw new Error("no " + from); return src.slice(at, end) + "\n}\n"; };
const page = new Function("clock", `
  let makings = null, paintLast = null, lastFetching = null, fetchSpeed = null;
  const Date = { now: () => clock.now }, document = { getElementById: () => null };
  const words = { first_got: "bytes", first_got_left: "left" }, size = () => "", length = (seconds) => Math.round(seconds);
  const fill = (says, ...given) => (says === "left" ? given[2] : says ?? "");
  ${src.match(/^const shareOf = .*$/m)[0]}
  ${cut("function measure(")}
  // Its reading of the fetch, before anything is drawn.
  ${cut("function paintMakings(", "  paintArriving();")}
  return (now, held) => {
    clock.now = now;
    makings = { model_fetching: held === null ? null : { file: "a", held, bytes: 300 } };
    const says = {}, part = { style: {} };
    if (held !== null) measure({ setAttribute() {}, querySelector: () => part }, says, makings.model_fetching);
    paintMakings();
    return says.textContent ?? null;
  };`)({});
console.log(JSON.stringify(JSON.parse(process.argv[2]).map(([now, held]) => page(now, held))));
"#;
    let readings = "[[0,0],[3000,150],[4000,null],[5000,150],[6000,200],[7000,250]]";
    let Ok(output) = Command::new("node")
        .args(["-e", script, &page::holding("function measure("), readings])
        .output()
    else {
        // As tests/meter.rs: owed on a CI runner, which carries Node; said elsewhere.
        assert!(
            std::env::var_os("CI").is_none(),
            "node is not there on this CI runner: measure cannot be run"
        );
        eprintln!("node is not there: measure is not run");
        return;
    };
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let said: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    // 150 left at 50 a second; ended; the next one's bytes alone until its own two seconds: 50 left at 50 a second.
    assert_eq!(said, serde_json::json!(["bytes", 3, null, "bytes", "bytes", 1]));
}
