//! The models Settings offer (D40, ADR-0010): one list, `registry/models.json`, built in as the
//! list shipped. A list that does not read as one is refused whole: in a pull request by the
//! shell's tests, and in Kitokey by the same reading. Read again, it is taken only signed by
//! the decider's key (D56): the signature is minisign's, its private key outside any repository.
//! Taken, it is kept on disk with its signature and rules every step, this run and the next ones,
//! until a list signed later comes, by this way or with an update (D241). What the lists before it said of their
//! models is kept beside it, so that one still on disk serves until its replacement is here.

use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    sync::{
        Arc, OnceLock, RwLock,
        atomic::{AtomicBool, Ordering},
    },
    time::Duration,
};

use crate::{
    llm,
    model::{self, Published},
};

/// The list in the repository, as this build was made with it.
pub const SHIPPED: &str = include_str!("../registry/models.json");

/// Its signature: the time it was signed at is the one a kept list is compared with.
const SHIPPED_SIGNATURE: &str = include_str!("../registry/models.json.minisig");

/// Where the list is read again from, on the user's gesture: the file on `main`.
pub const ADDRESS: &str = "https://raw.githubusercontent.com/NapkinStack/kitokey/main/modules/shell/registry/models.json";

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

/// The most a signature may weigh, read.
const SIGNATURE_LIMIT: usize = 4 * 1024;

/// minisign's signature file: a comment, the signature, the comment it covers, that one's signature.
const SIGNATURE_LINES: usize = 4;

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

/// A list this build takes: what it rules at each step, every part of it read (D241).
#[derive(Debug, Clone, PartialEq)]
pub struct List {
    /// Whisper's models, the first this build's default.
    pub listed: Vec<Listed>,
    /// The minutes' models of each place, `here` the first.
    pub places: Vec<Place>,
    /// What the voices step runs with.
    pub voices: Voices,
    /// The time its signature says it was signed at.
    pub signed_at: u64,
    /// Its signature's four lines, then the list as it was signed: what is kept on disk.
    signed: String,
    /// What the lists before this one named or recommended, and it does not (D241).
    pub left: Left,
    /// The entries of this list and of those before it, as they were written: what the next one's `left` is read from.
    entries: serde_json::Value,
}

/// The models that left the list: one still on disk serves until what the list recommends is here (D241). Known from a
/// file no key signs: how a model is run is read from it, never where one is fetched.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Left {
    /// This computer's minutes models, the latest list's first: those the list names no more, or recommends no more.
    pub minutes: Vec<Curated>,
    /// The voices' entries of other files than the list's, the latest first.
    pub voices: Vec<Voices>,
}

/// The parts of a list whose models are files that may stay on disk, Whisper's apart: its default is this build's.
const KEPT_PARTS: [&str; 2] = ["llm", "voices"];

/// The most entries kept of each: ten lists of three.
const MOST_ENTRIES: usize = 32;

/// The entries of `list`, then those of `before` that differ, the latest first.
fn entries(list: &str, before: &serde_json::Value) -> serde_json::Value {
    let list: serde_json::Value = serde_json::from_str(list).unwrap_or_default();
    let parts = KEPT_PARTS.map(|part| {
        let mut kept: Vec<serde_json::Value> = Vec::new();
        for entry in [&list, before].into_iter().filter_map(|from| from[part].as_array()).flatten() {
            if kept.len() < MOST_ENTRIES && !kept.contains(entry) {
                kept.push(entry.clone());
            }
        }
        (part.to_string(), kept.into())
    });
    serde_json::Value::Object(parts.into_iter().collect())
}

impl List {
    /// Reads `text`, whose `signature` is known to be good: refused when a step it rules could not read its part.
    fn read(text: &str, signature: &str) -> Result<Self, String> {
        let listed = read(text)?;
        if listed[0].published != model::DEFAULT {
            return Err("the list's first model is not this build's default".into());
        }
        let signature: Vec<&str> = signature.lines().take(SIGNATURE_LINES).collect();
        let signature = signature.join("\n");
        Ok(Self {
            listed,
            places: minutes(text)?,
            voices: voices(text)?.swap_remove(0),
            signed_at: signed_at(&signature)?,
            signed: format!("{signature}\n{text}"),
            left: Left::default(),
            entries: entries(text, &serde_json::Value::Null),
        })
    }

