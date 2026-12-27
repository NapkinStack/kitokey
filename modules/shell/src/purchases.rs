//! What the Mac App Store sells of Kitokey (PDR-0010, D139): the « 14-day Trial », the full unlock, a restore, and the
//! unlock's price as Apple writes it. Asked through `mac/Store.swift` by the few C functions of `mac/Bridge.swift`; each
//! waits for Apple's answer, never called on the window's thread. Elsewhere nothing is sold here: Windows' purchase is
//! `licence::purchase`.

use std::{
    sync::Mutex,
    time::{Duration, Instant},
};

use crate::licence::Licence;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Product {
    Trial,
    Unlock,
}

/// What asking Apple for a purchase came to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    Given(Licence),
    /// Closed by the person.
    Cancelled,
    /// Someone else approves it first (Ask to Buy): `changed` says it later.
    Pending,
}

/// The last purchase of this run, and when.
static GIVEN: Mutex<Option<(Licence, Instant)>> = Mutex::new(None);

/// Whether this build sells Kitokey itself: the Mac's, or a stand-in that names a price.
pub fn sells() -> bool {
    #[cfg(debug_assertions)]
    if let Some(file) = stand_in::file() {
        return stand_in::word(&file, "price").is_some();
    }
    cfg!(target_os = "macos")
}

/// The unlock's price, as Apple writes it for this account's country.
pub fn price() -> Result<String, String> {
    #[cfg(debug_assertions)]
    if let Some(file) = stand_in::file() {
        return stand_in::price(&file);
    }
    apple::price()
}

/// Asks Apple for a purchase, its own dialog shown: answers once the person has.
pub fn buy(product: Product) -> Result<Answer, String> {
    #[cfg(debug_assertions)]
    if let Some(file) = stand_in::file() {
        return stand_in::buy(&file, product);
    }
    let answer = apple::buy(product)?;
    if let Answer::Given(licence) = answer {
        *GIVEN.lock().unwrap() = Some((licence, Instant::now()));
    }
    Ok(answer)
}

/// What the account bought before, asked of Apple again: only on the person's gesture, it may ask for a password.
pub fn restore() -> Result<Answer, String> {
    #[cfg(debug_assertions)]
    if let Some(file) = stand_in::file() {
        return stand_in::restore(&file);
    }
    apple::restore()
}

/// What the account owns now, a purchase just made counted at once.
#[cfg(target_os = "macos")]
pub fn owned() -> Result<Licence, String> {
    let given = GIVEN.lock().unwrap().map(|(licence, at)| (licence, at.elapsed()));
    apple::owned().map(|read| settled(read, given))
}

/// `told` each time Apple says a purchase changed while Kitokey is open: approved, refunded, or made on another Mac.
pub fn changed(told: fn()) {
    #[cfg(debug_assertions)]
    if stand_in::file().is_some() {
        return;
    }
    apple::changed(told);
}

/// How long a purchase stands against an account that does not say it yet: 0.6 s seen on GitHub's Mac, 2026-12-26.
const SETTLES: Duration = Duration::from_secs(10);

/// The licence read, or the one just bought when the account says less than it.
pub fn settled(read: Licence, given: Option<(Licence, Duration)>) -> Licence {
    match given {
        Some((given, since)) if since < SETTLES && read != Licence::Bought && given != Licence::NotBought => given,
        _ => read,
    }
}

#[cfg(target_os = "macos")]
mod apple {
    use std::ffi::c_char;

    use super::{Answer, Licence, Product};

    // Each answers a code of `Bridge.swift`, `since` written with the trial's.
    unsafe extern "C" {
        fn kitokey_store_owned(since: *mut i64) -> i32;
        fn kitokey_store_price(into: *mut c_char, room: i32) -> i32;
        fn kitokey_store_buy(trial: bool, since: *mut i64) -> i32;
        fn kitokey_store_restore(since: *mut i64) -> i32;
        fn kitokey_store_changed(told: extern "C" fn());
    }

    fn answer(code: i32, since: i64) -> Result<Answer, String> {
        match code {
            0 => Ok(Answer::Given(Licence::NotBought)),
            1 => Ok(Answer::Given(Licence::TrialSince(since))),
            2 => Ok(Answer::Given(Licence::Bought)),
            3 => Ok(Answer::Cancelled),
            4 => Ok(Answer::Pending),
            -1 => Err("the App Store did not answer in time".into()),
            -2 => Err("the App Store lists no such product".into()),
            _ => Err("the App Store could not be read".into()),
        }
    }

