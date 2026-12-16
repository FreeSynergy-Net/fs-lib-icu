# Checklist: fs-lib-icu

What is left to complete this repo.

- [ ] Wait for the `Formats` port, `ShowHow` and `Shown` in fs-types on a branch or sha, the list of shipped languages with the first call shapes, and the conformance kit path (asked of C3).
- [ ] Adapter crate `fs-icu` over the existing crate `icu` (ICU4X), compiled data for the shipped languages only; the standard kind behind `Formats`. Date short and long, time, month and weekday names, decimal separator, plurals.
- [ ] Run the conformance kit of fs-types against the adapter (every call, every shipped language).
- [ ] Release as a library package (CI-built, Windows included).
