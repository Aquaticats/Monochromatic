//! What:
//!     Reads the `--host` word of a listing call and builds a refusal answer.
//! Why:
//!     Every host backend listing accepts the same global flags and prints the same failure shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/mvm/cli/src/index-parsers.ts: splitGlobalFlags
//! ```

/// Import the answer type the dispatcher hands on.
use crate::gcloud_sizes_settings::SizesAnswer;

/// Read the last `--host` value before the `--` boundary.
/// What:
///     `pub(crate) fn host_alias_of(words: &[String]) -> Option<String>` answers the last alias named,
/// and nothing when absent or empty.
///     Its sibling is today's `splitGlobalFlags` host value.
/// Why:
///     A host backend accepts `--host` to name its computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hostAliasOf(rawArgs) { let selected = ''; ... return selected === '' ? undefined : selected; }
/// ```
pub(crate) fn host_alias_of(words: &[String]) -> Option<String> {
    let boundary: usize = match words.iter().position(|word| return word == "--") {
        Some(index) => index,
        None => words.len(),
    };
    let mut host: Option<String> = Option::None;
    let mut index: usize = 0;
    while index < boundary {
        let word: &String = match words.get(index) {
            Some(found) => found,
            None => break,
        };
        if word == "--host" {
            let value: String = match words.get(index + 1) {
                Some(found) => found.clone(),
                None => String::new(),
            };
            host = if value.is_empty() {
                Option::None
            } else {
                Some(value)
            };
            index += 2;
            continue;
        }
        if let Some(value) = word.strip_prefix("--host=") {
            host = if value.is_empty() {
                Option::None
            } else {
                Some(value.to_owned())
            };
            index += 1;
            continue;
        }
        index += 1;
    }
    return host;
}

/// Build today's refusal answer for a message with any warnings before it.
/// What:
///     `pub(crate) fn refusal(warnings: &str, message: &str) -> SizesAnswer` answers status one with `mvm: ` and the message on standard error.
///     Its sibling is the answered listing with status zero.
/// Why:
///     Today's command line prints a thrown failure this way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refusal(message) { return { stdout: '', stderr: `mvm: ${message}\n`, status: 1 }; }
/// ```
pub(crate) fn refusal(
    warnings: &str,
    message: &str,
) -> SizesAnswer {
    return SizesAnswer::Answered {
        stdout: String::new(),
        stderr: format!("{warnings}mvm: {message}\n"),
        status: 1,
    };
}
