//! What:
//!  Dotted Git version comparison and replay-plumbing applicability.
//! Why:
//!  A scenario declares the oldest Git it needs and whether it requires `git merge-tree --merge-base`,
//!  so the skip matrix is a pure decision over the Git release under test.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { compareVersions, replayPlumbingSkip, REPLAY_PLUMBING_GIT } from './git-version-fixture.ts';
//! ```

/// Import JavaScript whitespace trimming and number spelling.
/// What:
///     `trim_javascript_whitespace` mirrors `String.prototype.trim`,
///     and `javascript_number_to_string` mirrors `String(Number(text))`.
/// Why:
///     Version parts are parsed with JavaScript `Number`,
///     whose empty text is zero and whose invalid text becomes `NaN`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim(); String(Number(part));
/// ```
use crate::seeded_random_number_text::{
    javascript_number_to_string,
    trim_javascript_whitespace,
};

/// What:
///  Oldest Git whose `git merge-tree` accepts `--merge-base`.
/// Why:
///  The replay plumbing scenarios are skipped above this bound and exercised below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const REPLAY_PLUMBING_GIT = '2.40.0';
/// ```
pub const REPLAY_PLUMBING_GIT: &str = "2.40.0";

/// What:
///  How a scenario depends on Git's replay plumbing.
/// Why:
///  A required dependency skips older Git,
///  an absent one runs only on older Git to prove degradation,
///  and an unused one runs everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReplayPlumbingDependency = 'absent' | 'required' | 'unused';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ReplayPlumbingDependency {
    /// The scenario proves degradation only before replay plumbing exists.
    Absent,
    /// The scenario requires replay plumbing and skips older Git.
    Required,
    /// The scenario never loses a landing race and runs on every Git.
    Unused,
}

/// What:
///  Why a replay-plumbing dependency does or does not fit a Git release.
/// Why:
///  TypeScript returns either a skip reason or a symbol meaning the scenario runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// string | typeof REPLAY_PLUMBING_FITS
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ReplayPlumbingSkip {
    /// The scenario fits the Git release and runs.
    Fits,
    /// The scenario is skipped with this exact detail sentence.
    Skip(
        /// The sentence the skip prints,
        /// owned so the skip outlives the check that decided it.
        String,
    ),
}

/// What:
///  Parse one version part as JavaScript `Number` does.
/// Why:
///  `compareVersions` maps each dotted part through `Number`,
///  and empties,
///  whitespace,
///  leading zeros and non-numeric text decide skip order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value = Number(part);
/// ```
pub(crate) fn javascript_number(text: &str) -> f64 {
    // What: Trim both ends with the exact whitespace set JavaScript uses.
    // Why: Number(' 2 ') is 2 while Number('2 x') is NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trimmed = text.trim();
    // ```
    let trimmed: &str = trim_javascript_whitespace(text);
    if trimmed.is_empty() {
        // What: Empty and blank text are zero in JavaScript.
        // Why: Number('') and Number(' ') both return 0.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return 0;
        // ```
        return 0.0;
    }
    // What: Recognize the exact infinity spellings before decimal parsing.
    // Why: Rust also accepts 'inf', which JavaScript Number rejects as NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (trimmed === 'Infinity' || trimmed === '+Infinity') return Infinity;
    // ```
    if trimmed == "Infinity" || trimmed == "+Infinity" {
        return f64::INFINITY;
    }
    if trimmed == "-Infinity" {
        return f64::NEG_INFINITY;
    }
    // What: Recognize unsigned hexadecimal, binary and octal prefixes.
    // Why: Number('0x10') is 16 while a sign before a prefix is NaN.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (/^0[xX][0-9a-fA-F]+$/.test(trimmed)) ...
    // ```
    if let Some(digits) = trimmed
        .strip_prefix("0x")
        .or_else(|| return trimmed.strip_prefix("0X"))
    {
        return prefixed_integer(digits, 16.0);
    }
    if let Some(digits) = trimmed
        .strip_prefix("0b")
        .or_else(|| return trimmed.strip_prefix("0B"))
    {
        return prefixed_integer(digits, 2.0);
    }
    if let Some(digits) = trimmed
        .strip_prefix("0o")
        .or_else(|| return trimmed.strip_prefix("0O"))
    {
        return prefixed_integer(digits, 8.0);
    }
    // What: Validate the JavaScript decimal grammar before Rust's own float parser.
    // Why: JavaScript rejects words and underscores that Rust may not parse alike.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!/^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/.test(trimmed)) return NaN;
    // ```
    if !is_decimal_spelling(trimmed) {
        return f64::NAN;
    }
    // What: Normalize a leading or trailing decimal point for Rust parsing.
    // Why: JavaScript accepts '.5' and '5.' while some parsers reject those spellings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const normalized = trimmed.startsWith('.') ? `0${trimmed}` : trimmed;
    // ```
    let mut normalized: String = String::from(trimmed);
    if normalized.starts_with('.') {
        normalized.insert(0, '0');
    }
    if normalized.ends_with('.') {
        normalized.push('0');
    }
    return normalized.parse::<f64>().unwrap_or(f64::NAN);
}

