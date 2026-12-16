//! Pattern: Registry – the shipped languages of fs-types, asked once for "is this language known".

use fs_kernel_types::shows::shipped_languages;
use fs_kernel_types::{BasicValue, Language};
use icu::locale::Locale;

/// The ICU locale of a shipped language (any region: `de-AT`, `en-GB`); `None` for every other one, so that ICU
/// never answers with its root locale.
pub(crate) fn locale(language: &Language) -> Option<Locale> {
    let locale = Locale::try_from_str(&language.canonical()).ok()?;
    shipped_languages()
        .iter()
        .filter_map(|shipped| Locale::try_from_str(&shipped.canonical()).ok())
        .any(|shipped| shipped.id.language == locale.id.language)
        .then_some(locale)
}