    /// This list, ruling after those whose entries are `before`. An entry this build does not read is left aside.
    fn after(mut self, before: &serde_json::Value) -> Self {
        let (_, text) = parted(&self.signed).unwrap_or_default();
        self.entries = entries(text, before);
        let of = |part: &str| before[part].as_array().cloned().unwrap_or_default();
        let mut left = Left::default();
        for model in of("llm").iter().filter_map(|entry| here(entry).ok().flatten()) {
            let listed = self.places[0].models.iter().find(|listed| listed.id == model.id);
            let gone = listed.is_none_or(|listed| model.recommended && !listed.recommended);
            if gone && model.local.is_some() && !left.minutes.iter().any(|known| known.id == model.id) {
                left.minutes.push(model);
            }
        }
        let files = |voices: &Voices| [voices.segmentation, voices.embedding].map(|published| model::file(&published));
        for voices in of("voices").iter().filter_map(|entry| voice(entry).ok()) {
            if !left.voices.iter().chain([&self.voices]).any(|known| files(known) == files(&voices)) {
                left.voices.push(voices);
            }
        }
        self.left = left;
        self
    }

    /// This computer's minutes model whose file is `wanted`: the one chosen by the person, say (D224).
    pub fn named(&self, wanted: &str) -> Option<&Local> {
        let model = self.places[0].models.iter().find(|model| model.id == wanted)?;
        model.local.as_ref()
    }

    /// The same, or one that left the list: how a model on disk is run (D241).
    pub fn known(&self, file: &str) -> Option<&Local> {
        self.run(file)?.local.as_ref()
    }

    /// That model with all its list says of it: the memory it needs, say (D279).
    pub fn run(&self, file: &str) -> Option<&Curated> {
        let mut models = self.places[0].models.iter().chain(&self.left.minutes);
        models.find(|model| model.id == file && model.local.is_some())
    }

    /// Whether `model`, a file's name or a service's id, is named by this list or left one (D261, PDR-0014).
    pub fn lists(&self, model: &str) -> bool {
        let mut minutes = self.places.iter().flat_map(|place| &place.models).chain(&self.left.minutes);
        self.files().any(|file| file == model) || minutes.any(|listed| listed.id == model)
    }

    /// The model a step's result says made it, as this list names it: a file is said there without its ending, and the
    /// voices' two together, the one that tells them apart last. None for one of no list.
    pub fn name_of(&self, said: &str) -> Option<String> {
        let last = said.rsplit(" + ").next()?;
        let file = || {
            self.files()
                .find(|file| file.rsplit_once('.').is_some_and(|(stem, _)| stem == last))
        };
        if self.lists(said) {
            Some(said.into())
        } else {
            file().map(str::to_string)
        }
    }

    /// The files of Whisper's models and of the voices', those that left the list among them.
    fn files(&self) -> impl Iterator<Item = &'static str> {
        let voices = [&self.voices].into_iter().chain(&self.left.voices);
        let files = self.listed.iter().map(|listed| listed.published);
        let files = files.chain(voices.flat_map(|voices| [voices.segmentation, voices.embedding]));
        files.map(|published| model::file(&published))
    }

    /// Whether the minutes model `file` needs a later engine than this build's, as the latest entry that names it says
    /// (D246): it is never written with, on disk or not. One of no list is not known to.
    pub fn needs_later_engine(&self, file: &str) -> bool {
        let named = |entry: &&serde_json::Value| {
            entry["address"]
                .as_str()
                .is_some_and(|address| address.rsplit('/').next() == Some(file))
        };
        let entry = self.entries["llm"].as_array().and_then(|entries| entries.iter().find(named));
        entry.is_some_and(|entry| needs_later_engine(entry) != Ok(false))
    }

    /// The names this list gives its minutes models, by their ids, and those kept of the ones that left it (D241): what
    /// `words::model_said` and the page's `modelSaid` both read.
    pub fn names(&self) -> BTreeMap<String, String> {
        let mut names = BTreeMap::new();
        for model in self.places.iter().flat_map(|place| &place.models).chain(&self.left.minutes) {
            // The list that rules goes first, its silence too.
            names.entry(&model.id).or_insert(&model.name);
        }
        let named = names.into_iter().filter_map(|(id, name)| Some((id.clone(), name.clone()?)));
        named.collect()
    }

    /// « Recommended » for a computer reporting `memory`: what it fetches and writes the minutes with (D226, D221).
    pub fn recommended(&self, memory: u64) -> &Curated {
        recommended(&self.places[0], memory)
    }
}

/// The list shipped. Its tests read the same file: a build cannot ship one that does not read.
pub fn shipped() -> List {
    List::read(SHIPPED, SHIPPED_SIGNATURE).expect("the list shipped reads: the shell's tests read it")
}

