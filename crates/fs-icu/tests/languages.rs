//! Every call of the port answers for every shipped language.

use fs_icu::IcuFormats;
use fs_kernel_types::shows::{Formats, NeutralFormats, ShowLength};
use fs_kernel_types::{BasicValue, Date, Language, LocalDateTime, Time};

/// The one list the adapter itself reads.
const SHIPPED: &str = include_str!("../data/languages.txt");

fn every_call(
    formats: &dyn Formats,
    day: Date,
    time: Time,
    at: LocalDateTime,
    length: ShowLength,
    lang: &Language,
) -> [String; 5] {
    [
        formats.date(&day, length, lang),
        formats.time(&time, length, lang),
        formats.local_date_time(&at, length, lang),
        formats.month_name(&day, length, lang),
        formats.weekday_name(&day, length, lang),
    ]
    .map(|text| text.as_str().to_owned())
}

#[test]
fn a_language_without_data_answers_the_neutral_text() {
    let day = Date::parse("2026-12-16").expect("a date");
    let time = Time::new(15, 4, 5, 0).expect("a time");
    let at = LocalDateTime::parse("2026-12-16T15:04:05").expect("a local date-time");
    for tag in ["xx", "tlh", "qaa"] {
        let lang = Language::parse(tag).expect("a language tag");
        for length in [ShowLength::Short, ShowLength::Long] {
            assert_eq!(
                every_call(&IcuFormats, day, time, at, length, &lang),
                every_call(&NeutralFormats, day, time, at, length, &lang),
                "{tag}"
            );
        }
        assert_eq!(
            IcuFormats.decimal_separator(&lang),
            NeutralFormats.decimal_separator(&lang)
        );
        assert_eq!(
            IcuFormats.plural_category(1, &lang),
            NeutralFormats.plural_category(1, &lang)
        );
    }
}

#[test]
fn a_region_of_a_shipped_language_is_known() {
    let day = Date::parse("2026-12-16").expect("a date");
    for tag in ["de-AT", "en-GB"] {
        let lang = Language::parse(tag).expect("a language tag");
        let shown = IcuFormats.date(&day, ShowLength::Long, &lang);
        assert!(shown.as_str().contains("2026"), "{tag}: {shown}");
        assert_ne!(shown.as_str(), "2026-12-16", "{tag}");
    }
}

#[test]
fn a_short_time_has_no_seconds() {
    let time = Time::new(15, 4, 5, 0).expect("a time");
    let at = LocalDateTime::parse("2026-12-16T15:04:05").expect("a local date-time");
    for tag in SHIPPED.lines() {
        let lang = Language::parse(tag).expect("a language tag");
        let short = [
            IcuFormats.time(&time, ShowLength::Short, &lang),
            IcuFormats.local_date_time(&at, ShowLength::Short, &lang),
        ];
        let full = [
            IcuFormats.time(&time, ShowLength::Long, &lang),
            IcuFormats.local_date_time(&at, ShowLength::Long, &lang),
        ];
        for (s, l) in short.iter().zip(&full) {
            // Seconds "05" after a separator, in Latin or Arabic digits.
            for seconds in [":05", ".05", ":٠٥"] {
                assert!(!s.as_str().contains(&format!("04{seconds}")), "{tag}: {s}");
            }
            assert_ne!(s, l, "{tag}");
        }
    }
}

#[test]
fn every_call_answers_in_every_shipped_language() {
    let day = Date::parse("2026-12-16").expect("a date");
    let time = Time::new(15, 4, 5, 0).expect("a time");
    let at = LocalDateTime::parse("2026-12-16T15:04:05").expect("a local date-time");
    for tag in SHIPPED.lines() {
        let lang = Language::parse(tag).expect("a language tag");
        for length in [ShowLength::Short, ShowLength::Long] {
            let shown = every_call(&IcuFormats, day, time, at, length, &lang);
            let neutral = every_call(&NeutralFormats, day, time, at, length, &lang);
            for (call, (text, fallback)) in shown.iter().zip(&neutral).enumerate() {
                assert!(!text.is_empty(), "{tag} {length:?}");
                // A time of a 24-hour language is rightly the neutral "15:04:05" (call 1).
                if call != 1 {
                    assert_ne!(text, fallback, "{tag} {length:?}: fallback");
                }
            }
        }
        assert!(matches!(
            IcuFormats.decimal_separator(&lang).mark(),
            '.' | ',' | '\u{66b}'
        ));
    }
}
