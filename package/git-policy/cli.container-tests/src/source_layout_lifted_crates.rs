//! What:
//!  The two crate lists of the libraries file:
//!  crates lifted into packages and crates folded into the program.
//! Why:
//!  A move reads lifted crates from the project's own decision file,
//!  and refuses a file whose text is not an object or lacks a name list.
//!  Captured from `package/git-policy/cli/bin/native-source-layout.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { readLiftedCrates, type LiftedCrates } from './native-source-layout.ts';
//! ```

/// Import the layout refusal type.
use crate::source_layout_error::SourceLayoutError;
/// Import serialization for captured answers.
use serde::Serialize;
/// Import JSON values for shape narrowing.
use serde_json::Value;
/// Import formatting for the error display.
use std::fmt;
/// Import path types.
use std::path::Path;

/// What:
///  `LIFTED_LIST` is the member name the libraries file uses for the crates lifted into packages of their own.
///  Its sibling a short key like `lifted` would not match the decision file.
/// Why:
///  the reader finds both crate lists by these two member names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LIFTED_LIST = 'lifted, in the order of the lifts';
/// ```
const LIFTED_LIST: &str = "lifted, in the order of the lifts";
/// What:
///  `FOLDED_LIST` is the member name the libraries file uses for the crates folded into the program.
///  Its sibling a short key like `folded` would not match the decision file.
/// Why:
///  the reader finds both crate lists by these two member names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FOLDED_LIST = 'folded into the program';
/// ```
const FOLDED_LIST: &str = "folded into the program";

/// What:
///  The lifted and folded crate names one libraries file holds.
/// Why:
///  The program crate and the fold order both come from these two lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LiftedCrates = { lifted: string[]; folded: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LiftedCrates {
    /// The crates lifted into packages of their own,
    /// kept in the order the file lists them because that order is the lift order.
    pub lifted: Vec<String>,
    /// The crates that fold into the program,
    /// kept in the file's order because that is the fold order.
    pub folded: Vec<String>,
}

/// What:
///  A libraries file that cannot give its two lists.
/// Why:
///  A missing or malformed file is `SourceLayoutError`;
///  invalid JSON is the raw `SyntaxError` the TypeScript parse throws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw SourceLayoutError | SyntaxError;
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LiftedCratesError {
    /// The layout reader refused the file,
    /// with its own class name and sentence.
    Layout(
        /// The layout refusal naming the file and the list that is missing,
        /// kept typed so its class name reaches the caller.
        SourceLayoutError,
    ),
    /// The JSON parser refused the text.
    JsonParse(
        /// The parser's own message,
        /// reported as the raw `SyntaxError` the TypeScript parse threw.
        String,
    ),
}

/// What:
///  `impl LiftedCratesError` answers the TypeScript class name and sentence of a libraries file refusal.
/// Why:
///  one case reports `SourceLayoutError` and the other `SyntaxError`,
///  and captured rejections compare both the name and the sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LiftedCratesError extends Error {}
/// ```
impl LiftedCratesError {
    /// What:
    ///  The TypeScript error class name this refusal stands for.
    /// Why:
    ///  Captured rejections compare the class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return match self {
            LiftedCratesError::Layout(error) => error.name(),
            LiftedCratesError::JsonParse(_) => "SyntaxError",
        };
    }

    /// What:
    ///  The refusal sentence.
    /// Why:
    ///  Callers print the sentence and fixtures compare its normalized bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    pub fn message(&self) -> String {
        return match self {
            LiftedCratesError::Layout(error) => error.message().to_string(),
            LiftedCratesError::JsonParse(detail) => detail.clone(),
        };
    }
}

/// What:
///  `impl fmt::Display for LiftedCratesError` prints the refusal as its sentence alone.
/// Why:
///  logs show the same sentence as the TypeScript error message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(error.message);
/// ```
impl fmt::Display for LiftedCratesError {
    /// What:
    ///  Write the refusal sentence.
    /// Why:
    ///  Logs show the same sentence as the TypeScript error message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// What:
///  `impl std::error::Error for LiftedCratesError` makes the libraries file refusal a standard error.
///  Its sibling `anyhow::Error` would carry a boxed dynamic error instead of this typed enum.
/// Why:
///  the reader's `Result` values and the `?` operator expect a type that implements `Error`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class LiftedCratesError extends Error {}
/// ```
impl std::error::Error for LiftedCratesError {}

/// What:
///  `names_of` reads one member of the libraries file as a list of crate names.
/// Why:
///  a member that is absent or not a list of text is one refusal sentence naming the file and the member,
///  so a reader knows which line of the decision file to fix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const entries = value?.[list]; if (!Array.isArray(entries)) throw new SourceLayoutError(...);
/// ```
fn names_of(
    value: Option<&Value>,
    path: &str,
    list: &str,
) -> Result<Vec<String>, SourceLayoutError> {
    let entries: &Vec<Value> = match value.and_then(Value::as_array) {
        Some(found) => found,
        None => {
            return Err(SourceLayoutError::new(format!(
                "the libraries file '{path}' holds no list of crate names under '{list}'"
            )));
        }
    };
    // The names collected so far.
    let mut names: Vec<String> = Vec::new();
    for entry in entries {
        match entry.as_str() {
            Some(name) => names.push(name.to_string()),
            None => {
                return Err(SourceLayoutError::new(format!(
                    "the libraries file '{path}' holds no list of crate names under '{list}'"
                )));
            }
        }
    }
    return Ok(names);
}

/// What:
///  Read the two crate lists from one libraries file.
/// Why:
///  `readSourceLayout` and the repair readers need the lift decision from one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readLiftedCrates({ path });
/// ```
pub fn read_lifted_crates(path: &Path) -> Result<LiftedCrates, LiftedCratesError> {
    // The file's text, refusing a read failure with the layout class.
    let text: String = match std::fs::read_to_string(path) {
        Ok(read) => read,
        Err(error) => {
            return Err(LiftedCratesError::Layout(SourceLayoutError::new(format!(
                "the libraries file '{}' could not be read: {error}",
                path.to_string_lossy()
            ))));
        }
    };
    // What the text parses to, with a parse refusal kept as SyntaxError.
    let parsed: Value = match serde_json::from_str(text.as_str()) {
        Ok(value) => value,
        Err(error) => return Err(LiftedCratesError::JsonParse(error.to_string())),
    };
    let path_text: String = path.to_string_lossy().into_owned();
    if !parsed.is_object() {
        return Err(LiftedCratesError::Layout(SourceLayoutError::new(format!(
            "the libraries file '{path_text}' holds no JSON object, so its two lists cannot be read"
        ))));
    }
    let lifted: Vec<String> = names_of(parsed.get(LIFTED_LIST), &path_text, LIFTED_LIST)
        .map_err(LiftedCratesError::Layout)?;
    let folded: Vec<String> = names_of(parsed.get(FOLDED_LIST), &path_text, FOLDED_LIST)
        .map_err(LiftedCratesError::Layout)?;
    return Ok(LiftedCrates {
        lifted,
        folded,
    });
}
