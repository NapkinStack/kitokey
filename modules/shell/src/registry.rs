//! The models Settings offer (D40, ADR-0010): one list, `registry/models.json`, built in as the
//! list shipped. A list that does not read as one is refused whole: in a pull request by the
//! shell's tests, and in Kitokey by the same reading. Read again, it is taken only signed by
//! the decider's key (D56): the signature is minisign's, its private key outside any repository.

use std::{collections::HashSet, io::Read, time::Duration};

use crate::model::{self, Published};

/// The list in the repository, as this build was made with it.
pub const SHIPPED: &str = include_str!("../registry/models.json");

/// Where the list is read again from, on the user's gesture: the file on `main`.
pub const ADDRESS: &str = "https://raw.githubusercontent.com/NapkinStack/wholeheard/main/modules/shell/registry/models.json";

/// The decider's public key, as `minisign -G` writes it on the second line of its `.pub` file:
/// `minisign public key 28AD0E835D7AF31E`, made in their own terminal (D56). Its private key is in
/// no repository and no session: a list is signed by the decider alone (`AGENTS.md`).
pub const PUBLIC_KEY: Option<&str> = Some("RWQe83pdgw6tKGbfv/lHOXQkpVU+KJcfXp3KiOmb2JIVn9Lz0ojPkotS");

/// What no list is read again without, said to the logs and to whoever reads the check.
const WAITS: &str = "the list is not read again: it waits on the decider's key";

/// The hosts a model of the list may be fetched from.
pub const HOSTS: [&str; 1] = ["huggingface.co"];

/// The most a list may weigh, read: a few models take a few hundred bytes each.
pub const LIMIT: usize = 64 * 1024;

/// The most a signature may weigh, read: minisign's four lines.
const SIGNATURE_LIMIT: usize = 4 * 1024;

/// What a model is good for, said by a sentence of `src/words/`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Good {
    Recommended,
    Faster,
}

/// A model of the list: as its publisher gives it, and what it is good for — none when the list
/// names a use this build has no sentence for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Listed {
    pub published: Published,
    pub good: Option<Good>,
}

/// The list shipped. Its tests read the same file: a build cannot ship one that does not read.
pub fn shipped() -> Vec<Listed> {
    read(SHIPPED).expect("the list shipped reads: the shell's tests read it")
}

/// The host an address names, as the user is shown it.
pub fn host(address: &str) -> &str {
    address.split('/').nth(2).unwrap_or(address)
}

/// Reads the list again from `address` — `ADDRESS`, or a test's — and takes it only signed by
/// `key`, and as a list this build would ship: one that reads, its first model this build's
/// default (ADR-0003), the model a transcript waits for and the tray fetches. With no key, nothing
/// is asked of anyone.
pub fn fetch(address: &str, key: Option<&str>, held: u64) -> Result<Fetched, Why> {
    let key = key.ok_or(WAITS)?;
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(10)))
        .timeout_recv_response(Some(Duration::from_secs(20)))
        .timeout_recv_body(Some(Duration::from_secs(20)))
        .http_status_as_error(false)
        // The host the button names is the one read: a redirect elsewhere is refused.
        .max_redirects(0)
        .tls_config(crate::tls::config())
        .build()
        .into();
    let text = answered(&agent, address, LIMIT, false).map_err(|why| why.of("the list"))?;
    // Asked on the connection the list came by, which a network or a proxy may have cut (#869).
    let signature = answered(&agent, &format!("{address}.minisig"), SIGNATURE_LIMIT, true).map_err(|why| why.of("the list's signature"))?;
    // Nothing of the list is read before it is known to be the decider's.
    verify(&text, &signature, key)?;
    // Signed before the one held, it would bring an older list back with no gesture (#826).
    let signed_at = signed_at(&signature)?;
    if signed_at < held {
        return Err(format!("the list was signed at {signed_at}, older than the one held ({held})").into());
    }
    let listed = read(&text)?;
    if listed[0].published != model::DEFAULT {
        return Err("the list's first model is not this build's default".into());
    }
    Ok(Fetched { listed, signed_at })
}

