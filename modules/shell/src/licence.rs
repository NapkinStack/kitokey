//! Kitokey's licence, as the shell sees it, and the trial's gate before a recording (PDR-0005,
//! D83; PDR-0010, D139). The gate is the same on every system; each store's trial has its own rule.

use std::path::Path;

use crate::trial;

/// The window the Store's dialogs belong to: on Windows, its handle, as Microsoft requires of a
/// desktop application before any reading or purchase (*In-app purchases and trials*); none when
/// Kitokey shows in the tray alone. Elsewhere unused.
pub type Owner = Option<isize>;

/// What the licence is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Licence {
    Bought,
    /// The Microsoft Store's trial, whose days and meetings Kitokey counts (`trial`).
    Trial,
    /// The Mac App Store's « 14-day Trial », since the date Apple gives its first purchase, in seconds since 1970.
    TrialSince(i64),
    /// The Mac App Store's download, neither its trial started nor Kitokey bought.
    NotBought,
    /// The Store answers a licence that is not active.
    Inactive,
    /// Not installed from the Store: the zip, a package signed for a run, Linux.
    NotFromStore,
}

/// The licence now, read anew at each call: one bought while Kitokey is open is bought at the next
/// recording. An error is a licence that could not be read.
///
/// With `KITOKEY_LICENCE` naming a file, in a build for trying Kitokey only, the file's word
/// stands in for it — `bought`, `trial`, `trial since <seconds>`, `not bought`, `inactive` or `none`,
/// anything else not read; the lines after it stand in for the Mac's store (`purchases`) —: the window's end-to-end
/// scenario holds the gate on Linux. A build made for release has no such reading.
///
/// On Windows, the Store's own answer (`StoreContext.GetAppLicenseAsync`): a process Windows did
/// not start from a package — the zip — is not from the Store, asked nothing; a package answers
/// what the Store says of it. On the Mac, what the Apple Account owns of Kitokey (`purchases::owned`); a build that is
/// not the Mac App Store's is not read, and records. Elsewhere, not from the Store.
pub fn read(owner: Owner) -> Result<Licence, String> {
    #[cfg(debug_assertions)]
    if let Some(file) = std::env::var_os("KITOKEY_LICENCE") {
        return stand_in(Path::new(&file));
    }
    #[cfg(windows)]
    return store::licence(owner);
    #[cfg(target_os = "macos")]
    {
        let _ = owner;
        crate::purchases::owned()
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        let _ = owner;
        Ok(Licence::NotFromStore)
    }
}

/// What asking the Store for the purchase came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Purchase {
    /// The Store's dialog answered: bought, already bought, or closed by the user.
    Answered,
    /// The Store's dialog failed, or never started (Microsoft Q&A 24011): its page for Kitokey,
    /// by this address, is what « Acheter » opens in its place.
    Page(String),
    /// Nothing to buy from: not from the Store, or the stand-in licence, whose purchase is the
    /// test's own (`KITOKEY_LICENCE`).
    Nothing,
}

/// Kitokey's own Store ID, the product's — twelve letters and digits, `9NBLGGH4R315` in Microsoft's
/// example —, as the Store's licence names it (`product`) — none
/// outside the Store. Never written in the code: it is the identity the decider reserves in
/// Partner Center, which only the Store knows. Read, like the licence, off the window's thread.
pub fn store_id(owner: Owner) -> Result<Option<String>, String> {
    #[cfg(debug_assertions)]
    if std::env::var_os("KITOKEY_LICENCE").is_some() {
        return Ok(None);
    }
    #[cfg(windows)]
    return store::id(owner);
    #[cfg(not(windows))]
    {
        let _ = owner;
        Ok(None)
    }
}

/// Asks the Store to buy Kitokey, by its Store ID, its dialog owned by the window: to be called on
/// the thread of that window, as the Store requires (Microsoft Q&A 24011). Returns at once; `done`
/// is told what came of it, from another thread. Elsewhere than Windows, nothing to buy from.
pub fn purchase(owner: Owner, id: &str, done: impl FnOnce(Purchase) + Send + 'static) {
    #[cfg(windows)]
    store::purchase(owner, id, done);
    #[cfg(not(windows))]
    {
        let _ = (owner, id);
        done(Purchase::Nothing);
    }
}

