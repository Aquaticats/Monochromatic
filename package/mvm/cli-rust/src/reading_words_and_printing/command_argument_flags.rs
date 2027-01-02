//! What:
//!     Reads the verbose and host flags before a call's double-dash boundary.
//! Why:
//!     Every backend hands over a verbose call or a host alias before it starts anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const namesVerbose = (words) => words.slice(0, boundary).includes('--verbose');
//! ```

/// Tell whether a word is the `--` boundary.
/// What:
///     `fn is_double_dash_word` checks the word's spelling.
///     Its sibling is the `--verbose` check that reads words before it.
/// Why:
///     The boundary ends global-flag stripping in today's splitter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDoubleDash = (word: string) => word === '--';
/// ```
fn is_double_dash_word(word: &String) -> bool {
    return word == "--";
}

/// Whether the call named `--verbose` before its `--` boundary.
/// What:
///     `fn names_verbose(words: &[String]) -> bool` checks the words before the first `--`.
///     Its sibling is today's `reportCliFailure` verbose check.
/// Why:
///     A verbose failure prints Node's inspected error,
/// which this program hands over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesVerbose = (rawArgs) => rawArgs.slice(0, boundary).includes('--verbose');
/// ```
pub(crate) fn names_verbose(words: &[String]) -> bool {
    // What: the index of `--`, or the list's end when absent.
    // Why:  only words before the boundary are infrastructure flags.
    let boundary: usize = match words.iter().position(is_double_dash_word) {
        Some(index) => index,
        None => words.len(),
    };
    for word in words[..boundary].iter() {
        if word == "--verbose" {
            return true;
        }
    }
    return false;
}

/// Whether the call named `--host` before its `--` boundary.
/// What:
///     `fn names_host(words: &[String]) -> bool` checks the words before the first `--`.
///     Its sibling is today's `hostAliasForKind` refusal.
/// Why:
///     Beam refuses a host alias,
/// so the call hands over before starting Beam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namesHost = (rawArgs) => rawArgs.slice(0, boundary).some((w) => w === '--host' || w.startsWith('--host='));
/// ```
pub(crate) fn names_host(words: &[String]) -> bool {
    let boundary: usize = match words.iter().position(is_double_dash_word) {
        Some(index) => index,
        None => words.len(),
    };
    for word in words[..boundary].iter() {
        if word == "--host" || word.starts_with("--host=") {
            return true;
        }
    }
    return false;
}
