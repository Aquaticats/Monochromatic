//! What:
//!  The refusal type and word reader the allow-list family throws with.
//! Why:
//!  A line shape the tool cannot write stops the move with the TypeScript error class name,
//!  and malformed lines answer the same refusal through `wordOf`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { SourceFolderMoveRefusalError } from './native-source-folder-move-types.ts';
//! ```

/// Import formatting for the refusal sentence.
use std::fmt;

/// A refusal the allow-list family throws with the TypeScript error class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new SourceFolderMoveRefusalError(message);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceFolderMoveRefusalError {
    /// The refusal sentence.
    pub message: String,
}

/// Construction and formatting of an allow-list refusal.
impl SourceFolderMoveRefusalError {
    /// Build the refusal with its exact sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SourceFolderMoveRefusalError(message);
    /// ```
    pub fn new(message: String) -> Self {
        return Self {
            message,
        };
    }

    /// The TypeScript error class name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.name;
    /// ```
    pub fn name(&self) -> &'static str {
        return "SourceFolderMoveRefusalError";
    }
}

/// Display the refusal as its own message.
impl fmt::Display for SourceFolderMoveRefusalError {
    /// Write the refusal sentence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error.message;
    /// ```
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(&self.message);
    }
}

/// Mark the refusal as a standard error.
impl std::error::Error for SourceFolderMoveRefusalError {}

/// One word of a line,
/// or the refusal the TypeScript reader throws.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wordOf({ words, position }) { const word = words[position]; if (word === undefined) throw new SourceFolderMoveRefusalError(`the line '${words.join(' ')}' holds no word ${position}`); return word; }
/// ```
pub fn word_of(
    words: &[String],
    position: usize,
) -> Result<String, SourceFolderMoveRefusalError> {
    match words.get(position) {
        Some(word) => return Ok(word.clone()),
        None => {
            return Err(SourceFolderMoveRefusalError::new(format!(
                "the line '{}' holds no word {position}",
                words.join(" ")
            )));
        }
    }
}
