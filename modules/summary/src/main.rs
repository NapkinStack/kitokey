//! `kitokey-summary` — writes the minutes of a session from its transcript, with no window.
//!
//!     kitokey-summary <session-folder> --provider <address> --model <name> [--structure <name> | --format <file>]
//!     kitokey-summary --test --provider <address> --model <name>
//!     kitokey-summary --names <session-folder> --provider <address> --model <name>
//!
//! The second asks the provider one sentence of its own, nothing of a meeting, and says
//! whether the model answered: what the settings' *Tester* runs. The third proposes a name for the
//! voices nobody named, each with the line that holds it, asks this computer alone and writes nothing.
//!
//! The address speaks the OpenAI protocol: a model on the machine or an online one. A key,
//! when the provider wants one, is read from `KITOKEY_PROVIDER_KEY` and written nowhere.
//!
//! It says what happens as one JSON object per line on its output — `sending`, then
//! `written` — and what failed in one sentence on the error stream. Whatever fails, the
//! transcript is untouched and the minutes that were there are still there.
//!
//! What it does is logged — never what was said — in the user's state folder (`log`).

use std::{
    fs,
    io::Write,
    path::Path,
    process::ExitCode,
    time::{Duration, Instant},
};

use kitokey_summary::{
    JOINED, Made, Refused, Segment, Structure, TEST, divided, format, half, half_of_two, in_language, joined, language_of, log, minutes_in,
    naming, parts,
    provider::{Answer, Provider},
    read_transcript, reported, request_joined, request_named, request_shaped, shape, shape_of_part, smaller, speakers, structure,
    write_minutes,
};
use serde_json::json;
use tracing::{error, info, warn};

/// The version this program says (`--version`): the package's, named when it is built
/// (`KITOKEY_VERSION`, D78), Cargo's when unset or empty.
const VERSION: &str = match option_env!("KITOKEY_VERSION") {
    Some(version) if !version.is_empty() => version,
    _ => env!("CARGO_PKG_VERSION"),
};

fn main() -> ExitCode {
    // Asked by a package or a person, answered before anything is logged or read.
    if std::env::args_os().skip(1).eq(["--version"]) {
        println!("kitokey-summary {VERSION}");
        return ExitCode::SUCCESS;
    }
    let _run = log::start("summary");
    // Arguments that are not text are refused like any other mistake, not with a crash.
    let args: Vec<String> = std::env::args_os().skip(1).filter_map(|arg| arg.into_string().ok()).collect();
    let all_text = args.len() + 1 == std::env::args_os().count();
    let outcome = match args.iter().map(String::as_str).collect::<Vec<_>>()[..] {
        _ if !all_text => Err(Refused("an argument is not text".into(), None)),
        ["--test", "--provider", address, "--model", model] | ["--test", "--model", model, "--provider", address] => test(address, model),
        ["--names", folder, ref options @ ..] if !folder.starts_with("--") => match options_of(options) {
            Some((address, model, None, None)) => propose(Path::new(folder), address, model),
            _ => Err(Refused(USAGE.into(), None)),
        },
        [folder, ref options @ ..] if !folder.starts_with("--") => match options_of(options) {
            Some((address, model, None, None)) => summarise(Path::new(folder), address, model, None),
            Some((address, model, Some(name), None)) => match structure(name) {
                Some(structure) => summarise(Path::new(folder), address, model, Some(structure)),
                None => Err(Refused(format!("{name} is not a structure: {USAGE}"), None)),
            },
            // A format a person made (D129): read before anything is sent; one it cannot read is a wrong argument.
            Some((address, model, None, Some(file))) => match std::fs::read_to_string(file) {
                Ok(text) => match format(&text) {
                    Ok(structure) => summarise(Path::new(folder), address, model, Some(structure)),
                    Err(why) => Err(Refused(format!("{file}: {why}"), None)),
                },
                Err(why) => Err(Refused(format!("{file} cannot be read: {why}"), None)),
            },
            _ => Err(Refused(USAGE.into(), None)),
        },
        _ => Err(Refused(USAGE.into(), None)),
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(Refused(why, code)) => {
            error!(detail = %why, code, "summary.failed");
            // The cause, when a person acts on it differently: the output's last line (summarising/v1).
            if let Some(code) = code {
                let _ = writeln!(std::io::stdout(), "{}", json!({ "event": "failed", "code": code }));
            }
            eprintln!("kitokey-summary: {why}");
            ExitCode::FAILURE
        }
    }
}

