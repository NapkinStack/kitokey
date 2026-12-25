//! A report that cannot be written (D261): one line of the log, which names the kind of error and no folder.
//! Alone in its program: the reports' folder and the log are a whole program's.

use std::{
    fs, io,
    sync::{Arc, Mutex},
};

use kitokey_shell::errors::{not_started, reports};

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<u8>>>);

impl io::Write for Log {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_report_that_cannot_be_written_is_one_line_of_the_log_without_its_path() {
    let folder = tempfile::Builder::new().prefix("marguerite").tempdir().unwrap();
    let nowhere = folder.path().join("a file").join("reports");
    fs::write(folder.path().join("a file"), "").unwrap();
    let why = fs::create_dir_all(&nowhere).unwrap_err().kind();
    let log = Log::default();
    let writer = log.clone();
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_writer(move || writer.clone())
        .init();
    reports::keep_in(&nowhere);
    reports::report("kitokey-export", not_started(&io::Error::other("marguerite")), None);
    let said = String::from_utf8(log.0.lock().unwrap().clone()).unwrap();
    let line: serde_json::Value = serde_json::from_str(&said).unwrap();
    assert_eq!(line["message"], "shell.error_not_reported");
    assert_eq!(line["why"], format!("{why:?}"));
    assert!(!said.contains("marguerite"), "{said}");
}
