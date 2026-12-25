//! Redacted load-error type for the forbidden-regex rule compiler.
//!
//! Every variant is safe to print on stdout or stderr:
//!  it carries an opaque rule index (the rule's 0-based position in the compiled set,
//!  never a source line number) and the engine's own static reason,
//!  but never the rule text.
//!  This is the load-path half of the README's leak-safety guarantee (#217):
//!  a sensitive rule body may live in a CI secret without its bytes reaching CI logs.

/// Imports the formatter pieces for the redacted `Display` rendering.
use std::fmt;

/// Imports the engine's compile-time error,
///  surfaced as the static reason.
use forbidden_regex::CompileError;

/// A rule-load failure with everything the rule text redacted out.
///
/// The compiler fails closed on the first offending rule and reports only its
/// opaque index plus a reason that echoes no pattern bytes.
///  `Debug` is derived
/// because no variant holds rule text,
///  so the derived form is leak-safe too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LoadError {
    /// The source held no non-blank,
    ///  non-comment rule line.
    NoRules,
    /// A regex rule carried a flag letter other than the `m`/`x` no-ops.
    UnsupportedFlag {
        /// Opaque 0-based index of the offending rule in the compiled set.
        index: usize,
        /// First flag letter outside `{m, x}`;
        ///  a config letter,
        ///  never rule text.
        flag: char,
    },
    /// The engine rejected a rule at compile time (bad dialect,
    ///  empty-matchable,
    /// oversized repetition,
    ///  state-cap blowup).
    Compile {
        /// Opaque 0-based index of the offending rule in the compiled set.
        index: usize,
        /// Engine's static reason;
        ///  its `Display` echoes no pattern bytes.
        reason: CompileError,
    },
    /// A precompiled serialized `RegexSet` blob failed to decode or validate.
    Precompiled {
        /// Engine's static reason;
        ///  a codec/validation message,
        ///  never rule text.
        reason: CompileError,
    },
    /// A tail-format line's trimmed form led with `==>` without being exactly a strict `==> name <==` header,
    ///  so it is a near-header,
    ///  never absorbed silently into a section body;
    ///  genuine arrow-leading content uses the `[=]=> ` reshape in regex bodies.
    NearHeader {
        /// 1-based source line of the malformed header;
        ///  carries no name text.
        line: usize,
    },
    /// A tail-format file carried significant content before its first section header,
    ///  which the format forbids so no rule can escape a section.
    PreHeaderContent {
        /// 1-based source line of the offending pre-header content.
        line: usize,
    },
    /// A tail-format section header opened a body with no significant rule line,
    /// which is fail-closed rather than a silently dropped section.
    EmptySection {
        /// 1-based source line of the empty section's header.
        line: usize,
    },
    /// Two tail-format sections declared the same name,
    ///  which collides the rule identities the format exists to keep unique across the loaded input.
    DuplicateName {
        /// 1-based source line where the name was first declared.
        first_line: usize,
        /// 1-based source line of the colliding redeclaration.
        line: usize,
    },
    /// What:
    ///     A tail-format section whose body of several significant lines holds a `/PATTERN/FLAGS` line.
    ///     The body would be joined into one verbatim pattern.
    /// Why:
    ///     Such a body is a rule appended without a header of its own,
    ///     and the joined pattern switches both it and the rule above it off.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type SharedSectionPatternLine = { headerLine: number; line: number };
    /// ```
    SharedSectionPatternLine {
        /// 1-based source line of the header of the section.
        header_line: usize,
        /// 1-based source line of the first `/PATTERN/FLAGS` line in the body;
        ///  carries no rule text.
        line: usize,
    },
    /// What:
    ///     A tail-format section whose body holds several significant lines,
    ///     every one of them plain text with no character that means something to the engine.
    /// Why:
    ///     Such a body is words appended under one header,
    ///     which would be joined into one long word that nobody wrote.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type PlainTextLines = { headerLine: number; line: number };
    /// ```
    PlainTextLines {
        /// 1-based source line of the header of the section.
        header_line: usize,
        /// 1-based source line of the second significant line,
        ///  the first that was joined to another;
        ///  carries no rule text.
        line: usize,
    },
    /// What:
    ///     A one-line `/PATTERN/` holding a raw tab that no escape,
    ///     character class or set operator accounts for.
    /// Why:
    ///     The always verbose engine skips it,
    ///     as it skips a space.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type PlainTab = { line: number };
    /// ```
    PlainTab {
        /// 1-based source line of the pattern;
        ///  carries no rule text.
        line: usize,
    },
    /// What:
    ///     A line that opens a `/PATTERN/` and carries a `#` comment after the closing slash.
    /// Why:
    ///     With text after its last slash the line is read as a literal,
    ///     so the pattern never runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type CommentAfterPattern = { line: number };
    /// ```
    CommentAfterPattern {
        /// 1-based source line of the pattern;
        ///  carries no rule text.
        line: usize,
    },
    /// What:
    ///     A one-line `/PATTERN/` holding a space that no escape,
    ///     character class or set operator accounts for.
    /// Why:
    ///     The engine is always verbose,
    ///     so it skips the space and the rule matches something other than what was written.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type PlainSpace = { line: number };
    /// ```
    PlainSpace {
        /// 1-based source line of the pattern;
        ///  carries no rule text.
        line: usize,
    },
}