/// The host an address names, as the user is shown it.
pub fn host(address: &str) -> &str {
    address.split('/').nth(2).unwrap_or(address)
}

/// Reads the list again from `address` — `ADDRESS`, or a test's — and takes it only signed by
/// `key`, and as a list this build would ship: one that reads, its first model this build's
/// default (ADR-0003), the model a transcript waits for and the tray fetches. With no key, nothing
/// is asked of anyone.
pub fn fetch(address: &str, key: Option<&str>, held: u64) -> Result<List, Why> {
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
    Ok(List::read(&text, &signature)?)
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

/// The list that rules every step, and where it is kept: the one shipped or, signed later, the one kept on disk;
/// then the newest read again and taken. A refusal is said once (D221, #826).
pub struct Held {
    list: RwLock<Arc<List>>,
    kept: Option<PathBuf>,
    said: AtomicBool,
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

/// The one list of this run, as `begin` found it; the one shipped where nothing began, as in a test.
static HELD: OnceLock<Held> = OnceLock::new();

/// Begins with the list kept in `file`, under `key`: called once, before anything asks which model.
pub fn begin(file: &Path, key: Option<&str>) {
    if HELD.set(Held::kept(file, key)).is_err() {
        tracing::error!("shell.registry_begun_late");
    }
}

/// What holds the list that rules now.
pub fn held() -> &'static Held {
    HELD.get_or_init(|| Held::new(shipped()))
}

/// The list that rules now.
pub fn list() -> Arc<List> {
    held().list()
}

/// The list kept in `file`, verified before it is read; none when no file is there, or when `shipped` was signed later.
fn kept(file: &Path, key: Option<&str>, shipped: &List) -> Result<Option<List>, String> {
    let opened = match fs::File::open(file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        opened => opened.map_err(|error| format!("the list kept could not be opened ({error})"))?,
    };
    let mut signed = String::new();
    let most = SIGNATURE_LIMIT + "\n".len() + LIMIT;
    let read = opened.take(most as u64 + 1).read_to_string(&mut signed);
    if read.map_err(|error| format!("the list kept could not be read ({error})"))? > most {
        return Err("the list kept is larger than a list".into());
    }
    let (signature, text) = parted(&signed).ok_or("the list kept has no signature")?;
    verify(text, signature, key.ok_or(WAITS)?)?;
    if signed_at(signature)? <= shipped.signed_at {
        return Ok(None);
    }
    List::read(text, signature).map(Some)
}

/// A list as it is kept: its signature's lines, then its text.
fn parted(signed: &str) -> Option<(&str, &str)> {
    let (at, _) = signed.match_indices('\n').nth(SIGNATURE_LINES - 1)?;
    Some((&signed[..at], &signed[at + 1..]))
}

/// Where the entries of the lists that ruled are kept, beside the list.
fn entries_file(file: &Path) -> PathBuf {
    file.with_extension("known")
}

/// What `keep` could not write, for the logs: the list rules this run all the same.
fn unkept(kept: io::Result<()>) {
    if let Err(error) = kept {
        tracing::warn!(kind = ?error.kind(), "shell.registry_unkept");
    }
}

impl Held {
    pub fn new(list: List) -> Self {
        Self {
            list: RwLock::new(Arc::new(list)),
            kept: None,
            said: AtomicBool::new(false),
        }
    }

    /// The list kept in `file` when `key` signed it after the one shipped, else the one shipped; what is taken
    /// from now on is kept there.
    pub fn kept(file: &Path, key: Option<&str>) -> Self {
        let shipped = shipped();
        let list = kept(file, key, &shipped).unwrap_or_else(|why| {
            tracing::warn!(detail = %why, "shell.registry_kept_refused");
            None
        });
        let beside = entries_file(file);
        let before = fs::read_to_string(&beside).ok().and_then(|text| serde_json::from_str(&text).ok());
        let before: serde_json::Value = before.unwrap_or_default();
        let list = list.unwrap_or(shipped).after(&before);
        // No folder of Kitokey's yet, no model is on disk: none is made before an earlier name's is carried over (D86).
        if list.entries != before && file.parent().is_some_and(Path::is_dir) {
            unkept(keep(&beside, &list.entries.to_string()));
        }
        Self {
            kept: Some(file.into()),
            ..Self::new(list)
        }
    }

    /// The list held, which rules every step.
    pub fn list(&self) -> Arc<List> {
        self.list.read().unwrap().clone()
    }

    /// Reads the list again from `address` under `key`, against the time of the one held.
    pub fn read_again(&self, address: &str, key: Option<&str>) -> ReadAgain {
        match fetch(address, key, self.list().signed_at) {
            Ok(fetched) => {
                // Against the one held now: another reading may have taken a newer one meanwhile.
                let mut list = self.list.write().unwrap();
                if fetched.signed_at <= list.signed_at {
                    return ReadAgain::Kept;
                }
                let fetched = fetched.after(&list.entries);
                // The entries first: cut between the two, no model is forgotten. Not kept, the list is read again at the next start.
                if let Some(file) = &self.kept {
                    unkept(keep(&entries_file(file), &fetched.entries.to_string()).and_then(|()| keep(file, &fetched.signed)));
                }
                *list = Arc::new(fetched);
                ReadAgain::Taken
            }
            Err(why) if why.unread => ReadAgain::Unread(why.said),
            Err(why) if self.said.swap(true, Ordering::Relaxed) => ReadAgain::Again(why.said),
            Err(why) => ReadAgain::Refused(why.said),
        }
    }
}

/// Written whole, beside then in place: a stop in between leaves the list kept before.
fn keep(file: &Path, signed: &str) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    let beside = file.with_extension("list.part");
    fs::write(&beside, signed)
        .and_then(|()| fs::rename(&beside, file))
        .inspect_err(|_| {
            let _ = fs::remove_file(&beside);
        })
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

/// « Recommended » on this computer (D226, ADR-0025 decision 3): of the models the list recommends, the largest
/// the memory a computer reports holds; below them all, the smallest. A service's place has one. When those it
/// recommends all need a later engine (D241), of the ones left.
pub fn recommended(place: &Place, memory: u64) -> &Curated {
    let mut candidates: Vec<&Curated> = place.models.iter().filter(|model| model.recommended).collect();
    if candidates.is_empty() {
        candidates = place.models.iter().collect();
    }
    candidates.sort_by_key(|model| model.memory.unwrap_or(0));
    let held = candidates.iter().rev().find(|model| model.memory.unwrap_or(0) <= memory);
    held.unwrap_or(&candidates[0])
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
    /// The name it is said by, where the list gives one (D241); else `words::model_said`'s rule names it.
    pub name: Option<String>,
    pub size: Size,
    pub speed: Speed,
    pub quality: Quality,
    pub recommended: bool,
    /// The memory a computer reports that the model needs, on this computer alone (D226).
    pub memory: Option<u64>,
    /// The graphics card's memory the model is made for, in GB, where its card says it (D226).
    pub graphics: Option<u64>,
    /// Its file and how the engine is started with it, on this computer alone (D241).
    pub local: Option<Local>,
}

/// A minutes model of this computer: its file as published, and what the list says of how it is started (D241).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Local {
    pub published: Published,
    /// The most tokens it is started for: `context`, else `llm::WHOLE_CONTEXT`.
    pub context: usize,
    /// Its `reasoning` and its `sampling`, as the engine's arguments; none, the file's own or the engine's defaults.
    pub options: Vec<String>,
}