/// Asks the provider the test's sentence, with a minute's patience: answered, the model is there
/// and the key is taken.
fn test(address: &str, model: &str) -> Result<(), Refused> {
    let key = key()?;
    let provider = Provider::new(address, model, key.as_deref(), Duration::from_secs(60))?;
    info!(host = %provider.host(), model, key = key.is_some(), "summary.testing");
    say_sending(&provider, TEST.chars().count())?;
    let asked = Instant::now();
    provider.ask(TEST)?;
    info!(milliseconds = asked.elapsed().as_millis() as u64, "summary.answered");
    let _ = writeln!(
        std::io::stdout(),
        "{}",
        json!({ "event": "answered", "host": provider.host(), "model": provider.model() })
    );
    Ok(())
}

/// Said before anything leaves, and after the address was read: where it goes, and how much. A model that does not run
/// where its address says is refused before.
fn say_sending(provider: &Provider, characters: usize) -> Result<(), Refused> {
    provider.runs_where_it_says()?;
    let sending = json!({ "event": "sending", "host": provider.host(), "model": provider.model(), "characters": characters });
    if writeln!(std::io::stdout(), "{sending}").is_err() {
        return Err(Refused("nothing was sent: what is sent could not be said first".into(), None));
    }
    Ok(())
}

/// The key, when the provider wants one: from `KITOKEY_PROVIDER_KEY`, written nowhere.
fn key() -> Result<Option<String>, Refused> {
    match kitokey_summary::log::env_os("PROVIDER_KEY").map(std::ffi::OsString::into_string) {
        Some(Ok(key)) => Ok(Some(key)),
        None => Ok(None),
        Some(Err(_)) => Err(Refused(
            "the key in KITOKEY_PROVIDER_KEY is not text".into(),
            Some("settings.invalid"),
        )),
    }
}

/// What the program is given, said when it is given anything else.
const USAGE: &str = "usage: kitokey-summary <session-folder> --provider <address> --model <name> [--structure <name> | --format <file>], \
     or kitokey-summary --test --provider <address> --model <name>, \
     or kitokey-summary --names <session-folder> --provider <address> --model <name>";

/// The minutes' options, in any order, each once: the provider, the model, and the structure or the
/// format's file when there is one (`summarising/v1`, D111, D129).
type Options<'a> = (&'a str, &'a str, Option<&'a str>, Option<&'a str>);

fn options_of<'a>(options: &[&'a str]) -> Option<Options<'a>> {
    let (mut provider, mut model, mut structure, mut format) = (None, None, None, None);
    for pair in options.chunks(2) {
        let [option, value] = pair else { return None };
        let slot = match *option {
            "--provider" => &mut provider,
            "--model" => &mut model,
            "--structure" => &mut structure,
            "--format" => &mut format,
            _ => return None,
        };
        if slot.replace(*value).is_some() {
            return None;
        }
    }
    Some((provider?, model?, structure, format))
}

/// How long an online service has to answer, and how long an engine may say nothing ([`Provider::ask`]).
const PATIENCE: Duration = Duration::from_secs(600);

/// What `read` makes of the provider's answer. An answer that is not minutes is asked for once more — a model's form
/// varies from one answer to the next (#366); so is, in that same once, an answer an engine cut short, a loop being a
/// draw (D141), unless what it was asked can be `divided` (D276); any other failure is not.
fn answered<T>(
    provider: &Provider,
    key: Option<&str>,
    asked: &str,
    divided: bool,
    read: impl Fn(&Answer) -> Result<T, Refused>,
) -> Result<T, Refused> {
    let mut again = true;
    loop {
        let sent = Instant::now();
        let answer = match provider.ask(asked) {
            Err(Refused(why, Some("answer.cut_short"))) if provider.is_engine() && !divided && std::mem::take(&mut again) => {
                info!(detail = %why, "summary.asked_again");
                continue;
            }
            answered => answered?,
        };
        info!(
            milliseconds = sent.elapsed().as_millis() as u64,
            characters = answer.text.chars().count(),
            "summary.answered"
        );
        // A provider that sends the key back in its answer does not get it written in a file.
        if key.is_some_and(|key| !key.is_empty() && answer.text.contains(key)) {
            return Err(Refused(
                format!("{} sent the key back in its answer: nothing was written", provider.named()),
                None,
            ));
        }
        match read(&answer) {
            Err(Refused(why, Some("answer.not_minutes"))) if std::mem::take(&mut again) => {
                info!(detail = %why, "summary.asked_again");
            }
            done => return done,
        }
    }
}

/// The session's transcript, as it is written.
fn transcript_of(folder: &Path) -> Result<String, Refused> {
    // The folder's name, never its path: the path says whose meetings and where.
    let named = folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    info!(session = %named, "summary.started");
    fs::read_to_string(folder.join("transcript.jsonl")).map_err(|error| {
        Refused(
            format!("this session has no transcript to read ({error})"),
            Some("transcript.unusable"),
        )
    })
}

