//! Autodetects the rule-file format and parses it into engine-ready patterns.
//!
//! A leading UTF-8 BOM is stripped once.
//!  The first significant line (after blank
//! and `#`-comment lines) then selects the format:
//!  a strict `==> name <==` header routes the whole file through the tail-format parser in the sibling `sections`
//! module,
//!  and any other shape routes the whole file through the legacy line-based path here,
//!  which parses byte-for-byte as before.
//!  One file never mixes formats.
//!
//! The legacy path treats a blank or `#`-comment line as a skip,
//!  a `/PATTERN/FLAGS` line whose trailing run is all ASCII letters as a regex rule (with `m`/`x`
//! accepted as no-ops and any other flag letter,
//!  uppercase included,
//!  a hard fail-closed error),
//!  and every other non-blank line as a bare literal escaped into the verbose dialect,
//!  short ones gated behind word boundaries.
//!  That single-line classification is shared with a one-significant-line tail-format section,
//!  so both keep the incumbent two forms.

/// Imports the redacted load-error type reported on a bad flag or empty source.
use super::error::LoadError;

/// Imports the literal-to-dialect compiler (escaping plus short-literal boundary gating) for bare literal lines.
use super::escape::literal_pattern;

/// What:
///     `has_skipped_space` answers whether a pattern holds a space the engine would skip.
///     It lives in the sibling file of its parent module,
///     which `super::` reaches.
/// Why:
///     A one-line `/PATTERN/` with such a space is refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hasSkippedSpace } from './space_the_engine_skips.ts';
/// ```
use super::space_the_engine_skips::has_skipped_space;

/// Imports the tail-format detector,
///  parser,
///  and the shared parsed-rule type.
use super::sections::{
    ParsedRule,
    detect_tail_format,
    parse_sections,
};

/// The UTF-8 byte-order-mark code point,
///  stripped from the start of a source.
const BOM: char = '\u{FEFF}';

/// Strips a leading UTF-8 BOM,
///  returning the remaining source unchanged.
fn strip_bom(text: &str) -> &str {
    return text.strip_prefix(BOM).unwrap_or(text);
}

/// Strips a leading UTF-8 BOM so a caller joining several sources can strip each one before the join.
pub(crate) fn strip_source_bom(text: &str) -> &str {
    return strip_bom(text);
}

/// The format a rule source is read in,
/// decided exactly as [`parse_rules`] decides it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SourceFormat {
    /// No significant line:
    /// blank lines and comments only.
    Empty,
    /// The first significant line is a strict `==> name <==` header.
    Tail,
    /// Any other first significant line.
    Legacy,
}

/// Decides the format of one source after stripping its BOM.
///
/// Joining sources of different formats would reinterpret the later source's lines
/// (a legacy line after a tail section becomes part of that section's body),
///  so callers compare the formats before joining.
pub(crate) fn source_format(text: &str) -> SourceFormat {
    let stripped: &str = strip_bom(text);
    if detect_tail_format(stripped) {
        return SourceFormat::Tail;
    }
    if stripped.lines().any(is_significant) {
        return SourceFormat::Legacy;
    }
    return SourceFormat::Empty;
}

/// Reports whether a line contributes a rule:
///  non-blank and not a `#`-comment.
///
/// Shared by the legacy line scan,
///  tail-format autodetection,
///  and tail-format body significance counting,
///  so every layer agrees on which lines are meaningful.
///  The test trims first,
///  so an indented `#` line counts as a comment too,
///  matching the engine's always-verbose comment handling.
pub(super) fn is_significant(line: &str) -> bool {
    let trimmed = line.trim();
    return !trimmed.is_empty() && !trimmed.starts_with('#');
}

/// Whether a flag letter is outside the two the loader supports (`m` and `x`).
fn is_unsupported_flag(flag: &char) -> bool {
    return *flag != 'm' && *flag != 'x';
}

/// Whether a character can belong to a flags slot.
///
/// The flags slot is a trailing run of ASCII letters;
/// lowercase `m` and `x`
/// are accepted no-ops and every other letter is refused by [`first_bad_flag`].
fn is_flag_letter(flag: char) -> bool {
    return flag.is_ascii_alphabetic();
}

/// Reports the first flag letter outside the `{m, x}` no-op set,
///  if any.
///
/// `m` (multiline) and `x` (verbose) are always on in the engine,
///  so they are dropped as no-ops.
///  Any other letter would change match semantics if silently dropped (an `i` or `s`),
///  so the caller fails the load closed on it.
fn first_bad_flag(flags: &str) -> Option<char> {
    return flags.chars().find(is_unsupported_flag);
}

/// What:
///     The pattern and the flag letters of a line of the `/PATTERN/FLAGS` shape,
///     or `None` for a line of any other shape.
///     `Option<(&str, &str)>` is "a pair of borrowed texts,
///     or nothing";
///     both point into `line`,
///     so nothing is copied.
/// Why:
///     The one-line classifier and the check of a body of several lines
///     must mean the same lines by this shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function slashedLineParts(line: string): [pattern: string, flags: string] | undefined
/// ```
pub(super) fn slashed_line_parts(line: &str) -> Option<(&str, &str)> {
    // What:     `strip_prefix('/')` gives the text after a leading slash, or `None` without one.
    //           The `?` after it returns that `None` from this function at once.
    // Why:      A line that does not open with a slash is a literal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!trimmed.startsWith('/')) return undefined;
    // const rest = trimmed.slice(1);
    // ```
    let rest: &str = line.trim().strip_prefix('/')?;
    // What:     `rsplit_once('/')` cuts at the last slash; `?` returns `None` when there is none.
    // Why:      The first and the last slash delimit the pattern.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const last = rest.lastIndexOf('/');
    // if (last < 0) return undefined;
    // const pattern = rest.slice(0, last);
    // const flags = rest.slice(last + 1);
    // ```
    let (pattern, flags) = rest.rsplit_once('/')?;
    // A trailing run of ASCII letters is a flags slot; a non-letter trailer
    // keeps the line a literal that merely happens to contain slashes.
    if !flags.chars().all(is_flag_letter) {
        return None;
    }
    // `Some(...)` is the "there is one" variant of `Option`
    return Some((pattern, flags));
}

