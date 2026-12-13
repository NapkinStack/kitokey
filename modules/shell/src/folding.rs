//! Words as they are sought (D127): accents and case aside, the same in the shell and in the window. What each
//! must give is one table, `tests/folding.json`, read by the shell's tests and by the window's e2e alike.

use icu_normalizer::DecomposingNormalizerBorrowed;
use icu_properties::{CodePointMapData, props::GeneralCategory, props::GeneralCategoryGroup};

/// Text as it is sought: decomposed, its marks taken away, in lower case — the whole text lowered, as JavaScript's
/// `toLowerCase` does, so a final sigma is the window's (`tests/folding.json`).
pub fn folded(text: &str) -> String {
    let categories = CodePointMapData::<GeneralCategory>::new();
    let unmarked: String = DecomposingNormalizerBorrowed::new_nfd()
        .normalize(text)
        .chars()
        .filter(|c| !GeneralCategoryGroup::Mark.contains(categories.get(*c)))
        .collect();
    unmarked.to_lowercase()
}