/// Proposes a name for each voice that nobody named, and writes nothing (D253). Each part of the meeting is asked about
/// the voices it holds; of two names for a voice, the first is kept.
fn propose(folder: &Path, address: &str, model: &str) -> Result<(), Refused> {
    let key = key()?;
    let provider = Provider::new(address, model, key.as_deref(), PATIENCE)?;
    if provider.host() != "local" {
        return Err(Refused(
            "names are read on this computer alone: the provider's address is elsewhere, and nothing was sent".into(),
            Some("settings.invalid"),
        ));
    }
    let transcript = transcript_of(folder)?;
    let segments = naming::told(read_transcript(&transcript)?, &transcript, folder);
    let voices = naming::Voices::of(&segments, &speakers(folder));
    info!(segments = segments.len(), voices = voices.unnamed(), "summary.read");
    let requests: Vec<_> = parts(&segments, None).into_iter().filter_map(|part| voices.request(part)).collect();
    let mut proposed = std::collections::BTreeMap::new();
    if !requests.is_empty() {
        let characters = requests.iter().map(|asked| asked.text.chars().count()).sum();
        say_sending(&provider, characters)?;
        info!(
            host = "local",
            model,
            key = key.is_some(),
            characters,
            parts = requests.len(),
            "summary.sending"
        );
    }
    for asked in &requests {
        let provider = Provider::new(address, model, key.as_deref(), PATIENCE)?.shaped(asked.shape.clone());
        let read = answered(&provider, key.as_deref(), &asked.text, false, |answer| {
            voices.read(&answer.text, asked)
        })
        .map_err(|why| match why {
            // The code that has it asked again; names are not minutes (summarising/v1).
            Refused(why, Some("answer.not_minutes")) => Refused(why, Some("provider.failed")),
            other => other,
        })?;
        for (voice, name) in read {
            proposed.entry(voice).or_insert(name);
        }
    }
    info!(voices = voices.unnamed(), proposed = proposed.len(), "summary.proposed");
    let said: serde_json::Map<_, _> = proposed
        .into_iter()
        .map(|(voice, (name, line))| {
            let line = json!({ "speaker": line.speaker, "start": line.start });
            (voice.to_string(), json!({ "name": name, "line": line }))
        })
        .collect();
    let _ = writeln!(std::io::stdout(), "{}", json!({ "event": "proposed", "voices": said }));
    Ok(())
}

