# Checklist: fs-lib-icu

What is left to complete this repo.

- [x] (2026-12-16) Wait for the `Formats` port, `ShowHow` and `Shown` in fs-types on a branch or sha, the list of shipped languages with the first call shapes, and the conformance kit path (asked of C3).
- [ ] (first slice done on branch unreviewed/icu-adapter-r4: date, time, local date-time, month and weekday names, decimal separator, plurals; tests green against fs-kernel-types 0.1.16) Adapter crate `fs-icu` over the existing crate `icu` (ICU4X), compiled data for the shipped languages only; the standard kind behind `Formats`. Date short and long, time, month and weekday names, decimal separator, plurals.
- [x] (2026-12-16) Every call of the adapter answers for every shipped language (own test; the fs-types kit checks `Shows` values with its own recording formats, not an adapter).
- [ ] Release as a library package (CI-built, Windows included).
- [ ] Compiled data for ONLY the shipped languages (the languages of the text objects): today `icu` brings the data of all locales (default `compiled_data`); build baked data with the ICU4X data generator for exactly that set, gated like data/shows.toml; the known-language check must then compare the script too (zh-Hant counts as known through `zh` today).
- [ ] `date_time` (an instant with its offset) and `duration` still answer the port's canonical default; add them (duration needs unit words: ICU4X experimental duration formatter; the parts of `Duration` are readable since types 0.1.17).
- [ ] The reader's overrides (12/24 h, first weekday, date order) from the settings profile `look.format`: through the `ShowHow` once C3 says how they arrive.
- [x] (2026-12-16) fs-kernel-types dependency is the served 0.1.16 (registry), no git rev.
- [ ] A formatter is built on every call: cache per language and length before a table uses the adapter.
- [ ] 21.12. Cache formatters per language and length · A formatter is built on every call; cache per language and length before a table uses the adapter
- [ ] 21.12. Calendar crate on Windows and size not checked · The calendar crate's Windows build and compiled data size are not tested; transitive licences not checked
- [ ] 21.12. Compiled data for shipped languages only · The ICU4X library brings data for all locales; build baked data only for the shipped languages, gated like the shows data file; the known-language check must compare the script too
- [ ] 21.12. Drop languages data file · the ICU library must drop its data/languages.txt file; a note about the Chinese Traditional locale for the baked-data card
- [ ] 21.12. ICU library · landed (7020db9, then 50a458b2); open: baked-in data including the script for the Chinese traditional variant, date and duration after types 0.1.17, cache card, library release, nit in the cargo file comment
- [ ] 21.12. Instant with offset and duration formatting · The date-time and duration formatting still answer the port's default; add them (duration needs unit words)
- [ ] 21.12. Locale date display through the message format · Display of dates by locale through the message format date function, toward the ICU4X provider with lean data (a blob per language as data package, provider from outside, fallback compact raw display), not own patterns; a check file (lean ICU check) is running. (started)
- [ ] 21.12. Release as a CI-built library package · Not a package yet; no tag
- [ ] 21.12. Rest of the calendar words after landing · (a) review cards: time-axis width measured once for the whole axis, special case said equals key, module header, test regions de-AT and en-GB, host rule full locale to language in IcuDateNames, generic Filled, duplicate line in names_source.rs, replace the meta crate icu, report blob size per language; (b) rework the rust-mf2 copy block (only exporter fallback hint); (c) is fs.shell.week-start missing in fs-forms-store tables.rs?; (d) DrawCtx clock and today as its own wave; (e) dark timeline picture: bar titles dark on dark; (f) the build helper uses systemd-run --user and needs the real XDG_RUNTIME_DIR