/// What:
///  Parse digits after a base prefix into a floating-point value.
/// Why:
///  JavaScript Number accepts 0x,
///  0b and 0o integer spellings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function prefixedInteger(digits, base) {
///   let value = 0;
///   for (const c of digits) { const d = parseInt(c, base); if (Number.isNaN(d)) return NaN; value = value * base + d; }
///   return value;
/// }
/// ```
fn prefixed_integer(
    digits: &str,
    base: f64,
) -> f64 {
    if digits.is_empty() {
        return f64::NAN;
    }
    let mut value: f64 = 0.0;
    for character in digits.chars() {
        let Some(digit) = character.to_digit(16) else {
            return f64::NAN;
        };
        if f64::from(digit) >= base {
            return f64::NAN;
        }
        value = value * base + f64::from(digit);
    }
    return value;
}

/// What:
///  Tell whether text matches JavaScript's decimal number spelling.
/// Why:
///  Decimal validation keeps Rust and JavaScript acceptance identical for version parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isDecimalSpelling(text) { return /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?$/.test(text); }
/// ```
fn is_decimal_spelling(text: &str) -> bool {
    let bytes: &[u8] = text.as_bytes();
    let mut index: usize = 0;
    if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
        index += 1;
    }
    let mut digits: usize = 0;
    while index < bytes.len() && bytes[index].is_ascii_digit() {
        index += 1;
        digits += 1;
    }
    if index < bytes.len() && bytes[index] == b'.' {
        index += 1;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
            digits += 1;
        }
    }
    if digits == 0 {
        return false;
    }
    if index < bytes.len() && (bytes[index] == b'e' || bytes[index] == b'E') {
        index += 1;
        if index < bytes.len() && (bytes[index] == b'+' || bytes[index] == b'-') {
            index += 1;
        }
        let exponent_start: usize = index;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        if index == exponent_start {
            return false;
        }
    }
    return index == bytes.len();
}

/// What:
///  Compare dotted Git versions the way the TypeScript helper does.
/// Why:
///  The first differing component decides the result,
///  and missing right-hand components count as zero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// compareVersions({ left, right }): number
/// ```
pub fn compare_versions(
    left: &str,
    right: &str,
) -> f64 {
    let left_parts: Vec<f64> = left.split('.').map(javascript_number).collect();
    let right_parts: Vec<f64> = right.split('.').map(javascript_number).collect();
    let mut difference: f64 = 0.0;
    for (index, part) in left_parts.iter().enumerate() {
        if difference == 0.0 {
            let other: f64 = right_parts.get(index).copied().unwrap_or(0.0);
            difference = *part - other;
        }
    }
    return difference;
}

/// What:
///  Decide whether a replay-plumbing dependency skips a Git release.
/// Why:
///  The runner checks the skip reason before creating any repository or service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// replayPlumbingSkip({ replayPlumbing, gitVersion }): string | typeof REPLAY_PLUMBING_FITS
/// ```
pub fn replay_plumbing_skip(
    replay_plumbing: ReplayPlumbingDependency,
    git_version: &str,
) -> ReplayPlumbingSkip {
    let available: bool = compare_versions(git_version, REPLAY_PLUMBING_GIT) >= 0.0;
    if replay_plumbing == ReplayPlumbingDependency::Required && !available {
        return ReplayPlumbingSkip::Skip(format!(
            "requires replay plumbing (Git {REPLAY_PLUMBING_GIT})"
        ));
    }
    if replay_plumbing == ReplayPlumbingDependency::Absent && available {
        return ReplayPlumbingSkip::Skip(format!(
            "proves degradation only before Git {REPLAY_PLUMBING_GIT}"
        ));
    }
    return ReplayPlumbingSkip::Fits;
}

/// What:
///  Format a comparison result for captured-fixture comparison.
/// Why:
///  The fixture stores JavaScript `String(number)`,
///  including `NaN`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(compareVersions({ left, right }))
/// ```
pub fn comparison_text(
    left: &str,
    right: &str,
) -> String {
    return javascript_number_to_string(compare_versions(left, right));
}

/// What:
///  Unit controls for version comparison and replay-plumbing skip rules.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_catalog_git_version_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_catalog_git_version_tests.rs"]
mod tests;
