//! Kitokey's own store (D192): a model of the list is asked first of the decider's signing worker,
//! which answers an address in the `kitokey-models` bucket for a minute's signature; the file comes
//! from there. Refused, unreached, or a file that is not the published one, the same file comes
//! from its Hugging Face address. Whichever host sent it, it is put in its place only with the
//! list's SHA-256 (`model::fetch_checked`).
//!
//! The secret is the decider's choice, kept in the app on purpose: it is set at build from a CI
//! secret, never written in a repository. A build without it asks no worker.

use std::{
    io::Read,
    path::Path,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::model::{self, Failed, Published};

/// The bucket the worker signs addresses in: an address that does not begin here is not asked.
pub const BUCKET: &str = "https://a328093746f0700709527085e4c91dd1.r2.cloudflarestorage.com/kitokey-models/";

/// The worker, its secret and the bucket its addresses must be in.
#[derive(Debug, Clone, Copy)]
pub struct Store<'a> {
    pub worker: &'a str,
    pub secret: &'a str,
    pub bucket: &'a str,
}

/// The store this build was made with: both the worker's address and its secret set at build
/// (`KITOKEY_SIGNER_URL`, `KITOKEY_SIGNER_SECRET`), or none.
pub const BUILT: Option<Store<'static>> = match (option_env!("KITOKEY_SIGNER_URL"), option_env!("KITOKEY_SIGNER_SECRET")) {
    (Some(worker), Some(secret)) if !worker.is_empty() && !secret.is_empty() => Some(Store {
        worker,
        secret,
        bucket: BUCKET,
    }),
    _ => None,
};

/// What the worker checks: HMAC-SHA256 of `file:ts` under the secret, in lower-case hexadecimal.
pub fn signature(secret: &str, file: &str, ts: u64) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("HMAC takes a key of any length");
    mac.update(format!("{file}:{ts}").as_bytes());
    mac.finalize().into_bytes().iter().map(|byte| format!("{byte:02x}")).collect()
}

/// A listed model as the person is shown it before agreeing: the host asked first — the worker's
/// when a store is built in (security rule 1) — its address the one fallen back to.
pub fn shown(published: Published, store: Option<&Store<'static>>) -> Published {
    match store {
        Some(store) => Published {
            host: store.worker.split('/').nth(2).unwrap_or(store.worker),
            ..published
        },
        None => published,
    }
}

/// Fetches `published` to `to`: from the bucket when `store` is given and its worker signs an
/// address, else — or when that fetch fails — from the published address. No room is no room
/// on either host: said at once.
pub fn fetch(published: &Published, store: Option<&Store>, to: &Path, progress: &mut dyn FnMut(u64)) -> Result<(), Failed> {
    let _writing = model::Writing::alone(to);
    // Come while another fetched it: nothing asked again.
    if to.is_file() {
        return Ok(());
    }
    // Cancelled while it waited: no address is asked for, and the fetch below ends at once (D222).
    if let Some(store) = store.filter(|_| !model::cancelled(to)) {
        match signed(store, model::file(published)) {
            // The signed address is a credential for its hour: never said, to the logs or anyone.
            Ok(address) => match model::fetch_checked(published, &address, to, progress) {
                Ok(()) => return Ok(()),
                // No room is no room on either host; a cancel is the person's, never made up for (D221).
                Err(failed @ (Failed::NoRoom { .. } | Failed::Cancelled)) => return Err(failed),
                Err(Failed::NotPublished(_)) => tracing::warn!("shell.store_not_published"),
                Err(Failed::Cut(_)) => tracing::warn!("shell.store_cut"),
            },
            Err(why) => tracing::warn!(why, "shell.store_refused"),
        }
    }
    // Said as the host that answered: Hugging Face's, whatever host was shown first.
    let fallen = Published {
        host: crate::registry::host(published.address),
        ..*published
    };
    model::fetch_checked(&fallen, published.address, to, progress)
}

/// Asks the worker for `file`'s address in the bucket: the address, or why there is none — a refusal with its HTTP status
/// alone, which tells a model it does not sign (400), a request it refuses (403) and too many of them (429) apart.
fn signed(store: &Store, file: &str) -> Result<String, String> {
    if file.is_empty() || !file.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte)) {
        return Err("a file name the worker is not asked for".into());
    }
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "this computer's clock is before 1970")?
        .as_secs();
    // The download's own wait (`model::receive`); a redirect is not followed: the worker answers.
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(30)))
        .timeout_recv_response(Some(Duration::from_secs(60)))
        .timeout_recv_body(Some(Duration::from_secs(20)))
        .http_status_as_error(false)
        .max_redirects(0)
        .tls_config(crate::tls::config())
        .build()
        .into();
    let mut answer = agent
        .get(store.worker)
        .query("model", file)
        .query("ts", ts.to_string())
        .query("sig", signature(store.secret, file, ts))
        .call()
        .map_err(|_| "the worker was not reached")?;
    let status = answer.status().as_u16();
    if status != 200 {
        return Err(format!("the worker refused: HTTP {status}"));
    }
    let mut text = String::new();
    answer
        .body_mut()
        .as_reader()
        .take(4096)
        .read_to_string(&mut text)
        .map_err(|_| "the worker's answer was cut")?;
    #[derive(serde::Deserialize)]
    struct Signed {
        url: String,
    }
    let signed: Signed = serde_json::from_str(&text).map_err(|_| "the worker's answer does not read")?;
    let rest = signed
        .url
        .strip_prefix(store.bucket)
        .ok_or("the worker's address is not in the bucket")?;
    if rest != file && !rest.starts_with(&format!("{file}?")) {
        return Err("the worker's address is another file's".into());
    }
    Ok(signed.url)
}