/// What `sampling` may say, each with the engine's argument and its bounds: those the models' cards give (Qwen3.5's and
/// Gemma 4's, read 2026-12-23), as b12774 takes them (`common/arg.cpp`).
const SAMPLING: [(&str, &str, f64, f64); 5] = [
    ("temperature", "--temp", 0.0, 2.0),
    ("top_p", "--top-p", 0.0, 1.0),
    ("top_k", "--top-k", 0.0, 1000.0),
    ("min_p", "--min-p", 0.0, 1.0),
    ("presence_penalty", "--presence-penalty", -2.0, 2.0),
];

/// How the engine is started with a model, as its entry says. A sampling setting this build does not know is read past.
fn local(entry: &serde_json::Value, published: Published) -> Result<Local, String> {
    let context = match entry.get("context") {
        None => llm::WHOLE_CONTEXT,
        Some(tokens) => tokens
            .as_u64()
            .and_then(|tokens| usize::try_from(tokens).ok())
            .filter(|tokens| *tokens >= llm::LEAST_CONTEXT)
            .ok_or("its context is less than any meeting asks")?,
    };
    let mut options = Vec::new();
    if let Some(reasoning) = entry.get("reasoning") {
        let on = reasoning.as_bool().ok_or("its reasoning is neither true nor false")?;
        options.extend(["--reasoning".to_string(), if on { "on" } else { "off" }.into()]);
    }
    if let Some(sampling) = entry.get("sampling") {
        let sampling = sampling.as_object().ok_or("its sampling holds no settings")?;
        for (name, argument, least, most) in SAMPLING {
            let Some(value) = sampling.get(name) else { continue };
            let whole = name != "top_k" || value.is_u64();
            let bound = value.as_f64().is_some_and(|value| (least..=most).contains(&value));
            if !whole || !bound {
                return Err(format!("its {name} is not between {least} and {most}"));
            }
            options.extend([argument.to_string(), value.to_string()]);
        }
    }
    Ok(Local {
        published,
        context,
        options,
    })
}

