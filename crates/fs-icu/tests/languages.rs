//! Every call of the port answers for every shipped language.

use fs_icu::IcuFormats;
use fs_kernel_types::shows::{Formats, ShowLength};
use fs_kernel_types::{BasicValue, Date, Language, LocalDateTime, Time};

/// The set of `data/shows.toml` of fs-types (CHECKLIST: read it from there once it is served as data).
const SHIPPED: [&str; 14] = [
    "en", "de", "fr", "es", "it", "pt", "nl", "pl", "tr", "ru", "ar", "hi", "ja", "zh-Hans",
];

#[test]
fn every_call_answers_in_every_shipped_language() {
    let day = Date::parse("2026-12-16").expect("a date");
    let time = Time::new(15, 4, 5, 0).expect("a time");
    let at = LocalDateTime::parse("2026-12-16T15:04:05").expect("a local date-time");
    for tag in SHIPPED {
        let lang = Language::parse(tag).expect("a language tag");
        for length in [ShowLength::Short, ShowLength::Long] {
            let texts = [
                IcuFormats.date(&day, length, &lang),
                IcuFormats.time(&time, length, &lang),
                IcuFormats.local_date_time(&at, length, &lang),
                IcuFormats.month_name(&day, length, &lang),
                IcuFormats.weekday_name(&day, length, &lang),
            ];
            for text in texts {
                assert!(!text.as_str().is_empty(), "{tag} {length:?}");
                assert_ne!(text.as_str(), "2026-12-16", "{tag} {length:?}: fallback");
            }
        }
        assert!(matches!(
            IcuFormats.decimal_separator(&lang).mark(),
            '.' | ',' | '\u{66b}'
        ));
    }
}
