//! What an address the reports are sent to must be. Read by the build too (`build.rs`): it takes no address whose host
//! the privacy policy does not name.

/// The host of `url`, when reports may be sent there: over TLS, or to a server on this computer, to try it.
pub fn host(url: &str) -> Option<&str> {
    let host = url.split('/').nth(2).filter(|host| !host.is_empty() && !host.contains('@'))?;
    let here = url.starts_with("http://") && host.rsplit_once(':').map_or(host, |(name, _)| name) == "127.0.0.1";
    (url.starts_with("https://") || here).then_some(host)
}

/// Whether `policy`, the text of `docs/privacy.md`, names the host of `url` in English and in French; else why not.
pub fn named(url: &str, policy: &str) -> Result<(), String> {
    let host = host(url).ok_or("no address reports can be sent to")?;
    let (english, french) = policy
        .split_once("\n## English\n")
        .and_then(|(_, both)| both.split_once("\n## Français\n"))
        .ok_or("the privacy policy has no « English » then « Français » part")?;
    for (language, text) in [("English", english), ("French", french)] {
        let mut words = text.split(|c: char| !(c.is_ascii_alphanumeric() || ".-:".contains(c)));
        if !words.any(|word| word.trim_end_matches(['.', ':']).eq_ignore_ascii_case(host)) {
            return Err(format!("the privacy policy does not name {host} in {language}"));
        }
    }
    Ok(())
}
