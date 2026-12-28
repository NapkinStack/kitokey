//! TEMPORARY, never merged (#2038): how often `later.rs` is refused a rename, on this system.
#[test]
fn later_again() {
    let mut refused = 0;
    for _ in 0..60 {
        let run = std::process::Command::new(env!("CARGO"))
            .args([
                "test",
                "--locked",
                "--test",
                "later",
                "--",
                "--skip",
                "takes_up_the_rest",
                "--skip",
                "in_the_middle",
            ])
            .output()
            .unwrap();
        let said = String::from_utf8_lossy(&run.stdout).into_owned();
        assert!(said.contains("test result:"), "{}", String::from_utf8_lossy(&run.stderr));
        for line in said.lines().filter(|line| line.contains("not renamed") || line.contains("FAILED")) {
            println!("{line}");
        }
        refused += usize::from(!run.status.success());
    }
    assert_eq!(refused, 0, "runs of 60 that failed");
}
