# fs-lib-icu

Formatting of dates, times, numbers, names of months and weekdays, and plurals for FreeSynergy programs. Built with help from Claude (AI).

## Deutsch

Eine Bibliothek, die den Anschluss `Formats` von fs-types bedient: Sie setzt die Sprachdaten des Unicode-Projekts (CLDR) über die vorhandene Rust-Bibliothek ICU4X um. Mitgeliefert werden nur die Daten der unterstützten Sprachen. Sie speichert nichts, liest keine Einstellungen und enthält keine eigenen Texte (die Wörter von FreeSynergy selbst bleiben Textobjekte). Noch nicht gebaut.

## English

A library that serves the `Formats` port of fs-types: it maps the Unicode locale data (CLDR) through the existing Rust crate ICU4X. Compiled data is shipped only for the supported languages. It stores nothing, reads no settings and holds no texts of its own (FreeSynergy's own words stay text objects). Not built yet.

## For developers

- One adapter crate; the foreign crate is `icu` (ICU4X) and none of its types is in the interface.
- It waits for the `Formats` / `ShowHow` / `Shown` types of fs-types and the conformance kit (owner: C3). No body before they are on a branch.
- Licence: MIT OR Apache-2.0.
