//! What:
//!  One recorded program call and the matching rules scripted stand-ins use.
//! Why:
//!  The captured corpus compares exact Git and formatter argument arrays
//!  and working folders as sorted JSON.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // type RecordedCall = { args: string[]; cwd: string };
//! ```

/// Import JSON values for captured answer scripts.
use serde_json::Value;
/// Import owned paths for working folders.
use std::path::PathBuf;

/// One recorded program call as the fixture stores it,
/// before root normalization.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecordedCall {
    /// The command's words.
    pub args: Vec<String>,
    /// The working folder the command ran in.
    pub cwd: PathBuf,
}

/// Whether two argument lists match word for word.
pub fn words_match(
    expected: &[String],
    actual: &[String],
) -> bool {
    if expected.len() != actual.len() {
        return false;
    }
    for (left, right) in expected.iter().zip(actual.iter()) {
        if left != right {
            return false;
        }
    }
    return true;
}

/// Convert one JSON string array to owned words.
pub fn words_of(value: &Value) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    if let Some(entries) = value.as_array() {
        for entry in entries {
            words.push(entry.as_str().expect("word is a string").to_string());
        }
    }
    return words;
}

/// Find the first scripted answer matching exact words or a prefix.
pub fn matching_answer<'a>(
    answers: &'a [Value],
    args: &[String],
) -> Option<&'a Value> {
    for answer in answers {
        if let Some(exact) = answer.get("match") {
            if words_match(words_of(exact).as_slice(), args) {
                return Some(answer);
            }
            continue;
        }
        if let Some(prefix) = answer.get("prefix") {
            let prefix_words: Vec<String> = words_of(prefix);
            if args.len() >= prefix_words.len()
                && words_match(prefix_words.as_slice(), &args[..prefix_words.len()])
            {
                return Some(answer);
            }
        }
    }
    return None;
}
