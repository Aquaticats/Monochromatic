//! The row template language shared by the desktop and Android music players.
//!
//! What:
//! this crate parses a template text,
//! fills it from one song's fields and measures,
//! reports each mistake with its character place,
//! finds the help under a caret and caches parsed template texts.
//! It knows neither Slint nor Android,
//! so both apps reach the same parser,
//! evaluator and mistake sentences.
//! Why:
//! the desktop app and the Android app used to keep one copy each in Rust and Kotlin,
//! and a change to the template language had to be written twice;
//! one crate owns the behavior both apps use.

/// What:
/// `pub mod template_model;` declares fields,
/// functions,
/// defaults,
/// track fields and mistakes.
/// Why:
/// evaluation and help read the same table of functions and fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateModel from "./template_model";
/// ```
pub mod template_model;

/// What:
/// `pub mod template_format;` turns numbers and durations into and out of text.
/// Why:
/// `tf` and `tc` share one printing and parsing rule between both apps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateFormat from "./template_format";
/// ```
pub mod template_format;

/// What:
/// `pub mod template_tokens;` splits one formula's text into tokens.
/// Why:
/// the parser reports each mistake's exact place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateTokens from "./template_tokens";
/// ```
pub mod template_tokens;

/// What:
/// `pub mod template_parse;` builds formula trees and splits a template into text and formulas.
/// Why:
/// parsing is the reading half of the template language.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateParse from "./template_parse";
/// ```
pub mod template_parse;

/// What:
/// `pub mod template_plain;` writes the editor's mistake lines as plain sentences.
/// Why:
/// the parser and evaluator keep short notes,
/// and the editor shows a person what to fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templatePlain from "./template_plain";
/// ```
pub mod template_plain;

/// What:
/// `pub mod template_eval;` fills a template from one track's fields and collects its mistakes.
/// Why:
/// both apps show the same row text and refuse the same broken templates.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateEval from "./template_eval";
/// ```
pub mod template_eval;

/// What:
/// `pub mod template_help;` finds the call and argument under the caret.
/// Why:
/// the template editor shows the signature and argument help while a listener types.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as templateHelp from "./template_help";
/// ```
pub mod template_help;

/// What:
/// `pub mod parsed_template_cache;` keeps the parsed form of recently used template texts.
/// Why:
/// each visible row evaluates the same template text,
/// and parsing it once per distinct text avoids repeating that work.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as parsedTemplateCache from "./parsed_template_cache";
/// ```
pub mod parsed_template_cache;

/// What:
/// `pub mod track_measure;` formats a track's peak and fills length and peak fields.
/// Why:
/// `tf` and `mi(len)` read the measure through `TrackFields`,
/// and both apps format the same measured peak text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as trackMeasure from "./track_measure";
/// ```
pub mod track_measure;

/// What:
/// `pub mod template_fixtures;` declares the sample tracks shared by the crate and desktop tests.
/// Why:
/// the tests of both crates build the analysed,
/// waiting,
/// bare and playing tracks from one source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export * as testFixtures from "./template_fixtures";
/// ```
#[doc(hidden)]
pub mod template_fixtures;

/// What:
/// `mod speed_tests;` pulls in the growth tests from `template_speed_tests.rs`.
/// Why:
/// the crate's row filling and mistake sentences are timed at two input sizes in turns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // speed tests live in a sidecar file
/// ```
#[cfg(test)]
#[path = "template_speed_tests.rs"]
mod speed_tests;