/// Whether an entry's `engine`, a build of llama.cpp, is later than the one installed (D241).
fn needs_later_engine(entry: &serde_json::Value) -> Result<bool, String> {
    match entry.get("engine") {
        None => Ok(false),
        Some(build) => Ok(build.as_u64().ok_or("its engine is no build's number")? > llm::BUILD),
    }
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
/// build has no sentence for leaves that model out, as does an engine later than this build's (D241), and a service
/// not offered is read past.
pub fn minutes(text: &str) -> Result<Vec<Place>, String> {
    let list: serde_json::Value = serde_json::from_str(text).map_err(|error| format!("the list does not read ({error})"))?;
    let llm = list
        .get("llm")
        .and_then(serde_json::Value::as_array)
        .ok_or("the list curates no model on this computer")?;
    let models = llm
        .iter()
        .enumerate()
        .map(|(index, entry)| here(entry).map_err(|why| format!("here, model {}: {why}", index + 1)))
        .collect::<Result<Vec<_>, String>>()?;
    let mut here = place("here", models)?;
    here.models.retain(|model| model.local.is_some());
    if here.models.is_empty() {
        return Err("here: every model needs a later engine".into());
    }
    let mut places = vec![here];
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

/// A minutes model of this computer, its `local` none when it needs a later engine; `None` as `curated` says.
fn here(entry: &serde_json::Value) -> Result<Option<Curated>, String> {
    let published = listed(entry)?.published;
    let memory = entry["memory"].as_u64().filter(|memory| *memory > 0).ok_or("no memory it needs")?;
    let model = curated(entry, model::file(&published).to_string(), Some(Size::Bytes(published.bytes)))?;
    let local = if needs_later_engine(entry)? {
        None
    } else {
        Some(local(entry, published)?)
    };
    Ok(model.map(|model| Curated {
        memory: Some(memory),
        local,
        ..model
    }))
}

/// The most characters a model's name holds: a card's title, on a line.
const LONGEST_NAME: usize = 40;

/// A model's name as an entry gives it: a text shown as it is, never read as HTML.
fn named(name: &serde_json::Value) -> Option<String> {
    let name = name.as_str()?;
    let short = (1..=LONGEST_NAME).contains(&name.chars().count());
    (short && name.trim() == name && !name.contains(char::is_control)).then(|| name.to_string())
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
    let name = entry.get("name").map(|name| named(name).ok_or("its name is no short text"));
    let name = name.transpose()?;
    Ok(size.zip(speed).zip(quality).map(|((size, speed), quality)| Curated {
        id,
        name,
        size,
        speed,
        quality,
        recommended,
        memory: None,
        graphics: entry["graphics"].as_u64(),
        local: None,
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
            let voices = voice(entry).map_err(said)?;
            for published in [&voices.segmentation, &voices.embedding] {
                if !files.insert(model::file(published)) {
                    return Err(said("a file is another's".into()));
                }
            }
            Ok(voices)
        })
        .collect()
}

/// A model of the voices step.
fn voice(entry: &serde_json::Value) -> Result<Voices, String> {
    let file = |name: &str| {
        let listed = listed(&entry[name]).map_err(|why| format!("its {name}: {why}"))?;
        Ok::<_, String>(listed.published)
    };
    let (segmentation, embedding) = (file("segmentation")?, file("embedding")?);
    let threshold = entry["threshold"].as_f64().filter(|threshold| (0.0..=1.0).contains(threshold));
    let hint = match entry["hint"].as_str() {
        Some("exact") => Hint::Exact,
        Some("none") => Hint::None,
        _ => return Err("no hint this build knows".into()),
    };
    Ok(Voices {
        segmentation,
        embedding,
        threshold: threshold.ok_or("no threshold between 0 and 1")?,
        hint,
    })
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
    // Read once at the start, and again when Settings open: a few strings kept for the run.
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