/// Why a list was not taken: what came is refused, or nothing to judge came — no network, a server that fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Why {
    said: String,
    pub unread: bool,
}

impl Why {
    fn of(self, what: &str) -> Why {
        Why {
            said: format!("{what} {}", self.said),
            ..self
        }
    }
}

impl<T: Into<String>> From<T> for Why {
    fn from(said: T) -> Why {
        Why {
            said: said.into(),
            unread: false,
        }
    }
}

impl std::ops::Deref for Why {
    type Target = str;
    fn deref(&self) -> &str {
        &self.said
    }
}

impl std::fmt::Display for Why {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.said)
    }
}

/// A list read again and taken, with the time its signature says it was signed at.
#[derive(Debug)]
pub struct Fetched {
    pub listed: Vec<Listed>,
    pub signed_at: u64,
}

/// The list Settings offer, and the time its signature says: the one shipped at start, then the
/// newest read again and taken, until Kitokey quits. A refusal is said once (D221, #826).
pub struct Held {
    held: std::sync::RwLock<(Vec<Listed>, u64)>,
    said: std::sync::atomic::AtomicBool,
}

/// What reading the list again did to the list held.
#[derive(Debug, PartialEq, Eq)]
pub enum ReadAgain {
    /// A newer list taken: the page is drawn again with it.
    Taken,
    /// The list held stays, nothing to say: the same one read again.
    Kept,
    /// Nothing came to judge, the person offline for one: why, for the logs alone, and a refusal still to say.
    Unread(String),
    /// Refused, said for the first time: why, for the logs.
    Refused(String),
    /// Refused again, already said: why, for the logs alone.
    Again(String),
}

impl Held {
    pub fn new(listed: Vec<Listed>, signed_at: u64) -> Self {
        Self {
            held: std::sync::RwLock::new((listed, signed_at)),
            said: std::sync::atomic::AtomicBool::new(false),
        }
    }

    /// The list shipped, at the time its signature says.
    pub fn shipped() -> Self {
        Self::new(shipped(), shipped_signed_at())
    }

    /// The list held, as Settings offer it.
    pub fn listed(&self) -> Vec<Listed> {
        self.held.read().unwrap().0.clone()
    }

    /// Reads the list again from `address` under `key`, against the time of the one held.
    pub fn read_again(&self, address: &str, key: Option<&str>) -> ReadAgain {
        let at = self.held.read().unwrap().1;
        match fetch(address, key, at) {
            Ok(fetched) => {
                // Against the one held now: another reading may have taken a newer one meanwhile.
                let mut held = self.held.write().unwrap();
                if fetched.signed_at <= held.1 {
                    return ReadAgain::Kept;
                }
                *held = (fetched.listed, fetched.signed_at);
                ReadAgain::Taken
            }
            Err(why) if why.unread => ReadAgain::Unread(why.said),
            Err(why) if self.said.swap(true, std::sync::atomic::Ordering::Relaxed) => ReadAgain::Again(why.said),
            Err(why) => ReadAgain::Refused(why.said),
        }
    }
}

/// The time the shipped list's signature says it was signed at: the list held when Kitokey starts.
pub fn shipped_signed_at() -> u64 {
    signed_at(include_str!("../registry/models.json.minisig")).expect("the shipped signature says its time: the shell's tests read it")
}

/// The time a signature's trusted comment says, `timestamp:<seconds>` as `minisign -S` writes it:
/// covered by the signature, so read only once it verifies.
fn signed_at(signature: &str) -> Result<u64, String> {
    let signature =
        minisign_verify::Signature::decode(signature).map_err(|error| format!("the list's signature does not read ({error})"))?;
    signature
        .trusted_comment()
        .split('\t')
        .find_map(|field| field.strip_prefix("timestamp:"))
        .and_then(|at| at.parse().ok())
        .ok_or_else(|| "the list's signature says no time it was signed at".to_string())
}

