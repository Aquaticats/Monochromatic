//! What:
//!  Support modules that replay the remaining program dependency line cases
//!  through both round eleven and round thirteen.
//! Why:
//!  Each case materializes one committed fixture tree and compares both
//!  captured readings,
//!  so the two lines that read one manifest cannot disagree unnoticed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(await readBothLines(root)).toEqual(expected);
//! ```

/// The fixture materializer reused from the split program dependencies corpus.
/// What:
///  The committed corpus materializer copies a base tree with its overlay and
///  recorded removals and modes into a disposable folder.
/// Why:
///  Reusing it runs both rounds on the exact trees the TypeScript capture used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // materializeCase(name)
/// ```
#[path = "../split_program_dependencies_support/split_program_dependencies_fixture_tree.rs"]
pub mod split_program_dependencies_fixture_tree;

/// The outcome normalization reused from the split program dependencies
/// corpus.
/// What:
///  The corpus normalization replaces the disposable root and parser detail
///  with the captured placeholders.
/// Why:
///  Both rounds' readings compare against the same captured envelopes the
///  earlier runner used for round thirteen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // normalizeValue(actual, root)
/// ```
#[path = "../split_program_dependencies_support/split_program_dependencies_normalization.rs"]
pub mod split_program_dependencies_normalization;

/// The outcome envelopes for round thirteen and round eleven.
pub mod remaining_program_lines_outcomes;

/// The runner that invokes both rounds and compares both captured readings.
pub mod remaining_program_lines_runner;

/// The named tests covering each listed TypeScript case and loop iteration.
pub mod remaining_program_lines_cases;
