//! Whether this computer's memory holds what `kitokey-llm` takes for a meeting (D279): calculated from the list, never
//! measured. A listed model's `memory` is its file, its whole context at 16 bits, and `BESIDE` (ADR-0020): its context
//! is what the two others leave, and a meeting takes its share of it. The list may ask more than it calculated, never
//! less: the context is then counted larger than it is.

use crate::registry::Curated;

/// What the system and the engine's buffers take beside the file and the context, in bytes (ADR-0020).
const BESIDE: u64 = 3_000_000_000;

/// How the engine is started for a context, and whether the memory holds it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// The context at 16 bits, the engine's default: nothing is lost to a text.
    Whole,
    /// It fits with its context at 8 bits alone.
    EightBits,
    /// It does not, even so: the computer writes to its disk, and is slow.
    TooLarge,
}

impl Fit {
    /// What the engine is started with. At 8 bits, the context takes 34 bytes where it took 64 (b12774,
    /// `ggml-common.h`, `block_q8_0`), and flash attention, which it needs, is turned on by the engine
    /// (`llama-context.cpp`). Only where the memory asks for it: a text can lose by it. Published on llama.cpp, against
    /// 16 bits: a divergence under 0.04 for Qwen 3.6, 0.108 for Gemma 4 31B, 0.377 for Gemma 4 26B-A4B
    /// (<https://localbench.substack.com/p/kv-cache-quantization-benchmark>, 2026-04-24, read 2026-12-26).
    pub fn options(self) -> &'static [&'static str] {
        match self {
            Fit::Whole => &[],
            Fit::EightBits | Fit::TooLarge => &["--cache-type-k", "q8_0", "--cache-type-v", "q8_0"],
        }
    }
}

/// How `model` is started for `context` tokens on a computer reporting `memory` bytes; `Whole` where the list does not
/// say what the model needs.
pub fn of(model: &Curated, context: usize, memory: u64) -> Fit {
    let (Some(needed), Some(local)) = (model.memory, &model.local) else {
        return Fit::Whole;
    };
    let fixed = local.published.bytes + BESIDE;
    let Some(whole) = needed.checked_sub(fixed).filter(|whole| *whole > 0) else {
        return Fit::Whole;
    };
    // Multiplied before it is divided, and wide enough for it.
    let share =
        |of: u64, over: u64| (u128::from(whole) * context as u128 * u128::from(of) / (local.context as u128 * u128::from(over))) as u64;
    if fixed + share(1, 1) <= memory {
        Fit::Whole
    } else if fixed + share(34, 64) <= memory {
        Fit::EightBits
    } else {
        Fit::TooLarge
    }
}

/// What fits in place of a model too large: of `models`, the one asking for the most memory that this computer holds
/// for `context` tokens, each at its own most; none, nothing of the list does.
pub fn instead(models: &[Curated], context: usize, memory: u64) -> Option<&Curated> {
    let holds = |model: &&Curated| {
        let whole = model.local.as_ref().map(|local| local.context);
        whole.is_some_and(|whole| of(model, context.min(whole), memory) != Fit::TooLarge)
    };
    models.iter().filter(holds).max_by_key(|model| model.memory)
}

/// What a meeting's page says of a model of this computer before it writes with it.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Said {
    /// Whether this computer's memory holds it for this meeting.
    pub held: bool,
    /// The minutes it takes, from the speed measured here; none measured, none.
    pub minutes: Option<u64>,
}