/// The text `address` answers, read up to one byte over `limit`. With `again`, asked once more when
/// the connection was cut before any answer came: a GET, nothing done twice. Nothing else is asked
/// again — an HTTP error, a body cut while read, a timeout (#869). All of these are nothing to judge, but a
/// signature the server says is not there: that list is unsigned.
fn answered(agent: &ureq::Agent, address: &str, limit: usize, again: bool) -> Result<String, Why> {
    let unread = |said: String| Why { said, unread: true };
    let mut answer = match agent.get(address).call() {
        Err(ureq::Error::Io(error)) if again => {
            // Said, so that a retry that works never hides a network that cuts (operations, OPS1).
            tracing::info!(detail = %error, "shell.registry_asked_again");
            agent.get(address).call()
        }
        first => first,
    }
    .map_err(|error| unread(format!("could not be read ({error})")))?;
    let status = answer.status().as_u16();
    if status != 200 {
        return Err(Why {
            said: format!("could not be read (HTTP {status})"),
            unread: !again || status >= 500,
        });
    }
    let mut text = String::new();
    answer
        .body_mut()
        .as_reader()
        .take(limit as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|error| unread(format!("could not be read ({error})")))?;
    Ok(text)
}

/// minisign's legacy form — the list signed whole, not its hash — is refused: `minisign -S` writes
/// the pre-hashed form, and `minisign-verify` takes the other only when it is asked to (D56).
const LEGACY_ALLOWED: bool = false;

/// Whether `signature` is `key`'s over the bytes of `list`. minisign's pre-hashed signature only,
/// what `minisign -S` writes: the legacy form is refused.
pub fn verify(list: &str, signature: &str, key: &str) -> Result<(), String> {
    let key = minisign_verify::PublicKey::from_base64(key).map_err(|error| format!("the key built in does not read ({error})"))?;
    let signature =
        minisign_verify::Signature::decode(signature).map_err(|error| format!("the list's signature does not read ({error})"))?;
    key.verify(list.as_bytes(), &signature, LEGACY_ALLOWED)
        .map_err(|error| format!("the list's signature does not verify ({error})"))
}

/// The check of the list in the repository, in every pull request: what it can say of `list`,
/// or why it is refused. With no key built in, nothing can be verified, and it says that.
pub fn in_the_repository(list: &str, signature: Option<&str>, key: Option<&str>) -> Result<String, String> {
    let Some(key) = key else {
        return Ok(format!("signature not verified, {WAITS} (D56)"));
    };
    verify(list, signature.ok_or("the list has no signature")?, key)?;
    Ok("its signature verifies against the key built in".into())
}

/// Reads a list of models — version 1 — or says why it is not one. Fields it does not know are
/// read past; a model from a host not allowed, of no size, or without a SHA-256 refuses it whole.
pub fn read(text: &str) -> Result<Vec<Listed>, String> {
    if text.len() > LIMIT {
        return Err(format!("the list is larger than {} KB", LIMIT / 1024));
    }
    let list: serde_json::Value = serde_json::from_str(text).map_err(|error| format!("the list does not read ({error})"))?;
    match list.get("version").and_then(serde_json::Value::as_u64) {
        Some(1) => {}
        Some(other) => return Err(format!("the list is of version {other}, unknown to this build")),
        None => return Err("the list says no version this build reads".into()),
    }
    let models = list
        .get("whisper")
        .and_then(serde_json::Value::as_array)
        .filter(|models| !models.is_empty())
        .ok_or("the list holds no model")?;
    let mut files = HashSet::new();
    models
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let listed = listed(entry).map_err(|why| format!("model {}: {why}", index + 1))?;
            if !files.insert(model::file(&listed.published)) {
                return Err(format!("model {}: its file is another model's", index + 1));
            }
            Ok(listed)
        })
        .collect()
}

/// The model the local engine writes the minutes with (ADR-0020): the list's `llm`, its first
/// model, read as a Whisper model is. A list without it still reads for Whisper (`read`): a build
/// before this one reads past the field.
pub fn engine(text: &str) -> Result<Published, String> {
    let list: serde_json::Value = serde_json::from_str(text).map_err(|error| format!("the list does not read ({error})"))?;
    let first = list
        .get("llm")
        .and_then(serde_json::Value::as_array)
        .and_then(|models| models.first());
    let first = first.ok_or("the list names no model for the engine")?;
    listed(first)
        .map(|listed| listed.published)
        .map_err(|why| format!("the engine's model: {why}"))
}

