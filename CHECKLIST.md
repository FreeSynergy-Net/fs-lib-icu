# Checklist: fs-lib-icu

What is left to complete this repo.

- [x] (2026-12-16) Wait for the `Formats` port, `ShowHow` and `Shown` in fs-types on a branch or sha, the list of shipped languages with the first call shapes, and the conformance kit path (asked of C3).
- [ ] (first slice done on branch unreviewed/icu-adapter-r4: date, time, local date-time, month and weekday names, decimal separator, plurals; tests green against fs-kernel-types 0.1.16) Adapter crate `fs-icu` over the existing crate `icu` (ICU4X), compiled data for the shipped languages only; the standard kind behind `Formats`. Date short and long, time, month and weekday names, decimal separator, plurals.
- [x] (2026-12-16) Every call of the adapter answers for every shipped language (own test; the fs-types kit checks `Shows` values with its own recording formats, not an adapter).
- [ ] Release as a library package (CI-built, Windows included).
- [ ] Compiled data for ONLY the shipped languages (the languages of the text objects): today `icu` brings the data of all locales (default `compiled_data`); build baked data with the ICU4X data generator for exactly that set, gated like data/shows.toml.
- [ ] `date_time` (an instant with its offset) and `duration` still answer the port's canonical default; add them (duration needs unit words: ICU4X experimental duration formatter, or accessors on `fs_types::Duration`, whose parts are private: ask C3).
- [ ] The reader's overrides (12/24 h, first weekday, date order) from the settings profile `look.format`: through the `ShowHow` once C3 says how they arrive.
- [x] (2026-12-16) fs-kernel-types dependency is the served 0.1.16 (registry), no git rev.
- [ ] The language list in `data/languages.txt` is a copy of `data/shows.toml` of fs-types (that file is not exported by the crate): read it from fs-types once it is served as data.
- [ ] A formatter is built on every call: cache per language and length before a table uses the adapter.
