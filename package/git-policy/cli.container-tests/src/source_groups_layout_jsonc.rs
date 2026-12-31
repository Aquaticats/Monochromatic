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

crate::message_only_error!(
    /// What:
    ///  A configuration whose text is no array of blocks,
    ///  in the `UnreadableConfigurationError` class the TypeScript throws.
    /// Why:
    ///  The reader names the configuration's fault in the sentence a person sees.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// class UnreadableConfigurationError extends Error { override readonly name = 'UnreadableConfigurationError'; }
    /// ```
    UnreadableConfigurationError,
    "UnreadableConfigurationError"
);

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
                && !(characters[at] == '*' && characters.get(at + 1) == Some(&'/'))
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
