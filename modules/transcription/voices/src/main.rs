//! The voices step's program (ADR-0023, D199): `kitokey-voices <meeting-folder> --segmentation <file>
//! --embedding <file> --threshold <x>`, on this computer, or `--provider <address> --model <name>`, by
//! a service (D240), its key in `KITOKEY_PROVIDER_KEY`; `--test` in the folder's place tries that service
//! on a few seconds of the program's own speech, nothing of a meeting read or written. The number of voices
//! is read from the folder's `voices.json`, where the shell wrote it. Exit 0: `voices.json` written. The output's
//! lines are JSON: `hearing` once the meeting is judged, `sending` just before its sound is sent to a service, `written`
//! with the voices the engine told and where it ran, or `failed`, with the `code` of its cause when a person acts on
//! it (README, *The voices by a service*).

use std::{io::Write, path::Path, process::ExitCode, time::Instant};

use kitokey_transcription::{
    fault, log,
    online::{Refused, key},
};
use kitokey_voices::{Diarizer, Outcome, online::Online, sherpa::Sherpa, tell};
use serde_json::json;
use tracing::{error, info};

/// The version this program says (`--version`): the package's, named when it is built
/// (`KITOKEY_VERSION`, D78), Cargo's when unset or empty.
const VERSION: &str = match option_env!("KITOKEY_VERSION") {
    Some(version) if !version.is_empty() => version,
    _ => env!("CARGO_PKG_VERSION"),
};

/// A failure a sentence says, no cause a person acts on named.
fn plain(why: impl Into<String>) -> Refused {
    Refused {
        code: None,
        why: why.into(),
    }
}

fn main() -> ExitCode {
    if std::env::args_os().skip(1).eq(["--version"]) {
        println!("kitokey-voices {VERSION}");
        return ExitCode::SUCCESS;
    }
    let _run = log::start("voices");
    fault::watch();
    let args: Vec<String> = std::env::args_os().skip(1).filter_map(|arg| arg.into_string().ok()).collect();
    let all_text = args.len() + 1 == std::env::args_os().count();
    let outcome = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        _ if !all_text => Err(plain("an argument is not text")),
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
                &mut Sherpa {
                    segmentation: segmentation.into(),
                    embedding: embedding.into(),
                    threshold,
                },
            ),
            _ => Err(plain("the threshold is a number from 0 to 1")),
        },
        // Sent nowhere before the shell asked the person to agree to the host, as for the transcript.
        ["--test", "--provider", provider, "--model", model] => service(provider, model).and_then(|service| service.tested()),
        [folder, "--provider", provider, "--model", model] => {
            // From this line on, some of the call's sound may be at the service, whatever comes next.
            let leaving = |host: &str| {
                let _ = writeln!(std::io::stdout(), "{}", json!({ "event": "sending", "engine": host }));
            };
            service(provider, model).and_then(|service| run(Path::new(folder), &mut service.telling(leaving)))
        }
        _ => Err(plain(
            "usage: kitokey-voices <meeting-folder> --segmentation <file> --embedding <file> --threshold <0..1> \
             | --provider <address> --model <name> | --test --provider <address> --model <name>",
        )),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(Refused { code, why }) => {
            error!(detail = %why, code, "voices.failed");
            let mut said = json!({ "event": "failed" });
            if let Some(code) = code {
                said["code"] = code.into();
            }
            let _ = writeln!(std::io::stdout(), "{said}");
            eprintln!("kitokey-voices: {why}");
            ExitCode::FAILURE
        }
    }
}

fn service(provider: &str, model: &str) -> Result<Online, Refused> {
    Online::new(provider, model, key().as_deref()).map_err(|why| Refused {
        code: Some("settings.invalid"),
        why,
    })
}

fn run(folder: &Path, engine: &mut dyn Diarizer) -> Result<(), Refused> {
    let began = Instant::now();
    // The folder's name, never its path: the path says whose meetings and where.
    let session = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    info!(session = %session, "voices.started");
    if !folder.join("session.json").is_file() {
        return Err(plain("this folder is not a session: it holds no session.json"));
    }
    let (name, model) = engine.name();
    let _ = writeln!(
        std::io::stdout(),
        "{}",
        json!({ "event": "hearing", "engine": name, "model": model })
    );
    let Outcome::Written { told, voices, ran_on } =
        tell(folder, engine).map_err(|error| error.downcast::<Refused>().unwrap_or_else(|error| plain(error.to_string())))?;
    info!(told, voices, milliseconds = began.elapsed().as_millis() as u64, "voices.written");
    let _ = writeln!(
        std::io::stdout(),
        "{}",
        json!({ "event": "written", "file": folder.join("voices.json"), "told": told, "voices": voices, "ran_on": ran_on })
    );
    Ok(())
}
