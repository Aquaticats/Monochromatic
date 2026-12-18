//! What:
//!  The warning a removal prints when the service that reads its record was not told.
//! Why:
//!  A record whose wake failed waits in the queue,
//!  and the person is told the two commands that finish the removal and the path the record names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! `the removal of ${target} is recorded and not woken (${why}). Your next \`git commit\` here finishes it; \`git worktree remove ${target}\` removes it now.`
//! ```

use std::path::Path;

/// What:
///  The warning a removal prints when the service that reads its record was not told,
///  naming the two commands that finish the removal and the path the record names.
/// Why:
///   A record whose wake failed waits in the queue,
/// and making the removal happen is a command the person chooses:
/// the next `git commit` here wakes the service that runs the record,
/// and `git worktree remove` of the same path removes the worktree now.
///  The path is printed twice because the two commands name the same directory:
/// an abbreviation or the wrong one of the removal's paths would leave a person running a command over another worktree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `the removal of ${target} is recorded and not woken (${why}). Your next \`git commit\` here finishes it; \`git worktree remove ${target}\` removes it now.`
/// ```
pub(super) fn not_woken_warning(
    target: &Path,
    why: &str,
) -> String {
    let path: String = target.display().to_string();
    let operand_path: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_after_the_end_of_options(
        target.as_os_str().as_encoded_bytes(),
    );
    return format!(
        "the removal of {path} is recorded and not woken ({why}). Your next `git commit` here finishes it; `git worktree remove {operand_path}` removes it now."
    );
}
