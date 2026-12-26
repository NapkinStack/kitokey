//! The reports sent (D265, PDR-0014): each as one event of Sentry's envelope format, to the address this Kitokey was
//! built with, off every other thread. A try that fails is silent, and tried again within written limits.

use std::{
    sync::{
        Arc, OnceLock,
        mpsc::{self, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};

use serde_json::{Map, Value, json};

use super::{
    address,
    reports::{self, Report, Reports},
};

/// Where reports go: a relay of ours, over TLS, or a server on this computer, to try it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address(String);

impl Address {
    pub fn of(url: &str) -> Option<Self> {
        address::host(url).map(|_| Self(url.into()))
    }

    /// This Kitokey's: given as it was built (`KITOKEY_REPORTS_URL`) — or, for whoever tries it, `KITOKEY_REPORTS`.
    /// None, and nothing is ever sent nor offered.
    pub fn built() -> Option<Self> {
        match std::env::var("KITOKEY_REPORTS") {
            Ok(tried) => Self::tried(&tried),
            Err(_) => Self::of(option_env!("KITOKEY_REPORTS_URL")?),
        }
    }

    /// One given as Kitokey starts: a server on this computer alone, as the build never compared it with the policy.
    pub fn tried(url: &str) -> Option<Self> {
        Self::of(url).filter(|_| url.starts_with("http://"))
    }

    /// Its host, as the person is shown it.
    pub fn host(&self) -> &str {
        crate::registry::host(&self.0)
    }
}

/// What bounds the sending.
#[derive(Debug, Clone, Copy)]
pub struct Limits {
    /// The longest a try lasts, whatever the server does.
    pub a_try: Duration,
    /// How long after each failed try the next one is, the last for all that follow.
    pub again: &'static [Duration],
    /// The most tries that reach the server in a day, in universal time.
    pub a_day: u32,
}

impl Limits {
    pub const WRITTEN: Self = Self {
        a_try: Duration::from_secs(10),
        again: &[Duration::from_secs(60), Duration::from_secs(10 * 60), Duration::from_secs(60 * 60)],
        a_day: 20,
    };
}

/// `report` as an event: each of its fields once, where the format has a place for it, else among its tags.
fn envelope(report: &Report) -> Result<Vec<u8>, getrandom::Error> {
    // Drawn for this report alone: it tells neither the person nor the computer.
    let mut id = [0; 16];
    getrandom::fill(&mut id)?;
    let id: String = id.iter().map(|byte| format!("{byte:02x}")).collect();
    let Report {
        time,
        version,
        system,
        system_version,
        memory_gb,
        program,
        code,
        step,
        ended,
        place,
        model,
        graphics,
        count,
        reasons,
        model_transcript,
        model_voices,
        model_summary,
    } = report;
    // What a report does not hold is not there: a problem told by the person has no program, end nor count (D269).
    let some = |said: &String| (!said.is_empty()).then(|| said.clone());
    let mut os = Map::from_iter([("name".to_string(), json!(system))]);
    os.extend(system_version.as_ref().map(|version| ("version".to_string(), json!(version))));
    let mut error = json!({ "type": code });
    if let Some(ended) = some(ended) {
        error["value"] = json!(ended);
    }
    if let Some(place) = place {
        error["stacktrace"] = json!({ "frames": [{ "filename": place }] });
    }
    let tags = [
        ("program", some(program)),
        ("count", (*count > 0).then(|| count.to_string())),
        ("memory_gb", memory_gb.map(|memory| memory.to_string())),
        ("step", step.clone()),
        ("model", model.clone()),
        ("card", graphics.as_ref().map(|graphics| graphics.card.clone())),
        ("driver", graphics.as_ref().map(|graphics| graphics.driver.clone())),
        ("driver_version", graphics.as_ref().map(|graphics| graphics.version.clone())),
        ("reasons", some(&reasons.join(","))),
        ("model_transcript", model_transcript.clone()),
        ("model_voices", model_voices.clone()),
        ("model_summary", model_summary.clone()),
    ];
    let tags: Map<String, Value> = tags
        .into_iter()
        .filter_map(|(name, said)| Some((name.to_string(), json!(said?))))
        .collect();
    let event = json!({
        "event_id": id,
        "timestamp": time,
        "platform": "other",
        "level": "error",
        "release": version,
        "contexts": { "os": os },
        "exception": { "values": [error] },
        "tags": tags,
    })
    .to_string();
    let item = json!({ "type": "event", "length": event.len() });
    Ok(format!("{}\n{item}\n{event}\n", json!({ "event_id": id })).into_bytes())
}

/// How a try ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tried {
    Taken,
    /// The server will never take this report: it is not sent again.
    Never,
    /// The server was reached: some of the report may have left.
    Refused,
    Unreached,
}

fn post(address: &Address, report: &Report, limits: Limits) -> Tried {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(limits.a_try))
        // Shorter, to be told from a server that was reached and does not answer.
        .timeout_resolve(Some(limits.a_try / 4))
        .timeout_connect(Some(limits.a_try / 2))
        .http_status_as_error(false)
        .max_redirects(0)
        .user_agent("kitokey")
        .tls_config(crate::tls::config())
        .build()
        .into();
    let Ok(envelope) = envelope(report) else {
        return Tried::Unreached;
    };
    match agent
        .post(&address.0)
        .content_type("application/x-sentry-envelope")
        .send(&envelope[..])
    {
        Ok(answer) if answer.status().is_success() => Tried::Taken,
        Ok(answer) if matches!(answer.status().as_u16(), 400 | 413 | 415) => Tried::Never,
        Err(
            ureq::Error::HostNotFound
            | ureq::Error::ConnectionFailed
            | ureq::Error::Timeout(ureq::Timeout::Resolve | ureq::Timeout::Connect),
        ) => Tried::Unreached,
        Err(ureq::Error::Io(error)) if error.kind() == std::io::ErrorKind::ConnectionRefused => Tried::Unreached,
        Ok(_) | Err(_) => Tried::Refused,
    }
}

