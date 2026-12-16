# fs-lib-icu

Formatting of dates, times, numbers, names of months and weekdays, and plurals for FreeSynergy programs. Built with help from Claude (AI).

## Deutsch

Eine Bibliothek, die den Anschluss `Formats` von fs-types bedient: Sie setzt die Sprachdaten des Unicode-Projekts (CLDR) über die vorhandene Rust-Bibliothek ICU4X um. Beantwortet werden nur die unterstützten Sprachen (andere zeigen die neutrale Schreibweise); die mitgelieferten Daten umfassen derzeit noch alle Sprachen. Sie speichert nichts, liest keine Einstellungen und enthält keine eigenen Texte (die Wörter von FreeSynergy selbst bleiben Textobjekte). Arbeitsstand, nur wenig getestet: Zeitpunkte mit Zeitzone und Dauern werden noch nicht formatiert.

## English

A library that serves the `Formats` port of fs-types: it maps the Unicode locale data (CLDR) through the existing Rust crate ICU4X. Only the supported languages are answered (others get the neutral form); the compiled data still covers all languages. It stores nothing, reads no settings and holds no texts of its own (FreeSynergy's own words stay text objects). Working version, only lightly tested: instants with offset and durations are not formatted yet.

## For developers

- One adapter crate; the foreign crate is `icu` (ICU4X) and none of its types is in the interface.
- It implements `Formats` of fs-kernel-types; `ShowHow` carries it to every value that shows itself.
- Licence: MIT OR Apache-2.0.
