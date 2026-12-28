//! A server of one's own, set by an earlier version (D295): read as it was, its key under the same account.

use kitokey_shell::{
    providers,
    settings::{Engine, read},
    telling, transcription,
};

/// Three steps set up under « Avancé » by an earlier version, each at a server of one's own (D295).
const OWN_SERVERS: &str = "engine = \"service\"\ntranscription_provider = \"https://hears.example/v1\"\ntranscription_model = \"whisper-own\"\ntranscription_agreed = \"hears.example\"\nvoices_provider = \"https://tells.example/v1\"\nvoices_model = \"voices-own\"\nvoices_agreed = \"tells.example\"\nminutes_provider = \"https://writes.example/v1\"\nminutes_model = \"writer-own\"\nminutes_agreed = \"writes.example\"\n";

#[test]
fn a_server_of_ones_own_kept_by_an_earlier_version_is_the_one_used_with_its_key() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("settings.toml");
    std::fs::write(&path, OWN_SERVERS).unwrap();
    let read_as = read(&path).unwrap();
    assert_eq!(read_as.engine, Engine::Service);
    let steps = [
        (
            &read_as.transcription_provider,
            &read_as.transcription_model,
            &read_as.transcription_agreed,
        ),
        (&read_as.voices_provider, &read_as.voices_model, &read_as.voices_agreed),
        (&read_as.minutes_provider, &read_as.minutes_model, &read_as.minutes_agreed),
    ];
    let kept = [("hears", "whisper-own"), ("tells", "voices-own"), ("writes", "writer-own")];
    for ((provider, model, agreed), (who, named)) in steps.into_iter().zip(kept) {
        assert_eq!(provider.as_deref(), Some(format!("https://{who}.example/v1").as_str()));
        assert_eq!(model.as_deref(), Some(named));
        // Agreed to already: nothing is asked again.
        assert_eq!(agreed.as_deref(), Some(format!("{who}.example").as_str()));
    }
    // The keyring's accounts those versions wrote under, a step each: the same key is found.
    assert_eq!(transcription::key_account("hears.example"), "transcription hears.example");
    assert_eq!(telling::key_account("tells.example"), "voices tells.example");
    assert_eq!(providers::host("https://writes.example/v1").as_deref(), Some("writes.example"));
}
