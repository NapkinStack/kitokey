//! What an address the reports are sent to must be. Read by the build too (`build.rs`): it takes none while the
//! privacy policy does not name the service that handles them.

/// The host of `url`, when reports may be sent there: over TLS, or to a server on this computer, to try it.
pub fn host(url: &str) -> Option<&str> {
    let host = url.split('/').nth(2).filter(|host| !host.is_empty() && !host.contains('@'))?;
    let here = url.starts_with("http://") && host.rsplit_once(':').map_or(host, |(name, _)| name) == "127.0.0.1";
    (url.starts_with("https://") || here).then_some(host)
}

/// The service that handles the reports, as the policy names it. Our relay's address is not there (the decider, 2026-12-28).
const SERVICE: &str = "Bugsink";

/// Whether reports may be sent to `url`, and `policy`, the text of `docs/privacy.md`, names the service that handles them in
/// English and in French. Else why not.
pub fn named(url: &str, policy: &str) -> Result<(), String> {
    host(url).ok_or("no address reports can be sent to")?;
    // Git may write its lines as Windows does.
    let policy = policy.replace("\r\n", "\n");
    let (english, french) = policy
        .split_once("\n## English\n")
        .and_then(|(_, both)| both.split_once("\n## Français\n"))
        .ok_or("the privacy policy has no « English » then « Français » part")?;
    for (language, text) in [("English", english), ("French", french)] {
        if !text.split(|c: char| !c.is_alphanumeric()).any(|word| word == SERVICE) {
            return Err(format!("the privacy policy does not name {SERVICE} in {language}"));
        }
    }
    Ok(())
}
