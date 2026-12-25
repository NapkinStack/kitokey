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

use super::reports::{self, Report, Reports};

/// Where reports go: a relay of ours, over TLS, or a server on this computer, to try it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Address(String);

impl Address {
    pub fn of(url: &str) -> Option<Self> {
        let host = url.split('/').nth(2).filter(|host| !host.is_empty() && !host.contains('@'))?;
        let here = url.starts_with("http://") && host.rsplit_once(':').map_or(host, |(name, _)| name) == "127.0.0.1";
        (url.starts_with("https://") || here).then(|| Self(url.into()))
    }

    /// This Kitokey's: given as it was built (`KITOKEY_REPORTS_URL`) — or, for whoever tries it, `KITOKEY_REPORTS`.
    /// None, and nothing is ever sent nor offered.
    pub fn built() -> Option<Self> {
        let tried = std::env::var("KITOKEY_REPORTS").ok();
        Self::of(tried.as_deref().or(option_env!("KITOKEY_REPORTS_URL"))?)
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
        ended,
        place,
        model,
        graphics,
        count,
    } = report;
    let mut os = Map::from_iter([("name".to_string(), json!(system))]);
    os.extend(system_version.as_ref().map(|version| ("version".to_string(), json!(version))));
    let mut error = json!({ "type": code, "value": ended });
    if let Some(place) = place {
        error["stacktrace"] = json!({ "frames": [{ "filename": place }] });
    }
    let tags = [
        ("program", Some(program.clone())),
        ("count", Some(count.to_string())),
        ("memory_gb", memory_gb.map(|memory| memory.to_string())),
        ("model", model.clone()),
        ("card", graphics.as_ref().map(|graphics| graphics.card.clone())),
        ("driver", graphics.as_ref().map(|graphics| graphics.driver.clone())),
        ("driver_version", graphics.as_ref().map(|graphics| graphics.version.clone())),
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
    /// The server was reached: some of the report may have left.
    Refused,
    Unreached,
}

fn post(address: &Address, report: &Report, limits: Limits) -> Tried {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(limits.a_try))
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
        Err(ureq::Error::HostNotFound | ureq::Error::ConnectionFailed) => Tried::Unreached,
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
            let mut pressed = Vec::new();
            loop {
                let all_left = round(&address, &reports, limits);
                pressed.clear();
                let wait = match all_left {
                    true => None,
                    false => {
                        failed += 1;
                        limits.again.get(failed - 1).or(limits.again.last()).copied()
                    }
                };
                match wait {
                    None => {
                        failed = 0;
                        match woken.recv() {
                            Ok(Woken::Pressed(until)) => pressed.push(until),
                            Ok(Woken::Seen) => {}
                            Err(_) => return,
                        }
                    }
                    Some(wait) => {
                        // An error seen meanwhile waits its turn too; a press does not.
                        let next = Instant::now() + wait;
                        loop {
                            match woken.recv_timeout(next.saturating_duration_since(Instant::now())) {
                                Ok(Woken::Seen) => {}
                                Ok(Woken::Pressed(until)) => {
                                    pressed.push(until);
                                    break;
                                }
                                Err(RecvTimeoutError::Timeout) => break,
                                Err(RecvTimeoutError::Disconnected) => return,
                            }
                        }
                    }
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

/// Sends each report that may leave, the oldest first, up to the first that does not: whether none is left.
fn round(address: &Address, reports: &Reports, limits: Limits) -> bool {
    while let Some(report) = reports.leaving() {
        // Counted before it leaves: a stop in the middle is never a try too many.
        if !reports.a_try_begins(limits.a_day) {
            return false;
        }
        let tried = post(address, &report, limits);
        if tried == Tried::Unreached {
            reports.a_try_reached_nobody();
        }
        if tried != Tried::Taken || reports.sent(&report).is_err() {
            tracing::info!(code = report.code, ?tried, "shell.report_not_sent");
            return false;
        }
        tracing::info!(code = report.code, "shell.report_sent");
    }
    true
}