enum Woken {
    Seen,
    /// Held until what it asked was tried, then dropped: the other end hears it.
    Pressed(mpsc::Sender<()>),
}

/// The thread that sends the reports that wait, for as long as this is held.
pub struct Sender(mpsc::Sender<Woken>);

impl Sender {
    /// Sends what waits, then what comes; returns at once.
    pub fn begin(address: Address, reports: Arc<Reports>, limits: Limits) -> Self {
        let (wakes, woken) = mpsc::channel();
        thread::spawn(move || {
            let mut failed = 0;
            // What waited leaves first; then, after a try that failed, when the next one is.
            let mut all_left = round(&address, &reports, limits, false);
            let mut next: Option<Instant> = None;
            loop {
                if all_left && next.is_none() {
                    failed = 0;
                } else if next.is_none() {
                    failed += 1;
                    let wait = limits.again.get(failed - 1).or(limits.again.last());
                    next = wait.map(|wait| Instant::now() + *wait);
                }
                let woken = match next {
                    None => woken.recv().map_err(|_| RecvTimeoutError::Disconnected),
                    Some(next) => woken.recv_timeout(next.saturating_duration_since(Instant::now())),
                };
                match woken {
                    // An error seen between two tries waits its turn too.
                    Ok(Woken::Seen) if next.is_some() => {}
                    // A press does not: what was asked leaves, alone, and the next try keeps its time.
                    Ok(Woken::Pressed(_until)) => all_left = round(&address, &reports, limits, true),
                    Ok(Woken::Seen) | Err(RecvTimeoutError::Timeout) => {
                        next = None;
                        all_left = round(&address, &reports, limits, false);
                    }
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        });
        Self(wakes)
    }

    /// An error was seen.
    pub fn seen(&self) {
        let _ = self.0.send(Woken::Seen);
    }

    /// The person asked for a sending: what is given back ends once it was tried.
    pub fn pressed(&self) -> mpsc::Receiver<()> {
        let (until, tried) = mpsc::channel();
        let _ = self.0.send(Woken::Pressed(until));
        tried
    }
}

/// This run's, once begun; none in a Kitokey with no address.
static SENDER: OnceLock<Sender> = OnceLock::new();

/// Begins to send this run's reports: those that wait, then those that come.
pub fn begin() {
    if let (Some(address), Some(reports)) = (Address::built(), reports::this_run()) {
        SENDER.get_or_init(|| Sender::begin(address, reports, Limits::WRITTEN));
    }
}

/// An error of this run was reported.
pub(super) fn seen() {
    if let Some(sender) = SENDER.get() {
        sender.seen();
    }
}

/// The person asked for a sending of this run's.
pub fn pressed() -> Option<mpsc::Receiver<()>> {
    SENDER.get().map(Sender::pressed)
}

/// Sends each report that may leave, or those `asked` for alone, the oldest first, up to the first that has to be tried
/// again: whether none is left.
fn round(address: &Address, reports: &Reports, limits: Limits, asked: bool) -> bool {
    while let Some(report) = reports.leaving(asked) {
        // Counted before it leaves: a stop in the middle is never a try too many.
        if !reports.a_try_begins(limits.a_day) {
            return false;
        }
        let tried = post(address, &report, limits);
        let settled = match tried {
            Tried::Taken => reports.sent(&report).is_ok(),
            Tried::Never => reports.refused(&report).is_ok(),
            Tried::Refused => false,
            Tried::Unreached => {
                reports.a_try_reached_nobody();
                false
            }
        };
        if settled && tried == Tried::Taken {
            tracing::info!(code = report.code, "shell.report_sent");
        } else {
            tracing::info!(code = report.code, ?tried, "shell.report_not_sent");
        }
        if !settled {
            return false;
        }
    }
    true
}
