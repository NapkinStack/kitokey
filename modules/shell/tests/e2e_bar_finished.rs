//! `scripts/e2e/bar_finished.py`: the recording bar is pressed and captured once it has finished growing AND is drawn at
//! that size (#1398, #1854). Played without Selenium, on GitHub's own red picture (run 51264056027: the window at its
//! size, its lower half not drawn yet), on a whole one, and on the dark theme's ground. Unix only, as the module's other tests
//! that drive its scripts.
#![cfg(unix)]

use std::process::Command;

/// The pictures judged, then the wait on a page that answers as told: what it returns, and the FAILs it says.
const PLAY: &str = r#"
import pathlib, subprocess, sys
sys.path.insert(0, sys.argv[1])
from e2e import bar_finished, report
half, whole = (pathlib.Path(sys.argv[2], f"{name}.png").read_bytes() for name in ("half", "whole"))
# The dark theme's ground, as a capture of the bar at rest holds it.
dark = subprocess.run(["magick", "-size", "464x76", "xc:rgb(30,33,41)", "png:-"], capture_output=True, check=True).stdout
OPENED, ROW = [12, 4, 440, 188], [12, 4, 440, 48]
print("half", bar_finished.drawn(half, OPENED))
print("whole", bar_finished.drawn(whole, OPENED))
print("dark", bar_finished.drawn(dark, ROW))
print("not grown", bar_finished.drawn(dark, OPENED))

class Page:
    """Each reading of the page in turn, the last one said again; the same for its pictures."""
    def __init__(self, sizes, pictures):
        self.sizes, self.pictures, self.taken = sizes, pictures, 0
    def execute_async_script(self, _script):
        return self.sizes.pop(0) if len(self.sizes) > 1 else self.sizes[0]
    def picture(self):
        self.taken += 1
        return self.pictures.pop(0) if len(self.pictures) > 1 else self.pictures[0]

def played(name, sizes, pictures):
    page, before = Page(sizes, pictures), len(report.FAILED)
    bar_finished.wait_finished(page, page.picture, 0.5)
    print(name, "taken", page.taken, "failed", len(report.FAILED) - before)

still, growing = {"still": True, "box": OPENED}, {"still": False, "box": OPENED}
played("no bar", [None], [half])
played("grows then drawn", [growing, still], [half, whole])
played("never drawn", [still], [half])
played("never still", [growing], [whole])
"#;

#[test]
fn a_bar_half_drawn_is_waited_for_and_a_whole_one_is_not() {
    let root = env!("CARGO_MANIFEST_DIR");
    if Command::new("magick").arg("-version").output().is_err() {
        eprintln!("NOT RUN: ImageMagick's magick is not there");
        return;
    }
    let output = Command::new("python3")
        .args(["-c", PLAY, &format!("{root}/scripts"), &format!("{root}/tests/bar_drawn")])
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .output()
        .expect("python3");
    let said = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    for wanted in [
        "half False",
        "whole True",
        "dark True",
        "not grown False",
        "no bar taken 0 failed 0",
        "grows then drawn taken 2 failed 0",
        "never still taken 0 failed 1",
    ] {
        assert!(said.lines().any(|line| line == wanted), "« {wanted} » not said:\n{said}");
    }
    let never = said.lines().find(|line| line.starts_with("never drawn")).unwrap_or_default();
    assert!(never.ends_with("failed 1"), "a bar never drawn is no FAIL:\n{said}");
}