/// Renders a `LoadError` as a redacted,
///  user-facing diagnostic.
impl fmt::Display for LoadError {
    /// Writes a one-line reason that never contains rule text.
    fn fmt(
        &self,
        f: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        // Branch per variant; each interpolates only an opaque index, a config
        // flag letter, or the engine's own static reason.
        match self {
            LoadError::NoRules => return write!(f, "no rules loaded"),
            LoadError::UnsupportedFlag {
                index,
                flag,
            } => {
                return write!(
                    f,
                    "rule {index}: unsupported flag '{flag}'; only 'm' and 'x' are accepted as no-ops",
                );
            }
            LoadError::Compile {
                index,
                reason,
            } => return write!(f, "rule {index}: {reason}"),
            LoadError::Precompiled {
                reason,
            } => return write!(f, "precompiled ruleset failed to load: {reason}"),
            LoadError::NearHeader {
                line,
            } => {
                return write!(
                    f,
                    "line {line}: line starts with '==>' but is not a strict '==> name <==' section header; reshape genuine content as '[=]=>'",
                );
            }
            LoadError::PreHeaderContent {
                line,
            } => return write!(f, "line {line}: content before the first section header"),
            LoadError::EmptySection {
                line,
            } => return write!(f, "line {line}: section header has no rule body"),
            LoadError::DuplicateName {
                first_line,
                line,
            } => {
                return write!(
                    f,
                    "line {line}: duplicate section name first declared at line {first_line}",
                );
            }
            LoadError::SharedSectionPatternLine {
                header_line,
                line,
            } => {
                return write!(
                    f,
                    "line {line}: a '/PATTERN/FLAGS' line is not alone in the section opened at line {header_line}, so the whole body would be one pattern; give each rule its own '==> name <==' header, or, inside a pattern of several lines, write a leading '/' as '[/]'",
                );
            }
            LoadError::PlainTextLines {
                header_line,
                line,
            } => {
                return write!(
                    f,
                    "line {line}: the section opened at line {header_line} holds several lines of plain text, so they would all be one word; give each rule its own '==> name <==' header, or, for one long literal over two lines, write a part of it in a '(?:...)' group",
                );
            }
            LoadError::PlainTab {
                line,
            } => {
                return write!(
                    f,
                    "line {line}: a raw tab in a '/PATTERN/' is skipped, because the engine is always verbose; write '\\t' to match a tab, or remove it",
                );
            }
            LoadError::CommentAfterPattern {
                line,
            } => {
                return write!(
                    f,
                    "line {line}: a comment after the closing '/' makes the whole line a literal, so the pattern never runs; put the comment on a line of its own",
                );
            }
            LoadError::PlainSpace {
                line,
            } => {
                return write!(
                    f,
                    "line {line}: a plain space in a '/PATTERN/' is skipped, because the engine is always verbose; write '[ ]' or '\\ ' to match a space, or remove it",
                );
            }
        }
    }
}

/// Lets `LoadError` participate in the standard error ecosystem.
impl std::error::Error for LoadError {}

/// Registers the redaction and rendering unit tests (sidecar,
///  lint-exempt).
#[cfg(test)]
#[path = "error_tests.rs"]
mod error_tests;
