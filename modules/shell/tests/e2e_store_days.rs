//! `scripts/e2e/store_days.py`: the store captures' meetings fall on working days, whatever the day of the run (#2011).
//! Unix only, as the module's other tests that drive its scripts.
#![cfg(unix)]

use std::process::Command;

/// The days for a run on a Monday, on a Sunday, on 28 December and on 3 January, then every run of three years judged.
const PLAY: &str = r#"
import datetime as dt, sys
sys.path.insert(0, sys.argv[1])
from e2e.store_days import store_days
for run in ("2026-11-16", "2026-11-22", "2026-12-28", "2027-01-03"):
    print(run, *[day.strftime("%a%d%b") for day in store_days(dt.date.fromisoformat(run), 6)])
wrong = []
for later in range(3 * 366):
    run = dt.date(2026, 1, 1) + dt.timedelta(days=later)
    days = store_days(run, 6)
    if len(set(days)) != 6 or days != sorted(days) or days[-1] >= run or any(
            day.weekday() >= 5 or day.strftime("%m-%d") in ("12-25", "01-01") for day in days):
        wrong.append(str(run))
print("wrong", len(wrong), *wrong[:3])
"#;

#[test]
fn the_captures_meetings_fall_on_working_days_before_the_run() {
    let output = Command::new("python3")
        .args(["-c", PLAY, &format!("{}/scripts", env!("CARGO_MANIFEST_DIR"))])
        .env("PYTHONDONTWRITEBYTECODE", "1")
        .env("LC_ALL", "C")
        .output()
        .expect("python3");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    assert_eq!(
        String::from_utf8_lossy(&output.stdout).lines().collect::<Vec<_>>(),
        [
            "2026-11-16 Mon02Nov Wed04Nov Fri06Nov Mon09Nov Wed11Nov Fri13Nov",
            "2026-11-22 Mon09Nov Wed11Nov Fri13Nov Mon16Nov Wed18Nov Fri20Nov",
            "2026-12-28 Fri11Dec Mon14Dec Wed16Dec Fri18Dec Tue22Dec Thu24Dec",
            "2027-01-03 Wed16Dec Fri18Dec Tue22Dec Thu24Dec Tue29Dec Thu31Dec",
            "wrong 0",
        ]
    );
}
