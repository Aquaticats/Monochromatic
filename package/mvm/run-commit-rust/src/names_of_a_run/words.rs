//! What:
//!     Folds text into lowercase ASCII words,
//!     cuts words at a word boundary,
//!     and normalises a caller's `--prefix`.
//! Why:
//!     Every name in this folder is built from these words,
//!     cut to a budget.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/backend/run-commit/run-commit-name-words.ts
//! ```

/// Import NFD decomposition so accents fold to their plain ASCII letter.
use unicode_normalization::UnicodeNormalization;

/// What:
///     `const HYPHEN: u16 = 0x2D;` is the hyphen as one UTF-16 unit.
/// Why:
///     Names are cut where JavaScript counts them,
///     in UTF-16 units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HYPHEN = '-'.charCodeAt(0);
/// ```
const HYPHEN: u16 = 0x2D;

/// Lowest combining mark left after NFD decomposition that is dropped.
const COMBINING_MARK_LOW: u32 = 0x0300;

/// Highest combining mark left after NFD decomposition that is dropped.
const COMBINING_MARK_HIGH: u32 = 0x036F;

/// Shortest head `run` fills when the cut words are empty.
const RUN_FALLBACK_LENGTH: i64 = 3;

/// What:
///     `fn js_utf16_len(text: &str) -> usize` counts the UTF-16 units JavaScript's `.length` counts.
/// Why:
///     Limits and slices in today's program count UTF-16 units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const len = (text: string) => text.length;
/// ```
pub(super) fn js_utf16_len(text: &str) -> usize {
    return text.encode_utf16().count();
}

/// What:
///     `fn js_slice_prefix(text: &str, units: usize) -> String` takes the first UTF-16 units like `.slice(0, n)`.
/// Why:
///     A digest or name cut by a limit must cut where JavaScript cuts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const slicePrefix = (text: string, n: number) => text.slice(0, n);
/// ```
pub(super) fn js_slice_prefix(
    text: &str,
    units: usize,
) -> String {
    let all: Vec<u16> = text.encode_utf16().collect();
    let end = units.min(all.len());
    return match String::from_utf16(&all[..end]) {
        Ok(sliced) => sliced,
        Err(_) => String::from_utf16_lossy(&all[..end]),
    };
}

/// What:
///     `fn cut_at_a_word(words: &str, budget: i64) -> String` cuts folded words at a word boundary.
/// Why:
///     A machine name must fit its place without ending in the middle of a word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cutAtAWord({ words, budget }: { words: string; budget: number }): string
/// ```
pub(super) fn cut_at_a_word(
    words: &str,
    budget: i64,
) -> String {
    if budget <= 0 {
        return String::new();
    }
    let budget_units = budget as usize;
    let all: Vec<u16> = words.encode_utf16().collect();
    if all.len() <= budget_units {
        return String::from(words);
    }
    // What: the last hyphen up to and with the unit right behind the budget.
    // Why:  a word that ends exactly at the budget stays whole; a hyphen in front of everything cuts nothing.
    let last_hyphen = all[..=budget_units]
        .iter()
        .rposition(|unit| return *unit == HYPHEN);
    let end = match last_hyphen {
        Some(at) if at > 0 => at,
        Some(_) | None => budget_units,
    };
    return match String::from_utf16(&all[..end]) {
        Ok(cut) => cut,
        Err(_) => String::from_utf16_lossy(&all[..end]),
    };
}

/// What:
///     `fn words_of(text: &str) -> String` folds text into lowercase ASCII words joined by hyphens.
/// Why:
///     Names carry only lowercase letters and digits,
///     never paths or punctuation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordsOf(text: string): string
/// ```
pub fn words_of(text: &str) -> String {
    let mut words = String::new();
    let mut separator = false;
    for character in text.nfd() {
        let code = character as u32;
        if (COMBINING_MARK_LOW..=COMBINING_MARK_HIGH).contains(&code) {
            continue;
        }
        if character.is_ascii_lowercase() || character.is_ascii_digit() {
            if separator && !words.is_empty() {
                words.push('-');
            }
            words.push(character);
            separator = false;
            continue;
        }
        if character.is_ascii_uppercase() {
            if separator && !words.is_empty() {
                words.push('-');
            }
            words.push(character.to_ascii_lowercase());
            separator = false;
            continue;
        }
        separator = true;
    }
    return words;
}

/// What:
///     `fn normalise_run_commit_prefix(prefix: &str) -> Result<String, String>` folds a `--prefix` and ends it in one hyphen.
/// Why:
///     A prefix with no usable word is refused before any name is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function normaliseRunCommitPrefix(prefix: string): string
/// ```
pub fn normalise_run_commit_prefix(prefix: &str) -> Result<String, String> {
    let words = words_of(prefix);
    if words.is_empty() {
        return Err(format!(
            "run-commit --prefix needs words of lowercase letters and digits, and '{prefix}' has none: give words such as 'fix-lint' or a round's two letters such as 'qd'"
        ));
    }
    return Ok(format!("{words}-"));
}

/// What:
///     `fn head_within(words: &str, budget: i64) -> String` cuts words and makes the head begin with a lowercase letter.
/// Why:
///     A machine name must open with a lowercase letter,
///     or with `run-` when it cannot.
pub(super) fn head_within(
    words: &str,
    budget: i64,
) -> String {
    let cut = cut_at_a_word(words, budget);
    if cut.is_empty() {
        if budget >= RUN_FALLBACK_LENGTH {
            return String::from("run");
        }
        return String::new();
    }
    let first = cut.chars().next().unwrap_or('\0');
    if first.is_ascii_lowercase() {
        return cut;
    }
    return cut_at_a_word(format!("run-{cut}").as_str(), budget);
}
