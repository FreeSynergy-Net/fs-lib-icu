//! `IcuFormats`: the standard kind behind the [`Formats`] port of fs-types.
//!
//! Pattern: Adapter – the foreign crate ICU4X (`icu`, CLDR data) behind the port; none of its types is in a public
//! signature. A language the data does not know, or a value the formatter cannot take, answers the canonical text of
//! [`NeutralFormats`] (the port's defaults), never a guess.

use fs_kernel_types::shows::{
    DecimalSeparator, DisplayText, Formats, NeutralFormats, PluralCategory, ShowLength,
};
use fs_kernel_types::{BasicValue, Date, DateTime, Duration, Language, LocalDateTime, Time};
use icu::calendar::Iso;
use icu::datetime::DateTimeFormatter;
use icu::datetime::fieldsets::{E, M, T, YMD, YMDT};
use icu::locale::Locale;

/// Pattern: Adapter – the locale rules of the CLDR through ICU4X.
#[derive(Clone, Copy, Debug, Default)]
pub struct IcuFormats;

fn locale(language: &Language) -> Option<Locale> {
    Locale::try_from_str(&language.canonical()).ok()
}

fn iso_date(date: Date) -> Option<icu::calendar::Date<Iso>> {
    icu::calendar::Date::try_new_iso(date.year(), date.month(), date.day()).ok()
}

fn clock(hour: u8, minute: u8, second: u8, nano: u32) -> Option<icu::time::Time> {
    icu::time::Time::try_new(hour, minute, second, nano).ok()
}

impl Formats for IcuFormats {
    fn date(&self, date: &Date, length: ShowLength, language: &Language) -> DisplayText {
        let shown = locale(language).zip(iso_date(*date)).and_then(|(loc, d)| {
            let set = match length {
                ShowLength::Short => YMD::short(),
                ShowLength::Long => YMD::long(),
            };
            let f = DateTimeFormatter::try_new(loc.into(), set).ok()?;
            Some(f.format(&d).to_string())
        });
        shown.map_or_else(
            || NeutralFormats.date(date, length, language),
            DisplayText::new,
        )
    }

    fn time(&self, time: &Time, length: ShowLength, language: &Language) -> DisplayText {
        let shown = locale(language)
            .zip(clock(
                time.hour(),
                time.minute(),
                time.second(),
                time.nanosecond(),
            ))
            .and_then(|(loc, t)| {
                let f = DateTimeFormatter::try_new(loc.into(), T::medium()).ok()?;
                Some(f.format(&t).to_string())
            });
        let _ = length;
        shown.map_or_else(
            || NeutralFormats.time(time, length, language),
            DisplayText::new,
        )
    }

    fn local_date_time(
        &self,
        at: &LocalDateTime,
        length: ShowLength,
        language: &Language,
    ) -> DisplayText {
        let shown = locale(language)
            .zip(iso_date(at.date()))
            .zip(clock(at.hour(), at.minute(), at.second(), 0))
            .and_then(|((loc, date), time)| {
                let set = match length {
                    ShowLength::Short => YMDT::short(),
                    ShowLength::Long => YMDT::long(),
                };
                let f = DateTimeFormatter::try_new(loc.into(), set).ok()?;
                Some(f.format(&icu::time::DateTime { date, time }).to_string())
            });
        shown.map_or_else(
            || NeutralFormats.local_date_time(at, length, language),
            DisplayText::new,
        )
    }

    fn month_name(&self, date: &Date, length: ShowLength, language: &Language) -> DisplayText {
        let shown = locale(language).zip(iso_date(*date)).and_then(|(loc, d)| {
            let set = match length {
                ShowLength::Short => M::medium(),
                ShowLength::Long => M::long(),
            };
            let f = DateTimeFormatter::try_new(loc.into(), set).ok()?;
            Some(f.format(&d).to_string())
        });
        shown.map_or_else(
            || NeutralFormats.month_name(date, length, language),
            DisplayText::new,
        )
    }

    fn weekday_name(&self, date: &Date, length: ShowLength, language: &Language) -> DisplayText {
        let shown = locale(language).zip(iso_date(*date)).and_then(|(loc, d)| {
            let set = match length {
                ShowLength::Short => E::short(),
                ShowLength::Long => E::long(),
            };
            let f = DateTimeFormatter::try_new(loc.into(), set).ok()?;
            Some(f.format(&d).to_string())
        });
        shown.map_or_else(
            || NeutralFormats.weekday_name(date, length, language),
            DisplayText::new,
        )
    }

    fn decimal_separator(&self, language: &Language) -> DecimalSeparator {
        let mark = locale(language).and_then(|loc| {
            let f = icu::decimal::DecimalFormatter::try_new(
                loc.into(),
                icu::decimal::options::DecimalFormatterOptions::default(),
            )
            .ok()?;
            let one_and_a_half = icu::decimal::input::Decimal::try_from_str("1.5").ok()?;
            let text = f.format(&one_and_a_half).to_string();
            let mut chars = text.chars();
            chars.next()?;
            chars.next_back()?;
            let mark = chars.as_str().chars().next()?;
            Some(DecimalSeparator::new(mark))
        });
        mark.unwrap_or_else(|| NeutralFormats.decimal_separator(language))
    }

    fn plural_category(&self, count: u64, language: &Language) -> PluralCategory {
        let class = locale(language).and_then(|loc| {
            let rules = icu::plurals::PluralRules::try_new_cardinal(loc.into()).ok()?;
            Some(rules.category_for(count))
        });
        match class {
            Some(icu::plurals::PluralCategory::Zero) => PluralCategory::Zero,
            Some(icu::plurals::PluralCategory::One) => PluralCategory::One,
            Some(icu::plurals::PluralCategory::Two) => PluralCategory::Two,
            Some(icu::plurals::PluralCategory::Few) => PluralCategory::Few,
            Some(icu::plurals::PluralCategory::Many) => PluralCategory::Many,
            Some(icu::plurals::PluralCategory::Other) | None => PluralCategory::Other,
        }
    }

    // `date_time` (an instant with its offset) and `duration` keep the port's defaults until the first test of
    // the offset and the unit words is written (CHECKLIST).
    fn date_time(&self, at: &DateTime, length: ShowLength, language: &Language) -> DisplayText {
        NeutralFormats.date_time(at, length, language)
    }

    fn duration(&self, span: &Duration, length: ShowLength, language: &Language) -> DisplayText {
        NeutralFormats.duration(span, length, language)
    }
}
