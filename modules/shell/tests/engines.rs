//! « Auto » (D122, D219): which engine each job takes when Settings name none — on this computer only,
//! never a service online nor one that needs a key; and a choice Settings already hold kept as it is.

use kitokey_shell::{
    engines::{self, State},
    llm, model, providers, registry,
};

#[test]
fn auto_writes_with_kitokey_s_own_engine_once_its_model_is_here() {
    // D219: no other engine of this computer is looked for, preferred nor offered.
    let auto = engines::writing(Some(llm::model().into()));
    assert_eq!(auto.state, State::Ready);
    assert!(llm::is_marker(&auto.provider), "{}", auto.provider);
    assert!(providers::local(&auto.provider), "{}", auto.provider);
    assert_eq!(auto.model, llm::model());
}

#[test]
fn auto_offers_its_engine_s_model_to_download_while_it_is_not_here() {
    let auto = engines::writing(None);
    assert_eq!(auto.state, State::Download);
    assert!(llm::is_marker(&auto.provider), "{}", auto.provider);
    assert_eq!(auto.model, llm::model());
}

#[test]
fn a_writer_settings_name_is_kept_even_online() {
    // No migration: what the user chose stays theirs, a service included — its agreement asked as before.
    let named = ("https://openrouter.ai/api/v1".to_string(), "some/model".to_string());
    assert_eq!(
        engines::writer(Some(named.clone()), &engines::writing(Some(llm::model().into()))),
        Some(named)
    );
}

#[test]
fn kitokey_s_own_engine_is_named_by_the_model_it_is_started_with() {
    // D226: the model follows this computer's memory; one named before, in the settings or by a meeting, is not the
    // one that writes, and the minutes never say it did.
    let models = tempfile::tempdir().unwrap();
    let written_by = |named| llm::written_by(named, models.path());
    let before = (llm::MARKER.to_string(), "a-model-named-before.gguf".to_string());
    assert_eq!(written_by(before), (llm::MARKER.to_string(), llm::model().to_string()));
    let service = ("https://openrouter.ai/api/v1".to_string(), "some/model".to_string());
    assert_eq!(written_by(service.clone()), service);
    // D224: one of the signed list's, chosen by the person, writes whatever the memory.
    for listed in &registry::shipped().places[0].models {
        let chosen = (llm::MARKER.to_string(), listed.id.clone());
        assert_eq!(written_by(chosen.clone()), chosen);
    }
}

#[test]
fn none_named_is_auto_when_it_is_ready() {
    assert_eq!(
        engines::writer(None, &engines::writing(Some(llm::model().into()))),
        Some((llm::MARKER.to_string(), llm::model().to_string()))
    );
}

#[test]
fn none_named_and_auto_not_ready_writes_with_no_one() {
    // Nothing downloaded behind the user's back: they are asked, as before D122.
    assert_eq!(engines::writer(None, &engines::writing(None)), None);
}

#[test]
fn auto_hears_with_the_default_whisper_model_once_it_is_here() {
    let auto = engines::hearing(&[model::file(&model::DEFAULT).to_string()]);
    assert_eq!(auto.state, State::Ready);
    assert_eq!(auto.model, model::file(&model::DEFAULT));
    assert_eq!(auto.bytes, model::DEFAULT.bytes);
}

#[test]
fn auto_offers_the_default_whisper_model_to_download_with_its_size() {
    let auto = engines::hearing(&["ggml-small.bin".to_string()]);
    assert_eq!(auto.state, State::Download);
    assert_eq!(auto.model, model::file(&model::DEFAULT));
    assert_eq!(auto.bytes, 874_188_075);
}

#[test]
fn an_engine_model_of_a_kitokey_that_kept_no_entry_still_serves() {
    // Fetched by a version before D241, then the list changed with an update: no entry of it was kept.
    let folder = tempfile::tempdir().unwrap();
    std::fs::write(folder.path().join("larger.gguf"), b"GGUF GGUF").unwrap();
    std::fs::write(folder.path().join("smaller.GGUF"), b"GGUF").unwrap();
    std::fs::write(folder.path().join("cut.gguf.part"), b"G").unwrap();
    std::fs::write(folder.path().join("ggml-other.bin"), b"G").unwrap();
    std::fs::create_dir(folder.path().join("folder.gguf")).unwrap();
    // The smallest: the one sure to fit in this computer's memory.
    assert_eq!(llm::unlisted(folder.path()), ["smaller.GGUF", "larger.gguf"]);
    assert_eq!(llm::serving(folder.path()).as_deref(), Some("smaller.GGUF"));
    assert_eq!(llm::whole("smaller.GGUF"), llm::WHOLE_CONTEXT);
    assert_eq!(llm::unlisted(&folder.path().join("absent")), Vec::<String>::new());
}
