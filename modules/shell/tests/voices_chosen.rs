//! A service chosen in Settings to tell the voices (D239): which are proposed, the models each offers, the address and
//! the agreement asked before anything is saved, and this computer chosen back.

use std::{
    io::{Read, Write},
    net::TcpListener,
    thread,
};

use kitokey_shell::{
    providers::{self, Hearing, telling_models},
    settings::Settings,
    summarising::Cause,
    telling::service_named,
    transcription::Refused,
};

/// A service that answers `status` and `body` once, whatever is asked; its address, and what was asked.
fn answering(status: u16, body: &'static str) -> (String, thread::JoinHandle<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}/api/v1", listener.local_addr().unwrap());
    let asked = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut request = [0u8; 4096];
        let read = stream.read(&mut request).unwrap();
        let head = format!(
            "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(format!("{head}{body}").as_bytes()).unwrap();
        String::from_utf8_lossy(&request[..read]).into_owned()
    });
    (address, asked)
}

fn listing(address: String) -> Hearing {
    Hearing {
        name: "OpenRouter",
        address,
        listed: true,
        key_checked: true,
        models: &[],
    }
}

#[test]
fn openrouter_and_mistral_are_proposed_for_the_voices_each_at_its_own_address() {
    let proposed: Vec<_> = providers::telling()
        .into_iter()
        .map(|service| (service.name, service.address))
        .collect();
    assert_eq!(
        proposed,
        [
            ("OpenRouter", "https://openrouter.ai/api/v1".to_string()),
            ("Mistral", "https://api.mistral.ai/v1".to_string()),
        ]
    );
}

/// The shape read at `https://openrouter.ai/api/v1/audio/transcriptions/models` on 2026-12-23: what a model takes is said
/// by each of its endpoints.
#[test]
fn only_the_models_said_to_tell_voices_are_offered_and_no_key_is_sent_to_read_them() {
    let (address, asked) = answering(
        200,
        r#"{"data":[
          {"id":"elevenlabs/scribe-v3","endpoints":[{"output_modalities":[{"type":"transcription","supported_parameters":{"diarize":{"type":"boolean"}}}]}]},
          {"id":"openai/whisper-1","endpoints":[{"output_modalities":[{"type":"transcription","supported_parameters":{"response_format":{"type":"enum"}}}]}]},
          {"id":"nvidia/one-of-two","endpoints":[{"output_modalities":[{"supported_parameters":{}}]},{"output_modalities":[{"supported_parameters":{"diarize":{"type":"boolean"}}}]}]},
          {"id":"a\u0000b","endpoints":[{"output_modalities":[{"supported_parameters":{"diarize":{"type":"boolean"}}}]}]},
          {"id":"no-endpoint"}]}"#,
    );
    assert_eq!(
        telling_models(&listing(address)).unwrap(),
        ["elevenlabs/scribe-v3", "nvidia/one-of-two"]
    );
    let asked = asked.join().unwrap();
    assert!(asked.starts_with("GET /api/v1/audio/transcriptions/models "), "{asked}");
    assert!(!asked.to_lowercase().contains("authorization"), "{asked}");
}

#[test]
fn a_list_not_read_says_its_cause_and_mistral_s_is_named_without_being_asked() {
    let (down, _) = answering(503, "{}");
    assert_eq!(telling_models(&listing(down)), Err(Cause::Down));
    let (unread, _) = answering(200, "not json");
    assert_eq!(telling_models(&listing(unread)), Err(Cause::ProviderFailed));
    let mistral = Hearing {
        // Nobody answers there: asked, it would fail.
        address: "http://127.0.0.1:9/v1".into(),
        ..providers::telling().remove(1)
    };
    assert_eq!(
        telling_models(&mistral).unwrap(),
        ["voxtral-mini-transcribe-3", "voxtral-small-transcribe-3"]
    );
}

#[test]
fn a_service_for_the_voices_needs_https_elsewhere_and_its_host_agreed_to() {
    let agreed = |provider| service_named(provider, "m", true);
    assert_eq!(
        service_named("https://voices.example/v1", "m", false),
        Err(Refused::NotAgreed("voices.example".into()))
    );
    assert_eq!(
        agreed(" https://voices.example/v1 "),
        Ok(("voices.example".into(), Some("voices.example".into())))
    );
    // In the clear, on this computer alone: agreed to or not, the sound never crosses a network unciphered.
    assert_eq!(agreed("http://voices.example/v1"), Err(Refused::Address));
    assert_eq!(
        service_named("http://localhost:8000/v1", "m", false),
        Ok(("localhost:8000".into(), None))
    );
    assert_eq!(agreed("voices.example/v1"), Err(Refused::Address));
    assert_eq!(service_named("https://voices.example/v1", " ", true), Err(Refused::Model));
}

#[test]
fn this_computer_chosen_back_names_no_service_and_keeps_what_was_agreed_to() {
    let mut settings = Settings {
        voices_provider: Some("https://voices.example/v1".into()),
        voices_model: Some("m".into()),
        voices_agreed: Some("voices.example".into()),
        ..Settings::default()
    };
    settings.tell_here();
    assert_eq!((&settings.voices_provider, &settings.voices_model), (&None, &None));
    assert_eq!(settings.voices_agreed.as_deref(), Some("voices.example"));
}