/// The product's Store ID in a SKU's (`<product Store ID>/xxxx`, *Store IDs*): exactly 12 ASCII
/// letters and digits, as Microsoft documents it; anything else is no ID, and nothing is bought
/// or opened with it.
pub fn product(sku: &str) -> Option<&str> {
    let id = sku.split('/').next()?;
    (id.len() == 12 && id.bytes().all(|byte| byte.is_ascii_alphanumeric())).then_some(id)
}

/// The Store's page for a product, by its Store ID: the address Microsoft recommends.
pub fn page(id: &str) -> String {
    format!("ms-windows-store://pdp/?ProductId={id}")
}

#[cfg(debug_assertions)]
fn stand_in(file: &Path) -> Result<Licence, String> {
    loop {
        let said = std::fs::read_to_string(file).map_err(|error| error.to_string())?;
        match said.lines().next().unwrap_or_default() {
            // A store that has not answered yet: waited for until the file says something else.
            "silent" => std::thread::sleep(std::time::Duration::from_millis(50)),
            word => return named(word),
        }
    }
}

/// The licence a word of the stand-in names.
#[cfg(debug_assertions)]
pub(crate) fn named(said: &str) -> Result<Licence, String> {
    let said = said.trim();
    if let Some(since) = said.strip_prefix("trial since ").and_then(|since| since.parse().ok()) {
        return Ok(Licence::TrialSince(since));
    }
    match said {
        "bought" => Ok(Licence::Bought),
        "trial" => Ok(Licence::Trial),
        "not bought" => Ok(Licence::NotBought),
        "inactive" => Ok(Licence::Inactive),
        "none" => Ok(Licence::NotFromStore),
        other => Err(format!("the stand-in licence says {other:?}")),
    }
}

/// Whether a recording starting now is refused: once a trial is over, and on the Mac App Store
/// before the person starts the trial or buys. A licence not read, not active or not from a store
/// records: a recording is never refused on a doubt.
pub fn refused(licence: &Result<Licence, String>, meetings: &Path, now: i64) -> bool {
    match licence {
        Ok(Licence::Trial) => trial::over(meetings, now),
        Ok(Licence::TrialSince(first)) => trial::days_left(*first, now) == 0,
        Ok(Licence::NotBought) => true,
        Ok(Licence::Bought | Licence::Inactive | Licence::NotFromStore) | Err(_) => false,
    }
}

/// What Settings say is left of a trial that is not over, and of nothing else. Over, the refusal
/// says the rest; none either when it cannot be told.
pub fn left(licence: &Result<Licence, String>, meetings: &Path, now: i64) -> Option<trial::Left> {
    match licence {
        Ok(Licence::Trial) => trial::left(meetings, now),
        // Apple's trial is days alone (PDR-0010).
        Ok(Licence::TrialSince(first)) => Some(trial::Left {
            days: trial::days_left(*first, now),
            meetings: 0,
        }),
        _ => None,
    }
    .filter(|left| !left.over())
}

/// The Store, through `Windows.Services.Store` (Windows 10, version 1607 and later).
#[cfg(windows)]
mod store {
    use std::{sync::mpsc, thread, time::Duration};

    use windows::{
        ApplicationModel::Package,
        Services::Store::{StoreAppLicense, StoreContext, StorePurchaseStatus},
        Win32::{Foundation::HWND, UI::Shell::IInitializeWithWindow},
        core::{HRESULT, HSTRING, Interface},
    };

    use super::{Licence, Owner, Purchase, page, product};

    /// `APPMODEL_ERROR_NO_PACKAGE`: the process has no package's identity.
    const NO_PACKAGE: HRESULT = HRESULT::from_win32(15_700);

    /// How long the Store is waited for, a recording waiting on it: past this, a licence that
    /// could not be read, which records.
    const WAIT: Duration = Duration::from_secs(5);

