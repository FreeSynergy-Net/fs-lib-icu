//! What `IcuFormats` answers for a few languages, and the kit of fs-types through a `Shows` value.

use std::sync::Arc;

use fs_icu::IcuFormats;
use fs_kernel_types::shows::{Formats, PluralCategory, ShowHow, ShowLength};
use fs_kernel_types::{BasicValue, Date, Language, Time};

fn lang(tag: &str) -> Language {
    Language::parse(tag).expect("a language tag")
}

fn day() -> Date {
    Date::parse("2026-12-16").expect("a date")
}

#[test]
fn german_long_date_has_the_month_word() {
    let text = IcuFormats.date(&day(), ShowLength::Long, &lang("de"));
    assert!(text.as_str().contains("Dezember"), "{text}");
    assert!(text.as_str().contains("2026"), "{text}");
}

#[test]
fn month_and_weekday_names_follow_the_language() {
    assert_eq!(
        IcuFormats
            .month_name(&day(), ShowLength::Long, &lang("en"))
            .as_str(),
        "December"
    );
    assert_eq!(
        IcuFormats
            .month_name(&day(), ShowLength::Long, &lang("de"))
            .as_str(),
        "Dezember"
    );
    assert_eq!(
        IcuFormats
            .weekday_name(&day(), ShowLength::Long, &lang("de"))
            .as_str(),
        "Mittwoch"
    );
}

#[test]
fn decimal_separator_follows_the_language() {
    assert_eq!(IcuFormats.decimal_separator(&lang("en")).mark(), '.');
    assert_eq!(IcuFormats.decimal_separator(&lang("de")).mark(), ',');
}

#[test]
fn plural_classes() {
    assert_eq!(
        IcuFormats.plural_category(1, &lang("en")),
        PluralCategory::One
    );
    assert_eq!(
        IcuFormats.plural_category(2, &lang("en")),
        PluralCategory::Other
    );
    assert_eq!(
        IcuFormats.plural_category(2, &lang("ru")),
        PluralCategory::Few
    );
    assert_eq!(
        IcuFormats.plural_category(5, &lang("ru")),
        PluralCategory::Many
    );
}

#[test]
fn time_is_not_the_canonical_text() {
    let t = Time::new(15, 4, 5, 0).expect("a time");
    let text = IcuFormats.time(&t, ShowLength::Short, &lang("en"));
    assert_ne!(text.as_str(), t.canonical());
    assert!(text.as_str().contains("04"), "{text}");
}

#[test]
fn a_value_shows_through_the_adapter() {
    use fs_kernel_types::shows::Shows;
    let how = ShowHow::new(lang("de"), ShowLength::Long, Arc::new(IcuFormats));
    let shown = day().show(&how);
    assert!(shown.text().as_str().contains("Dezember"));
    assert_eq!(shown.machine().as_str(), "2026-12-16");
}