/// « Recommended » on this computer (D226, ADR-0025 decision 3): of the models the list recommends, the largest
/// the memory a computer reports holds; below them all, the smallest. A service's place has one.
pub fn recommended(place: &Place, memory: u64) -> &Curated {
    let mut candidates: Vec<&Curated> = place.models.iter().filter(|model| model.recommended).collect();
    candidates.sort_by_key(|model| model.memory.unwrap_or(0));
    let held = candidates.iter().rev().find(|model| model.memory.unwrap_or(0) <= memory);
    held.or(candidates.first()).copied().unwrap_or(&place.models[0])
}

/// The engine's model a computer reporting `memory` fetches and writes with (D226, D221): its « Recommended ». A list
/// that does not curate the minutes reads as its first model, as `engine`.
pub fn engine_for(text: &str, memory: u64) -> Result<Published, String> {
    let Ok(places) = minutes(text) else {
        return engine(text);
    };
    let Some(here) = places.iter().find(|place| place.place == "here") else {
        return engine(text);
    };
    engine_named(text, &recommended(here, memory).id)
}

/// The engine's model whose file is `wanted`, as the list publishes it: the one chosen on this computer (D224).
pub fn engine_named(text: &str, wanted: &str) -> Result<Published, String> {
    let list: serde_json::Value = serde_json::from_str(text).map_err(|error| format!("the list does not read ({error})"))?;
    list["llm"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|entry| listed(entry).ok())
        .map(|listed| listed.published)
        .find(|published| model::file(published) == wanted)
        .ok_or_else(|| format!("the engine's model: {wanted} is not listed"))
}

/// The memory this computer reports, in bytes: what « Recommended » is chosen for (D226) — or, for whoever tries
/// Kitokey as on another computer, what `KITOKEY_MEMORY` says.
pub fn this_computer_memory() -> Option<u64> {
    let named = std::env::var("KITOKEY_MEMORY").ok().and_then(|bytes| bytes.parse().ok());
    named.or_else(memory_reported)
}

#[cfg(unix)]
fn memory_reported() -> Option<u64> {
    // SAFETY: sysconf reads a value and touches no memory of ours.
    let (pages, size) = unsafe { (libc::sysconf(libc::_SC_PHYS_PAGES), libc::sysconf(libc::_SC_PAGESIZE)) };
    let memory = u64::try_from(pages).ok()?.checked_mul(u64::try_from(size).ok()?)?;
    (memory > 0).then_some(memory)
}

#[cfg(windows)]
fn memory_reported() -> Option<u64> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    // SAFETY: `status` is ours, its length set as the call asks.
    unsafe { GlobalMemoryStatusEx(&mut status) }.ok()?;
    (status.ullTotalPhys > 0).then_some(status.ullTotalPhys)
}

/// The size a minutes model's card says: a local model's file, a service's model in a word.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    Bytes(u64),
    Small,
    Medium,
    Large,
}

/// How fast a minutes model writes, said by a sentence of `words.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speed {
    Fast,
    Medium,
    Slow,
}

/// How good a minutes model's minutes are, said by a sentence of `words.rs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Quality {
    Good,
    VeryGood,
    Best,
}

/// A curated minutes model (D224): its id — a local model's file, a service's model id — and what
/// its card says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Curated {
    pub id: String,
    pub size: Size,
    pub speed: Speed,
    pub quality: Quality,
    pub recommended: bool,
    /// The memory a computer reports that the model needs, on this computer alone (D226).
    pub memory: Option<u64>,
    /// The graphics card's memory the model is made for, in GB, where its card says it (D226).
    pub graphics: Option<u64>,
}

/// The curated minutes models of a place: `here`, or a service Settings offer, by its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub place: String,
    pub models: Vec<Curated>,
}