    /// The Store's context, given the window its dialogs belong to before anything is asked.
    fn context(owner: Owner) -> windows::core::Result<StoreContext> {
        let context = StoreContext::GetDefault()?;
        if let Some(window) = owner {
            // SAFETY: a window's handle, given by the toolkit for a window that is open.
            unsafe { context.cast::<IInitializeWithWindow>()?.Initialize(HWND(window as *mut _))? };
        }
        Ok(context)
    }

    /// Whether Windows started Kitokey from a package; a doubt is an error.
    fn packaged() -> windows::core::Result<bool> {
        match Package::Current() {
            Ok(_) => Ok(true),
            Err(error) if error.code() == NO_PACKAGE => Ok(false),
            Err(error) => Err(error),
        }
    }

    /// The Store's licence of this package, none outside a package; asked on a thread of its own
    /// — never the window's, whose messages a wait would hold —, waited for at most `WAIT`.
    fn app_licence(owner: Owner) -> Result<Option<StoreAppLicense>, String> {
        let (sent, received) = mpsc::channel();
        thread::spawn(move || {
            let read = packaged().and_then(|packaged| packaged.then(|| context(owner)?.GetAppLicenseAsync()?.join()).transpose());
            let _ = sent.send(read);
        });
        received
            .recv_timeout(WAIT)
            .map_err(|_| format!("the Store did not answer within {} s", WAIT.as_secs()))?
            .map_err(|error| error.to_string())
    }

    pub fn licence(owner: Owner) -> Result<Licence, String> {
        let Some(licence) = app_licence(owner)? else {
            return Ok(Licence::NotFromStore);
        };
        let read = || -> windows::core::Result<Licence> {
            Ok(if !licence.IsActive()? {
                Licence::Inactive
            } else if licence.IsTrial()? {
                Licence::Trial
            } else {
                Licence::Bought
            })
        };
        read().map_err(|error| error.to_string())
    }

    pub fn id(owner: Owner) -> Result<Option<String>, String> {
        let Some(licence) = app_licence(owner)? else {
            return Ok(None);
        };
        let sku = licence.SkuStoreId().map_err(|error| error.to_string())?.to_string();
        // An empty SKU: no product to buy. Any other that is not the documented form is said.
        if sku.is_empty() {
            return Ok(None);
        }
        product(&sku)
            .map(|id| Some(id.to_owned()))
            .ok_or_else(|| format!("the Store's licence names no product Store ID ({} characters)", sku.len()))
    }

    pub fn purchase(owner: Owner, id: &str, done: impl FnOnce(Purchase) + Send + 'static) {
        let fallback = page(id);
        let asked = context(owner).and_then(|context| context.RequestPurchaseAsync(&HSTRING::from(id)));
        let operation = match asked {
            Ok(operation) => operation,
            Err(error) => {
                tracing::warn!(detail = %error, "shell.purchase_failed");
                return done(Purchase::Page(fallback));
            }
        };
        let when = operation.when(move |result| {
            let answered = result.and_then(|result| Ok((result.Status()?, result.ExtendedError()?)));
            done(match answered {
                Ok((StorePurchaseStatus::Succeeded | StorePurchaseStatus::AlreadyPurchased, _)) => Purchase::Answered,
                // Closed by the user: their choice, nothing opened in its place.
                Ok((StorePurchaseStatus::NotPurchased, error)) if error.is_ok() => Purchase::Answered,
                Ok((status, error)) => {
                    tracing::warn!(status = status.0, detail = %error, "shell.purchase_failed");
                    Purchase::Page(fallback)
                }
                Err(error) => {
                    tracing::warn!(detail = %error, "shell.purchase_failed");
                    Purchase::Page(fallback)
                }
            });
        });
        // `when` only fails if the operation cannot take a handler: then `done` was dropped, and
        // the window's wait ends without an answer.
        if let Err(error) = when {
            tracing::warn!(detail = %error, "shell.purchase_failed");
        }
    }
}
