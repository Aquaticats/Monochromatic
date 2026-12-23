//! What:
//!  Reading one file's text or answering that no file stands there.
//! Why:
//!  Applying a plan,
//!  formatting and removing files read the current text before changing
//!  it so a stop puts back the same bytes and a created path is told from an edited one.
//!  Captured from `native-source-folder-move-applying-a-move.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // textOrNothing({ path });
//! ```

/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the missing-path answer check.
use crate::source_move_apply_folders::is_missing_path_error;
/// Import the borrowed path type.
use std::path::Path;

/// What:
///  `text_or_nothing` reads a file as lossy UTF-8 text and answers `None` when absent.
///  Its sibling `std::fs::read_to_string` would refuse non-UTF-8 bytes that Node replaces.
/// Why:
///  The caller records the exact before text,
///  or records that the path was created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function textOrNothing({ path }): Promise<string | symbol>
/// ```
pub fn text_or_nothing(path: &Path) -> Result<Option<String>, SourceMoveApplyError> {
    // What: The file's bytes as read from disk.
    // Why: Reading bytes first lets Node's UTF-8 replacement behavior be matched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return await readFile(path, 'utf8'); } catch ...
    // ```
    match std::fs::read(path) {
        Ok(bytes) => return Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
        Err(error) => {
            if is_missing_path_error(&error) {
                return Ok(None);
            }
            return Err(SourceMoveApplyError::from_io(error));
        }
    }
}
