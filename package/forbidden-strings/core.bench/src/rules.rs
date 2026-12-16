//! Loads the real forbidden-strings ruleset and ports each rule for both engines.
//!
//! What:
//!  reads the scanner's embedded baseline constant and the shared appendix,
//! extracts the `/PATTERN/FLAGS` regex rules,
//!  and ports each into an `(ours, bare)` pair.
//!  Why:
//!  a realistic benchmark must run the credential shapes the scanner actually ships,
//!  not toy patterns.

/// Imports the per-rule porter.
use crate::port::port;

/// What:
///      `use forbidden_strings::BUILTIN_RULES;` imports the scanner crate's exported baseline constant:
///  the betterleaks port plus set-algebra demonstrations,
///  embedded in that crate at compile time.
/// Why:
///       The bench replays the exact ruleset the scanner ships;
///  importing the constant replaces an `include_str!` with a fragile `../../../../` path into the repository root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BUILTIN_RULES } from '@monochromatic-dev/forbidden-strings';
/// ```
use forbidden_strings::BUILTIN_RULES;

/// The shared appendix of shortcode-label rules.
const APPEND: &str = include_str!("../../../../forbidden-strings.append.txt");

/// Loads every regex rule,
///  ported into `(ours, bare)` pairs.
///
/// What:
///  walks both rule sources,
///  keeps the `/.../` regex lines,
///  and ports each.
/// Why:
///  the caller compile-filters these to the subset both engines accept.
pub fn load_rules() -> Vec<(String, String)> {
    let mut pairs = Vec::new();
    for source in [BUILTIN_RULES, APPEND] {
        for line in source.lines() {
            let trimmed = line.trim();
            if let Some(inner) = extract_pattern(trimmed) {
                pairs.push(port(inner));
            }
        }
    }
    return pairs;
}

/// Extracts the pattern body of a `/PATTERN/FLAGS` rule line.
///
/// What:
///  mirrors the scanner's loader (`package/forbidden-strings/cli/src/rule/frx/format.rs`,
///  `significant_line_rule`):
///  a line of two or more bytes starting with `/` whose last `/` leaves a trailing run of ASCII
///  letters is a regex rule,
///  its body sits between the opening `/` and that last `/`,
///  and only the no-op `m`/`x` flags may appear there;
///  anything else is `None`.
///  Why:
///  an unescaped `/` inside a URL or scheme (`https://`,
///  `mongodb+srv://`) is part of the pattern,
///  and ending at the first one truncated five shipped rules to a prefix.
fn extract_pattern(line: &str) -> Option<&str> {
    let b = line.as_bytes();
    if b.len() < 2 || b.first() != Some(&b'/') {
        return None;
    }
    let last = line.rfind('/')?;
    if last == 0 {
        return None;
    }
    let flags = &line[last + 1..];
    if !flags.chars().all(|c| return c.is_ascii_alphabetic()) {
        return None;
    }
    if flags.chars().any(|c| return c != 'm' && c != 'x') {
        return None;
    }
    return Some(&line[1..last]);
}

/// Unit tests for the throughput bench's rule-line extractor.
#[cfg(test)]
#[path = "rules_tests.rs"]
mod tests;
