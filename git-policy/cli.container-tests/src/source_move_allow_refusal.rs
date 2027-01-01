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

crate::message_only_error!(
    /// What:
    ///  A refusal the allow-list family throws with the TypeScript error class name `SourceFolderMoveRefusalError`,
    ///  whose sentence other modules read as the public field they already built.
    /// Why:
    ///  A line shape the tool cannot write stops the move,
    ///  and malformed lines answer the same refusal through `wordOf`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new SourceFolderMoveRefusalError(message);
    /// ```
    SourceFolderMoveRefusalError,
    "SourceFolderMoveRefusalError",
    pub field
);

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
