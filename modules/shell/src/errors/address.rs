//! What an address the reports are sent to must be. Read by the build too (`build.rs`): it takes no address the privacy
//! policy does not name.

/// The host of `url`, when reports may be sent there: over TLS, or to a server on this computer, to try it.
pub fn host(url: &str) -> Option<&str> {
    let host = url.split('/').nth(2).filter(|host| !host.is_empty() && !host.contains('@'))?;
    let here = url.starts_with("http://") && host.rsplit_once(':').map_or(host, |(name, _)| name) == "127.0.0.1";
    (url.starts_with("https://") || here).then_some(host)
}

/// Whether `policy`, the text of `docs/privacy.md`, names `url` in English and in French, its path with its host: the host
/// alone may be named for another thing, a site or an address to write to. Else why not.
pub fn named(url: &str, policy: &str) -> Result<(), String> {
    host(url).ok_or("no address reports can be sent to")?;
    let bare = |word: &str| {
        let word = word.trim_end_matches(['.', ':', '/']);
        word.strip_prefix("https://").unwrap_or(word).to_ascii_lowercase()
    };
    let address = bare(url);
    // Git may write its lines as Windows does.
    let policy = policy.replace("\r\n", "\n");
    let (english, french) = policy
        .split_once("\n## English\n")
        .and_then(|(_, both)| both.split_once("\n## Français\n"))
        .ok_or("the privacy policy has no « English » then « Français » part")?;
    for (language, text) in [("English", english), ("French", french)] {
        let mut words = text.split(|c: char| !(c.is_ascii_alphanumeric() || ".-:/_@".contains(c)));
        if !words.any(|word| bare(word) == address) {
            return Err(format!("the privacy policy does not name {address} in {language}"));
        }
    }
    Ok(())
}