/// The minutes' curated models (D224): on this computer, the list's `llm`, each with its speed and
/// its quality, its size its file's; for each service Settings offer, `services.<name>`, each with
/// its size too. A place holds 3 to 5, one « Recommended » (`"good": "recommended"`), no id twice,
/// none made for code. A model without a key is refused, the list whole; a speed or a quality this
/// build has no sentence for leaves that model out, and a service not offered is read past.
pub fn minutes(text: &str) -> Result<Vec<Place>, String> {
    let list: serde_json::Value = serde_json::from_str(text).map_err(|error| format!("the list does not read ({error})"))?;
    let llm = list
        .get("llm")
        .and_then(serde_json::Value::as_array)
        .ok_or("the list curates no model on this computer")?;
    let here = llm
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let published = listed(entry).map_err(|why| format!("here, model {}: {why}", index + 1))?.published;
            let memory = entry["memory"].as_u64().filter(|memory| *memory > 0);
            let memory = memory.ok_or_else(|| format!("here, model {}: no memory it needs", index + 1))?;
            let model = curated(entry, model::file(&published).to_string(), Some(Size::Bytes(published.bytes)));
            let model = model.map_err(|why| format!("here, model {}: {why}", index + 1))?;
            Ok(model.map(|model| Curated {
                memory: Some(memory),
                ..model
            }))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let mut places = vec![place("here", here)?];
    for service in crate::providers::ONLINE {
        let entries = list["services"][service.name]
            .as_array()
            .ok_or_else(|| format!("the list curates no model for {}", service.name))?;
        let models = entries
            .iter()
            .enumerate()
            .map(|(index, entry)| {
                let said = |why: String| format!("{}, model {}: {why}", service.name, index + 1);
                let id = entry["id"].as_str().filter(|id| !id.trim().is_empty());
                let id = id.ok_or_else(|| said("no id".into()))?;
                curated(entry, id.to_string(), None).map_err(said)
            })
            .collect::<Result<Vec<_>, String>>()?;
        places.push(place(service.name, models)?);
    }
    Ok(places)
}

/// A curated model's keys: `None` when one names a word of a later build.
fn curated(entry: &serde_json::Value, id: String, size: Option<Size>) -> Result<Option<Curated>, String> {
    let key = |name: &str| entry[name].as_str().ok_or(format!("no {name}"));
    let size = match size {
        Some(bytes) => Some(bytes),
        None => match key("size")? {
            "small" => Some(Size::Small),
            "medium" => Some(Size::Medium),
            "large" => Some(Size::Large),
            _ => None,
        },
    };
    let speed = match key("speed")? {
        "fast" => Some(Speed::Fast),
        "medium" => Some(Speed::Medium),
        "slow" => Some(Speed::Slow),
        _ => None,
    };
    let quality = match key("quality")? {
        "good" => Some(Quality::Good),
        "very_good" => Some(Quality::VeryGood),
        "best" => Some(Quality::Best),
        _ => None,
    };
    let recommended = entry["good"].as_str() == Some("recommended");
    Ok(size.zip(speed).zip(quality).map(|((size, speed), quality)| Curated {
        id,
        size,
        speed,
        quality,
        recommended,
        memory: None,
        graphics: entry["graphics"].as_u64(),
    }))
}

fn place(name: &str, models: Vec<Option<Curated>>) -> Result<Place, String> {
    let models: Vec<Curated> = models.into_iter().flatten().collect();
    if !(3..=5).contains(&models.len()) {
        return Err(format!("{name}: {} models, not 3 to 5", models.len()));
    }
    // On this computer, one recommended for each memory a model needs (D226); a service, one.
    let recommended: Vec<Option<u64>> = models.iter().filter(|model| model.recommended).map(|model| model.memory).collect();
    let mut memories = recommended.clone();
    memories.sort_unstable();
    memories.dedup();
    if recommended.is_empty() || memories.len() != recommended.len() {
        return Err(format!("{name}: not one model recommended for each memory"));
    }
    let mut ids = HashSet::new();
    for model in &models {
        if crate::providers::for_code(&model.id) {
            return Err(format!("{name}: {} is made for code", model.id));
        }
        if !ids.insert(model.id.as_str()) {
            return Err(format!("{name}: {} twice", model.id));
        }
    }
    Ok(Place {
        place: name.to_string(),
        models,
    })
}

