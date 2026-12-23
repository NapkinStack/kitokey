//! « Auto » (D122, PDR-0008): the engine each job takes when Settings name none — the default
//! Whisper model to hear, Kitokey's own engine to write (`llm`, D219) —, on this computer only: never a service online nor one
//! that needs a key, which stay the user's explicit choice with its agreement. Settings' `None` is
//! « Auto »; a choice they hold is kept as it is, nothing migrated.

use serde::Serialize;

use crate::{llm, model};

/// Where « Auto »'s engine stands: usable now, or its model to download.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Ready,
    Download,
}

/// Who « Auto » writes with: Kitokey's own engine and its model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Writing {
    pub provider: String,
    pub model: String,
    pub state: State,
}

/// What « Auto » hears with: the default Whisper model, by its file's name, and its size.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Hearing {
    pub model: String,
    pub state: State,
    pub bytes: u64,
}

/// « Auto » to write: Kitokey's own engine (D143, D219), ready once a model of its is here, `serving` (`llm::serving`),
/// else its model to download. No other engine of this computer is looked for.
pub fn writing(serving: Option<String>) -> Writing {
    Writing {
        provider: llm::MARKER.into(),
        state: if serving.is_some() { State::Ready } else { State::Download },
        model: serving.unwrap_or_else(|| llm::model().into()),
    }
}

/// Who writes: the one Settings (or a meeting, or a Refaire…) `named`, kept as it is; none named,
/// « Auto » when it is ready — else no one, and the user is asked, as before « Auto ».
pub fn writer(named: Option<(String, String)>, auto: &Writing) -> Option<(String, String)> {
    named.or_else(|| (auto.state == State::Ready).then(|| (auto.provider.clone(), auto.model.clone())))
}

/// « Auto » to hear: the default Whisper model (`model::DEFAULT`), ready once its file is among
/// those `listed` here, else to download at its size.
pub fn hearing(listed: &[String]) -> Hearing {
    let file = model::file(&model::DEFAULT);
    let state = if listed.iter().any(|name| name == file) {
        State::Ready
    } else {
        State::Download
    };
    Hearing {
        model: file.to_string(),
        state,
        bytes: model::DEFAULT.bytes,
    }
}
