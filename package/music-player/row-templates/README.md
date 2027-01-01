# row-templates

Shared row template parser,
evaluator,
mistake sentences,
typing help,
parsed-template cache and measure text for the desktop and Android music players.

The desktop music player used to keep its template parser,
evaluator and plain mistake sentences in `package/music-player/desktop-app`.
This crate is now the single owner of that behavior.
The desktop app depends on it by path.
The crate knows neither Slint nor Android;
Android calls it through JNI in `package/music-player/android-app/rust/src/template_jni.rs`,
and its Kotlin copy is gone.

Status:
unapproved and non-final.
The crate holds the template engine moved out of the desktop app so both apps can share it;
checks and measurements live in the round's report.

## Public surface

- `template_model`:
  the field list,
  the two templates and their defaults,
  the function table,
  track value sources,
  mistakes and results.
- `template_format`:
  JavaScript number and duration text,
  `tf` formatting and code-point cuts.
- `template_tokens` and `template_parse`:
  token offsets in UTF-16 units and the formula trees and template parts.
- `template_eval`:
  `evaluate_template` and `evaluate_parsed_template` show a template's text or refuse it with its mistakes,
  and `template_mistakes` keeps parse mistakes while evaluating every formula that parsed.
- `template_plain`:
  `plain_lines` tells every mistake of a formula that parsed,
  one sentence for a broken formula's parser cascade,
  and `plain_sentence` turns one recorded mistake into its editor sentence.
- `template_help`:
  the innermost call and argument under a caret.
- `parsed_template_cache`:
  `parsed_for` shares the parsed form of a template text from a bounded least-recently-used cache of 16 texts,
  and `parse_count` reports cache misses.
- `track_measure`:
  `TrackMeasure`,
  `format_peak_dbtp`,
  `exact_peak_text` and `fields_with_measure` turn a measure into the peak text and template fields.

## Sample tracks

`template_fixtures` holds the analysed,
waiting,
bare and playing tracks and the editor's two-track library.
The crate's tests and the desktop tests build their expected rows from it.

## Tasks

The committed [`BUILD`](BUILD) file defines this package's tasks.
Run one with `pants --no-pantsd export-codegen //package/music-player/row-templates:<task>`.