/// How a voices model was found to meet a spike's threshold (ADR-0023): with the exact number of
/// voices the person gave, or with none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hint {
    Exact,
    None,
}

/// A model of the voices step (ADR-0023, D200): its two files, named as a Whisper model is, the
/// clustering threshold it was measured at, and the hint it met the threshold under.
#[derive(Debug, Clone, PartialEq)]
pub struct Voices {
    pub segmentation: Published,
    pub embedding: Published,
    pub threshold: f64,
    pub hint: Hint,
}

/// The voices step's models, the list's `voices`, the first the one the step runs with. A list
/// without it still reads for Whisper (`read`); an entry without its files' SHA-256, its threshold
/// or its hint refuses it.
pub fn voices(text: &str) -> Result<Vec<Voices>, String> {
    let list: serde_json::Value = serde_json::from_str(text).map_err(|error| format!("the list does not read ({error})"))?;
    let entries = list
        .get("voices")
        .and_then(serde_json::Value::as_array)
        .filter(|entries| !entries.is_empty())
        .ok_or("the list names no model for the voices")?;
    let mut files = HashSet::new();
    entries
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            let said = |why: String| format!("voices {}: {why}", index + 1);
            let file = |name: &str| {
                listed(&entry[name])
                    .map(|listed| listed.published)
                    .map_err(|why| said(format!("its {name}: {why}")))
            };
            let (segmentation, embedding) = (file("segmentation")?, file("embedding")?);
            for published in [&segmentation, &embedding] {
                if !files.insert(model::file(published)) {
                    return Err(said("a file is another's".into()));
                }
            }
            let threshold = entry["threshold"].as_f64().filter(|threshold| (0.0..=1.0).contains(threshold));
            let threshold = threshold.ok_or_else(|| said("no threshold between 0 and 1".into()))?;
            let hint = match entry["hint"].as_str() {
                Some("exact") => Hint::Exact,
                Some("none") => Hint::None,
                _ => return Err(said("no hint this build knows".into())),
            };
            Ok(Voices {
                segmentation,
                embedding,
                threshold,
                hint,
            })
        })
        .collect()
}

fn listed(entry: &serde_json::Value) -> Result<Listed, String> {
    let text = |name: &str| entry.get(name).and_then(serde_json::Value::as_str);
    let address = text("address").ok_or("no address")?;
    let rest = address.strip_prefix("https://").ok_or("its address is not HTTPS")?;
    let (host, path) = rest.split_once('/').ok_or("its address names no file")?;
    if !HOSTS.contains(&host) {
        return Err(format!("{host} is not a host models are fetched from"));
    }
    // The address's last part is the file it is kept as, in the models' folder: a name, never
    // a folder, a query or a fragment.
    let file = path.rsplit('/').next().unwrap_or_default();
    let named = file
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'));
    if !named || file.is_empty() || file.starts_with('.') || path.contains(['?', '#']) {
        return Err("its address names no file".into());
    }
    let bytes = entry.get("bytes").and_then(serde_json::Value::as_u64).filter(|bytes| *bytes > 0);
    let bytes = bytes.ok_or("no size")?;
    let sha256 = text("sha256").filter(|sha256| sha256.len() == 64 && sha256.bytes().all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f')));
    let sha256 = sha256.ok_or("no SHA-256 of 64 lower-case hexadecimal characters")?;
    let good = match text("good") {
        Some("recommended") => Some(Good::Recommended),
        Some("faster") => Some(Good::Faster),
        _ => None,
    };
    // Read once at the start, and again on the user's gesture: a few strings kept for the run.
    let kept = |text: &str| -> &'static str { Box::leak(text.to_owned().into_boxed_str()) };
    let host = HOSTS.iter().find(|allowed| **allowed == host).copied().unwrap_or_default();
    Ok(Listed {
        published: Published {
            address: kept(address),
            host,
            bytes,
            sha256: kept(sha256),
        },
        good,
    })
}
