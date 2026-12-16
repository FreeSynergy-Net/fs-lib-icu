//! Pattern: Registry – the shipped languages, one data file, asked once for "is this language known".

use fs_kernel_types::{BasicValue, Language};
use icu::locale::Locale;

/// The shipped tags, one per line (copy of `data/shows.toml` of fs-types until that list is served).
const SHIPPED: &str = include_str!("../data/languages.txt");

/// The ICU locale of a shipped language (any region: `de-AT`, `en-GB`); `None` for every other one, so that ICU
/// never answers with its root locale.
pub(crate) fn locale(language: &Language) -> Option<Locale> {
    let locale = Locale::try_from_str(&language.canonical()).ok()?;
    SHIPPED
        .lines()
        .filter_map(|tag| Locale::try_from_str(tag).ok())
        .any(|shipped| shipped.id.language == locale.id.language)
        .then_some(locale)
}