    fn licence(asked: unsafe extern "C" fn(*mut i64) -> i32) -> Result<Licence, String> {
        let mut since = 0;
        // SAFETY: `since` outlives the call, which writes it before it answers.
        match answer(unsafe { asked(&mut since) }, since)? {
            Answer::Given(licence) => Ok(licence),
            Answer::Cancelled | Answer::Pending => Err("the App Store answered a purchase to a reading".into()),
        }
    }

    pub fn owned() -> Result<Licence, String> {
        licence(kitokey_store_owned)
    }

    pub fn restore() -> Result<Answer, String> {
        let mut since = 0;
        // SAFETY: as in `licence`.
        answer(unsafe { kitokey_store_restore(&mut since) }, since)
    }

    pub fn buy(product: Product) -> Result<Answer, String> {
        let mut since = 0;
        // SAFETY: as in `licence`.
        let code = unsafe { kitokey_store_buy(product == Product::Trial, &mut since) };
        answer(code, since)
    }

    pub fn price() -> Result<String, String> {
        let mut said = [0u8; 64];
        // SAFETY: at most `said`'s length is written, and how much is answered.
        let length = unsafe { kitokey_store_price(said.as_mut_ptr().cast(), said.len() as i32) };
        if length < 0 {
            answer(length, 0)?;
        }
        let price = usize::try_from(length)
            .ok()
            .and_then(|length| said.get(..length))
            .unwrap_or_default();
        match std::str::from_utf8(price) {
            Ok(price) if !price.is_empty() => Ok(price.to_owned()),
            _ => Err("the App Store said no price".into()),
        }
    }

    static TOLD: std::sync::OnceLock<fn()> = std::sync::OnceLock::new();

    extern "C" fn heard() {
        if let Some(told) = TOLD.get() {
            told();
        }
    }

    pub fn changed(told: fn()) {
        if TOLD.set(told).is_ok() {
            // SAFETY: `heard` lives as long as the program.
            unsafe { kitokey_store_changed(heard) };
        }
    }
}

#[cfg(not(target_os = "macos"))]
mod apple {
    use super::{Answer, Product};

    const NONE: &str = "nothing is sold here";

    pub fn price() -> Result<String, String> {
        Err(NONE.into())
    }

    pub fn buy(_: Product) -> Result<Answer, String> {
        Err(NONE.into())
    }

    pub fn restore() -> Result<Answer, String> {
        Err(NONE.into())
    }

    pub fn changed(_: fn()) {}
}

/// The store stood in, in a build for trying Kitokey only: the lines after the first of `KITOKEY_LICENCE`'s file
/// (`licence::read`) — `price <price>`, `trial <answer>`, `unlock <answer>`, `restore <answer>` —, an answer being a
/// licence's word, `cancelled`, `pending`, or anything else for a store that does not answer. A licence given is written
/// as the file's first line, as Apple keeps it.
#[cfg(debug_assertions)]
mod stand_in {
    use std::path::{Path, PathBuf};

    use super::{Answer, Licence, Product};
    use crate::licence::named;

    pub fn file() -> Option<PathBuf> {
        std::env::var_os("KITOKEY_LICENCE").map(PathBuf::from)
    }

    pub fn word(file: &Path, asked: &str) -> Option<String> {
        let said = std::fs::read_to_string(file).ok()?;
        said.lines()
            .skip(1)
            .find_map(|line| Some(line.strip_prefix(asked)?.strip_prefix(' ')?.trim().to_owned()))
    }

    pub fn price(file: &Path) -> Result<String, String> {
        word(file, "price")
            .filter(|price| price != "unread")
            .ok_or_else(|| "the stand-in store says no price".into())
    }

    fn given(file: &Path, word: &str) -> Result<Licence, String> {
        let licence = named(word)?;
        let said = std::fs::read_to_string(file).map_err(|error| error.to_string())?;
        let rest = said.split_once('\n').map_or("", |(_, rest)| rest);
        std::fs::write(file, format!("{word}\n{rest}")).map_err(|error| error.to_string())?;
        Ok(licence)
    }

    pub fn buy(file: &Path, product: Product) -> Result<Answer, String> {
        answered(
            file,
            match product {
                Product::Trial => "trial",
                Product::Unlock => "unlock",
            },
        )
    }

    fn answered(file: &Path, asked: &str) -> Result<Answer, String> {
        match word(file, asked).unwrap_or_default().as_str() {
            "cancelled" => Ok(Answer::Cancelled),
            "pending" => Ok(Answer::Pending),
            word => given(file, word).map(Answer::Given),
        }
    }

    pub fn restore(file: &Path) -> Result<Answer, String> {
        answered(file, "restore")
    }
}