/// One classified significant rule preserving exact-literal identity before escaping.
pub(super) struct SignificantRule {
    /// Engine-ready pattern used by restricted-regex compiler.
    pub(super) pattern: String,
    /// Original exact literal bytes,
    ///  absent for explicit regex syntax.
    pub(super) literal: Option<Vec<u8>>,
}

/// Compiles one significant line into its engine pattern by the incumbent two forms.
///
/// A regex line is one of the `/PATTERN/FLAGS` shape (see [`slashed_line_parts`]);
///  its `m`/`x` flags drop as no-ops and any other flag letter,
///  uppercase included,
///  fails closed with a redacted error at `index`,
///  and a space the engine would skip fails closed naming `line_number`,
///  the 1-based source line.
///  Any other shape,
///  including a slashed line whose trailing run is not all ASCII letters,
///  is a bare literal escaped into the verbose dialect and short-literal boundary-gated.
///  The caller guarantees `line` is significant,
///  so there is no skip case here.
pub(super) fn significant_line_rule(
    line: &str,
    index: usize,
    line_number: usize,
) -> Result<SignificantRule, LoadError> {
    // What:     `if let Some(...)` runs the block only for a line that has the shape, naming its two parts.
    // Why:      Only such a line has flags and a pattern to check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = slashedLineParts(line);
    // if (parts !== undefined) {
    //   const [pattern, flags] = parts;
    // ```
    if let Some((pattern, flags)) = slashed_line_parts(line) {
        if let Some(flag) = first_bad_flag(flags) {
            return Err(LoadError::UnsupportedFlag {
                index,
                flag,
            });
        }
        if has_skipped_space(pattern) {
            // `Err(...)` is the failure variant of `Result`, carrying only the line number
            return Err(LoadError::PlainSpace {
                line: line_number,
            });
        }
        return Ok(SignificantRule {
            pattern: pattern.to_string(),
            literal: None,
        });
    }
    let trimmed = line.trim();
    return Ok(SignificantRule {
        pattern: literal_pattern(trimmed),
        literal: Some(trimmed.as_bytes().to_vec()),
    });
}

/// Projects classified significant rule to engine-ready pattern for format tests.
#[cfg(test)]
pub(super) fn significant_line_pattern(
    line: &str,
    index: usize,
) -> Result<String, LoadError> {
    return significant_line_rule(line, index, 1).map(|rule| return rule.pattern);
}

/// Parses a legacy line-based source into unnamed,
///  engine-ready rules.
///
/// Each significant line is classified by the two-form rule,
///  its 0-based position among the kept rules becoming the opaque index a bad flag reports.
///  Returns `NoRules` when no rule line survives,
///  and carries `None` as every rule's name
/// because the legacy format has no section identity.
fn parse_legacy(text: &str) -> Result<Vec<ParsedRule>, LoadError> {
    let mut rules: Vec<ParsedRule> = Vec::new();
    // `.enumerate()` pairs each line with its 0-based position in the source
    for (offset, line) in text.lines().enumerate() {
        if !is_significant(line) {
            continue;
        }
        let classified = significant_line_rule(line, rules.len(), offset + 1)?;
        rules.push(ParsedRule {
            name: None,
            pattern: classified.pattern,
            literal: classified.literal,
        });
    }
    if rules.is_empty() {
        return Err(LoadError::NoRules);
    }
    return Ok(rules);
}

/// Parses a rule source into named,
///  engine-ready rules,
///  autodetecting the format.
///
/// Strips a leading BOM,
///  then routes on the first significant line:
///  a strict header parses the whole file as tail-format sections (every rule named),
///  otherwise the whole file parses as the legacy line-based format unchanged (every rule unnamed).
/// The names drive finding identity (`rule=<name>`);
///  the patterns feed the engine.
/// Every error is redacted,
///  carrying only an opaque index or a source line number,
/// never rule text.
pub(super) fn parse_rules(text: &str) -> Result<Vec<ParsedRule>, LoadError> {
    let stripped = strip_bom(text);
    if detect_tail_format(stripped) {
        return parse_sections(stripped);
    }
    return parse_legacy(stripped);
}

/// Parses a rule source into the engine-ready pattern list,
///  dropping rule names.
///
/// A projection over [`parse_rules`] for the format and compile tests,
///  which assert against the bare `Vec<String>` pattern shape;
///  production callers all need the names,
///  so this exists only in test builds.
#[cfg(test)]
pub(super) fn parse_patterns(text: &str) -> Result<Vec<String>, LoadError> {
    let rules = parse_rules(text)?;
    return Ok(rules.into_iter().map(|rule| return rule.pattern).collect());
}

/// Registers the format,
///  flags-policy,
///  and BOM-strip tests (sidecar,
///  lint-exempt).
#[cfg(test)]
#[path = "format_tests.rs"]
mod format_tests;