fn summarise(folder: &Path, address: &str, model: &str, structure: Option<&Structure>) -> Result<(), Refused> {
    // The making's start, for how long it took (D97): the minutes are written right after.
    let began = Instant::now();
    let transcript = transcript_of(folder)?;
    let segments = read_transcript(&transcript)?;
    // A context that is there and is not text is said: sent without it, the minutes would
    // claim a context they did not have.
    let context = folder.join("context.txt");
    let context = match (fs::symlink_metadata(&context), fs::metadata(&context)) {
        (Err(error), _) if error.kind() == std::io::ErrorKind::NotFound => None,
        (_, Ok(found)) if found.is_file() => match fs::read(&context).map(String::from_utf8) {
            Ok(Ok(text)) => Some(text),
            Ok(Err(_)) => return Err(Refused("context.txt is not text: it must be UTF-8".into(), None)),
            Err(error) => return Err(Refused(format!("context.txt is there and cannot be read ({error})"), None)),
        },
        _ => {
            return Err(Refused(
                "context.txt is there and cannot be read: it is not a file, or leads nowhere".into(),
                None,
            ));
        }
    };
    // The names the user gave its two sides (#1205): none, the request sent before.
    let names = speakers(folder);
    info!(segments = segments.len(), context = context.is_some(), "summary.read");

    let key = key()?;
    let provider = Provider::new(address, model, key.as_deref(), PATIENCE)?;
    // An engine is sent the schema, and asked in its words for that JSON (D141).
    let language = language_of(&transcript);
    let asked_for = |segments: &[Segment], schema: &str| {
        let asked = if provider.is_engine() {
            request_shaped(segments, context.as_deref(), structure, &names, schema)
        } else {
            request_named(segments, context.as_deref(), structure, &names)
        };
        // The language the header names, said to the model by its name (#1473); none, the request as before.
        in_language(asked, language.as_deref())
    };
    // An engine's answer is bounded: a long meeting is asked in parts, then one summary of each two (#1437), and no part
    // holds more text than an answer can (D276).
    let parts: Vec<&[Segment]> = match provider.is_engine().then(|| parts(&segments, structure)) {
        Some(parts) if parts.len() > 1 => parts.into_iter().flat_map(divided).collect(),
        _ => vec![&segments[..]],
    };
    let smaller = |part| smaller(part, structure).filter(|_| provider.is_engine());
    // A part's actions come by subject, to be put together over the whole meeting (D276).
    let schema = if parts.len() > 1 {
        shape_of_part(structure)
    } else {
        shape(structure)
    };
    let characters: usize = parts.iter().map(|part| asked_for(part, &schema).chars().count()).sum();
    say_sending(&provider, characters)?;
    info!(host = %provider.host(), model, key = key.is_some(), characters, parts = parts.len(), "summary.sending");
    let shaped = |schema: &str| Ok::<_, Refused>(Provider::new(address, model, key.as_deref(), PATIENCE)?.shaped(schema.into()));
    let finished = |answer: &str, usage: &serde_json::Value| {
        let cost = reported(&provider.host(), usage);
        let made = Made {
            at: chrono::Local::now().fixed_offset(),
            provider: &provider.host(),
            model,
            context: context.as_deref(),
            cost: cost.clone().ok().flatten(),
            made_in: Some(began.elapsed().as_secs_f64()),
            segments: &segments,
        };
        Ok((minutes_in(answer, &made, structure)?, cost))
    };
    let mut left: std::collections::VecDeque<&[Segment]> = parts.into();
    let mut once = None;
    if left.len() == 1 {
        let whole = smaller(&segments);
        let asked = asked_for(&segments, &schema);
        match answered(&shaped(&schema)?, key.as_deref(), &asked, whole.is_some(), |answer| {
            finished(&answer.text, &answer.usage)
        }) {
            Err(Refused(_, Some("answer.cut_short"))) if whole.is_some() => left = whole.unwrap_or_default().into(),
            done => once = Some(done?),
        }
    }
    let (written, cost, removed) = if let Some((written, cost)) = once {
        (written, cost, 0)
    } else {
        let mut held = Vec::new();
        let schema = shape_of_part(structure);
        let provider = shaped(&schema)?;
        while let Some(part) = left.pop_front() {
            let fewer = smaller(part);
            match answered(&provider, key.as_deref(), &asked_for(part, &schema), fewer.is_some(), |answer| {
                half(&answer.text, part, structure)
            }) {
                Err(Refused(why, Some("answer.cut_short"))) if fewer.is_some() => {
                    info!(detail = %why, "summary.divided");
                    fewer.into_iter().flatten().rev().for_each(|part| left.push_front(part));
                }
                done => held.push(done?),
            }
        }
        let mut removed: usize = held.iter().map(|half| half.removed).sum();
        let joining = shaped(JOINED)?;
        // Neighbours, two by two, until two are left: what they hold is the meeting's, and its summary is written.
        while held.len() > 2 {
            let mut fewer = Vec::new();
            let mut left = held.into_iter();
            while let Some(first) = left.next() {
                let Some(second) = left.next() else {
                    fewer.push(first);
                    break;
                };
                let asked = request_joined(&first, &second, language.as_deref());
                let both = answered(&joining, key.as_deref(), &asked, false, |answer| {
                    half_of_two(&first, &second, &answer.text, &segments, structure)
                })?;
                removed += both.removed;
                fewer.push(both);
            }
            held = fewer;
        }
        let asked = request_joined(&held[0], &held[1], language.as_deref());
        let (written, cost) = answered(&joining, key.as_deref(), &asked, false, |answer| {
            finished(&joined(&held[0], &held[1], &answer.text)?, &answer.usage)
        })?;
        (written, cost, removed)
    };
    // Nor when the title, its marks read, spells it (D48): what is judged is what is written.
    if key.as_deref().is_some_and(|key| !key.is_empty() && written.as_str().contains(key)) {
        return Err(Refused(
            format!("{} sent the key back in its answer: nothing was written", provider.named()),
            None,
        ));
    }
    // Of the answer written alone, and counted: never what it held.
    let removed = removed + written.removed();
    if removed > 0 {
        warn!(removed, "summary.times_removed");
    }
    if let Err(why) = cost {
        warn!(detail = why, "summary.cost_refused");
    }
    write_minutes(folder, &written)
        .map_err(|error| Refused(format!("the minutes could not be written ({error})"), Some("minutes.unwritable")))?;
    info!("summary.written");
    let _ = writeln!(
        std::io::stdout(),
        "{}",
        json!({ "event": "written", "file": folder.join("minutes.md") })
    );
    Ok(())
}
