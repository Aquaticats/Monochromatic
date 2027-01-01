//! What:
//!  The small Git boundary shared by the commit helpers.
//! Why:
//!  Keeping the call in its own file lets the path and check siblings call Git
//!  without importing each other's commit steps.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // git({ options, args });
//! ```

/// Import the shared failure type.
use crate::source_move_apply_error::SourceMoveApplyError;
/// Import the shared Git command function.
use crate::source_move_apply_git_command::{
    GitBackend,
    git,
};
/// Import the narrow Git context record.
use crate::source_move_apply_options::GitContext;

/// What:
///  `commit_git` runs one command through the shared Git boundary.
/// Why:
///  The commit helpers all word failures and trim output the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// git({ options, args });
/// ```
pub fn commit_git(
    context: &GitContext,
    args: &[String],
    backend: &dyn GitBackend,
) -> Result<String, SourceMoveApplyError> {
    return git(context, args, backend);
}
