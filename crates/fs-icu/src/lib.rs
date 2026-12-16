//! `IcuFormats`: the standard kind behind the [`Formats`] port of fs-types.
//!
//! Pattern: Adapter – the foreign crate ICU4X (`icu`, CLDR data) behind the port; none of its types is in a public
//! signature. A language the data does not know, or a value the formatter cannot take, answers the canonical text of
//! [`NeutralFormats`] (the port's defaults), never a guess.

mod formats;
mod shipped;

/// Pattern: Adapter – the locale rules of the CLDR through ICU4X.
#[derive(Clone, Copy, Debug, Default)]
pub struct IcuFormats;
