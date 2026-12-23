//! What:
//!  The blocks one `.jsonc` linter configuration holds,
//!  read by stripping its comments and trailing commas and parsing strict JSON.
//! Why:
//!  The repository linter takes JSONC comments and trailing commas while the
//!  TypeScript reader took those two things out,
//!  and the layout block reader compares its blocks.
//!  Captured from `package/git-policy/cli/bin/a-jsonc-configuration-read-as-json.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { configurationBlocksOf } from './a-jsonc-configuration-read-as-json.ts';
//! ```

/// Import JSON values for the parsed blocks.
use serde_json::Value;
/// Import formatting for the refusal display.
use std::fmt;

/// What:
///  A configuration whose text is not an array of blocks.
/// Why:
///  Both an invalid text and a non-array value carry this class and sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnreadableConfigurationError extends Error {}
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableConfigurationError {
    /// The refusal sentence,
    /// which names the configuration's fault and is printed as the whole answer.
    message: String,
}

/// What:
///  `impl UnreadableConfigurationError` holds the refusal's constructor and its two readers.
/// Why:
///  a configuration that is not an array of blocks and one that is not valid text
///  report the same class name and a sentence,
///  and fixtures compare both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnreadableConfigurationError { constructor(message: string) {} }
/// ```
impl UnreadableConfigurationError {
    /// What:
    ///  Build the refusal from its sentence.
    /// Why:
    ///  Every unreadable configuration reports the same prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new UnreadableConfigurationError(message);
    /// ```
    pub fn new(message: impl Into<String>) -> Self {
        return Self {
            message: message.into(),
        };
    }

    /// What:
    ///  The TypeScript error class name.
    /// Why:
    ///  Captured rejections compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name === 'UnreadableConfigurationError';
    /// ```
    pub fn name(&self) -> &'static str {
        return "UnreadableConfigurationError";
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Callers print it and fixtures compare its prefix.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// What:
///  `impl fmt::Display for UnreadableConfigurationError` prints the refusal as its stored sentence alone.
/// Why:
///  the printed answer must match the message the captured fixture compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for UnreadableConfigurationError {
    /// What:
    ///  Write the refusal sentence.
    /// Why:
    ///  Display and the captured message are one text.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message.as_str());
    }
}

/// What:
///  `impl std::error::Error for UnreadableConfigurationError` makes the configuration refusal a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed class.
/// Why:
///  the configuration reader's `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnreadableConfigurationError extends Error {}
/// ```
impl std::error::Error for UnreadableConfigurationError {}

/// Whether one character is whitespace the JSONC dialect sets text off with,
/// which is a space,
/// a tab,
/// a newline or a carriage return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const whitespace = new Set([' ', '\t', '\n', '\r']); whitespace.has(character);
/// ```
fn is_whitespace(character: char) -> bool {
    return matches!(character, ' ' | '\t' | '\n' | '\r');
}

/// What:
///  One configuration text with comments and trailing commas removed.
/// Why:
///  A string stays untouched so a glob or message holding `//` or `/*` survives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withoutComments({ text });
/// ```
pub fn without_comments(text: &str) -> String {
    // The text's characters and the characters written out so far.
    let chars: Vec<char> = text.chars().collect();
    let mut written: Vec<char> = Vec::new();
    let mut at: usize = 0;
    while at < chars.len() {
        let character: char = chars[at];
        if character == '"' {
            written.push(character);
            at += 1;
            while at < chars.len() {
                let inside: char = chars[at];
                written.push(inside);
                if inside == '\\' {
                    if at + 1 < chars.len() {
                        written.push(chars[at + 1]);
                    }
                    at += 2;
                    continue;
                }
                at += 1;
                if inside == '"' {
                    break;
                }
            }
            continue;
        }
        if character == '/'
            && at + 1 < chars.len()
            && chars[at + 1] == '/'
        {
            while at < chars.len() && chars[at] != '\n' {
                at += 1;
            }
            if at < chars.len() {
                at += 1;
            }
            continue;
        }
        if character == '/'
            && at + 1 < chars.len()
            && chars[at + 1] == '*'
        {
            while at < chars.len()
                && !(chars[at] == '*' && at + 1 < chars.len() && chars[at + 1] == '/')
            {
                at += 1;
            }
            at += 1;
            if at < chars.len() {
                at += 1;
            }
            continue;
        }
        if character == ']' || character == '}' {
            let mut back: usize = written.len();
            while back > 0 {
                back -= 1;
                let one: char = written[back];
                if is_whitespace(one) {
                    continue;
                }
                if one == ',' {
                    let _ = written.remove(back);
                }
                break;
            }
        }
        written.push(character);
        at += 1;
    }
    let output: String = written.into_iter().collect();
    return output;
}

/// What:
///  The blocks one configuration text holds,
///  in written order.
/// Why:
///  The layout block reader answers every block its shape covers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// configurationBlocksOf({ text });
/// ```
pub fn configuration_blocks_of(text: &str) -> Result<Vec<Value>, UnreadableConfigurationError> {
    // The stripped text parsed as strict JSON.
    let parsed: Value = match serde_json::from_str(without_comments(text).as_str()) {
        Ok(value) => value,
        Err(error) => {
            return Err(UnreadableConfigurationError::new(format!(
                "The configuration cannot be read as JSON with comments: {error}"
            )));
        }
    };
    let entries: &Vec<Value> = match parsed.as_array() {
        Some(found) => found,
        None => {
            return Err(UnreadableConfigurationError::new(
                "The configuration cannot be read as JSON with comments: the configuration is not an array of blocks",
            ));
        }
    };
    return Ok(entries.clone());
}
