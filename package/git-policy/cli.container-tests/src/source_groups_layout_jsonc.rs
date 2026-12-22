//! What:
//!  The blocks of one JSON-with-comments linter configuration.
//! Why:
//!  The repository configuration writes a line comment above each block and trailing commas,
//!  while the strict JSON reader takes neither;
//!  strings keep every slash and star they hold.
//!  Captured from `a-jsonc-configuration-read-as-json.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { configurationBlocksOf, UnreadableConfigurationError } from './a-jsonc-configuration-read-as-json.ts';
//! ```

/// Import JSON values for the parsed block entries.
use serde_json::Value;
/// Import formatting for the refusal sentence.
use std::fmt;

/// A configuration whose text is no array of blocks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class UnreadableConfigurationError extends Error { override readonly name = 'UnreadableConfigurationError'; }
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnreadableConfigurationError {
    /// The refusal sentence,
    /// which names the reader's own answer.
    message: String,
}

/// Helpers on the configuration refusal.
impl UnreadableConfigurationError {
    /// Construct a refusal from its sentence.
    pub fn new(message: String) -> Self {
        return Self {
            message,
        };
    }

    /// The JavaScript error class name a reader sees.
    pub fn name(&self) -> &'static str {
        return "UnreadableConfigurationError";
    }

    /// The refusal sentence.
    pub fn message(&self) -> &str {
        return self.message.as_str();
    }
}

/// Render the refusal as its sentence.
impl fmt::Display for UnreadableConfigurationError {
    /// Write the carried message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(&self.message);
    }
}

/// Mark the refusal as a standard error.
impl std::error::Error for UnreadableConfigurationError {}

/// Whether one character is whitespace outside a string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isWhitespace({ character }): boolean { return WHITESPACE.has(character); }
/// ```
fn is_whitespace(character: char) -> bool {
    return matches!(character, ' ' | '\t' | '\n' | '\r');
}

/// One configuration's text with comments and trailing commas taken out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// withoutComments({ text })
/// ```
fn without_comments(text: &str) -> String {
    // The text's characters, so non-ASCII characters stay whole.
    let characters: Vec<char> = text.chars().collect();
    // The text written out so far.
    let mut written: Vec<char> = Vec::new();
    // Where this step reads the text.
    let mut at: usize = 0;
    while at < characters.len() {
        let character: char = characters[at];
        if character == '"' {
            written.push(character);
            at += 1;
            while at < characters.len() {
                let inside: char = characters[at];
                written.push(inside);
                if inside == '\\' {
                    if let Some(escaped) = characters.get(at + 1) {
                        written.push(*escaped);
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
        if character == '/' && characters.get(at + 1) == Some(&'/') {
            while at < characters.len() && characters[at] != '\n' {
                at += 1;
            }
            if at < characters.len() {
                at += 1;
            }
            continue;
        }
        if character == '/' && characters.get(at + 1) == Some(&'*') {
            while at < characters.len()
                && !(characters[at] == '*'
                    && characters.get(at + 1) == Some(&'/'))
            {
                at += 1;
            }
            if at < characters.len() {
                at += 2;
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
    return written.into_iter().collect();
}

/// The configuration's blocks in the order the file writes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// configurationBlocksOf({ text })
/// ```
pub fn configuration_blocks_of(text: &str) -> Result<Vec<Value>, UnreadableConfigurationError> {
    // The strict JSON text after comments and trailing commas are gone.
    let stripped: String = without_comments(text);
    let parsed: Result<Value, serde_json::Error> = serde_json::from_str(&stripped);
    let value: Value = match parsed {
        Ok(found) => found,
        Err(error) => {
            return Err(UnreadableConfigurationError::new(format!(
                "The configuration cannot be read as JSON with comments: {error}"
            )));
        }
    };
    return match value {
        Value::Array(items) => Ok(items),
        _ => Err(UnreadableConfigurationError::new(
            "The configuration cannot be read as JSON with comments: the configuration is not an array of blocks"
                .to_string(),
        )),
    };
}
