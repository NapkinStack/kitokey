//! The voices step's program (ADR-0023, D199): `kitokey-voices <meeting-folder> --segmentation <file>
//! --embedding <file> --threshold <x>`. The number of voices is read from the folder's
//! `voices.json`, where the shell wrote it. Exit 0: `voices.json` written. The output's lines are
//! JSON: `hearing` once the meeting is judged, `written` with where the engine ran, or `failed`.

use std::{io::Write, path::Path, process::ExitCode, time::Instant};

use kitokey_transcription::log;
use kitokey_voices::{Outcome, sherpa::Sherpa, tell};
use serde_json::json;
use tracing::{error, info};

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    if std::env::args_os().skip(1).eq(["--version"]) {
        println!("kitokey-voices {VERSION}");
        return ExitCode::SUCCESS;
    }
    let _run = log::start("voices");
    let args: Vec<String> = std::env::args_os().skip(1).filter_map(|arg| arg.into_string().ok()).collect();
    let all_text = args.len() + 1 == std::env::args_os().count();
    let outcome = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        _ if !all_text => Err("an argument is not text".to_string()),
        [
            folder,
            "--segmentation",
            segmentation,
            "--embedding",
            embedding,
            "--threshold",
            threshold,
        ] => match threshold.parse::<f32>() {
            Ok(threshold) if (0.0..=1.0).contains(&threshold) => run(
                Path::new(folder),
                Sherpa {
                    segmentation: segmentation.into(),
                    embedding: embedding.into(),
                    threshold,
                },
            ),
            _ => Err("the threshold is a number from 0 to 1".to_string()),
        },
        _ => Err("usage: kitokey-voices <meeting-folder> --segmentation <file> --embedding <file> --threshold <0..1>".to_string()),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(why) => {
            error!(detail = %why, "voices.failed");
            let _ = writeln!(std::io::stdout(), "{}", json!({ "event": "failed" }));
            eprintln!("kitokey-voices: {why}");
            ExitCode::FAILURE
        }
    }
}

fn run(folder: &Path, mut engine: Sherpa) -> Result<(), String> {
    let began = Instant::now();
    // The folder's name, never its path: the path says whose meetings and where.
    let session = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    info!(session = %session, "voices.started");
    if !folder.join("session.json").is_file() {
        return Err("this folder is not a session: it holds no session.json".into());
    }
    let (name, model) = kitokey_voices::Diarizer::name(&engine);
    let _ = writeln!(
        std::io::stdout(),
        "{}",
        json!({ "event": "hearing", "engine": name, "model": model })
    );
    let Outcome::Written { told, ran_on } = tell(folder, &mut engine).map_err(|error| error.to_string())?;
    info!(told, milliseconds = began.elapsed().as_millis() as u64, "voices.written");
    let _ = writeln!(
        std::io::stdout(),
        "{}",
        json!({ "event": "written", "file": folder.join("voices.json"), "told": told, "ran_on": ran_on })
    );
    Ok(())
}
