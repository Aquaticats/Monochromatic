//! What:
//! Works out the text a project's value stands for by inserting variables and the project folder.
//! Why:
//! `${NAME}` stands for a variable as it was before the project and `${configDir}` for the real folder,
//! and the allowed pattern checks the finished value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function workOut(text: string, folder: string, lookup: (name: string) => string | undefined): WorkedOut
//! ```

/// Import the regex escape of the suggested line builder.
/// What:
/// `escape_regex_text` escapes every regex sign in a literal text.
/// Why:
/// The suggested value pattern must match only the literal parts of the project's text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { escape_regex_text } from './suggested_line';
/// ```
use crate::deciding::suggested_line::escape_regex_text;

/// What:
/// Why a project's value could not be worked out.
/// Why:
/// A missing variable and an unfinished `${` both leave the variable unset with a message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkProblem = { kind: 'missing variable'; name: string } | { kind: 'unfinished insertion' };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WorkProblem {
    /// The variable named inside `${...}` is not set.
    MissingVariable {
        /// The name written inside `${...}`.
        name: String,
    },
    /// A `${` has no closing brace.
    UnfinishedInsertion,
}

/// What:
/// The worked-out text of one project value.
/// Why:
/// The matcher checks the finished text,
/// while messages show the file's text and the suggestion leaves a gap in words for an inserted variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkedOut = { finished: string; patternText: string; hadVariableInsertion: boolean };
/// ```
#[derive(Clone, Debug)]
pub struct WorkedOut {
    /// The finished text after every insertion.
    pub finished: String,
    /// The value pattern for the suggested line,
    /// with `<what NAME may be>` where a variable is inserted.
    pub pattern_text: String,
    /// Whether a variable other than `configDir` was inserted.
    pub had_variable_insertion: bool,
}

/// What:
/// Whether a missing variable name looks like `configDir` written another way.
/// Why:
/// The message then names the right spelling `${configDir}` instead of only saying the variable is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const looksLikeConfigDir = (name: string) => name !== 'configDir' && name.toLowerCase().replace(/[_-]/g, '') === 'configdir';
/// ```
pub fn looks_like_config_dir_in_another_spelling(name: &str) -> bool {
    if name == "configDir" {
        return false;
    }
    let mut normal: String = String::new();
    for character in name.chars() {
        if character == '_' || character == '-' {
            continue;
        }
        normal.push(character.to_ascii_lowercase());
    }
    return normal == "configdir";
}

/// What:
/// Replaces every `${NAME}` and `${configDir}` in one text.
/// Why:
/// One pass means inserted text is never scanned for more insertions,
/// and `$${NAME}` stays the plain text `${NAME}`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function workOut(text: string, folder: string, lookup: (name: string) => string | undefined): WorkedOut // throws WorkProblem
/// ```
pub fn work_out(
    text: &str,
    folder: &str,
    lookup: impl Fn(&str) -> Option<String>,
) -> Result<WorkedOut, WorkProblem> {
    let mut finished: String = String::new();
    let mut pattern_text: String = String::new();
    let mut had_variable_insertion: bool = false;
    let bytes: &[u8] = text.as_bytes();
    let mut position: usize = 0;
    while position < bytes.len() {
        if text[position..].starts_with("$${") {
            finished.push_str("${");
            pattern_text.push_str("\\$\\{");
            position += 3;
            continue;
        }
        if text[position..].starts_with("${") {
            let Some(offset) = text[position + 2..].find('}') else {
                return Err(WorkProblem::UnfinishedInsertion);
            };
            let end: usize = position + 2 + offset;
            let name: &str = &text[position + 2..end];
            if name == "configDir" {
                finished.push_str(folder);
                pattern_text.push_str(&escape_regex_text(folder));
            } else {
                let Some(value) = lookup(name) else {
                    return Err(WorkProblem::MissingVariable {
                        name: name.to_owned(),
                    });
                };
                finished.push_str(&value);
                pattern_text.push_str(&format!("<what {name} may be>"));
                had_variable_insertion = true;
            }
            position = end + 1;
            continue;
        }
        let character: char = text[position..]
            .chars()
            .next()
            .expect("the position is inside the text");
        finished.push(character);
        pattern_text.push_str(&escape_regex_text(&character.to_string()));
        position += character.len_utf8();
    }
    return Ok(WorkedOut {
        finished,
        pattern_text,
        had_variable_insertion,
    });
}
