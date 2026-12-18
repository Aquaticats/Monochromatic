//! What:
//!  The sentence a person reads about one tracked file whose edit a mark hides.
//! Why:
//!  The person decides about their own file,
//!  so the sentence names it,
//!  says why nothing has seen the edit,
//!  and gives the ways forward.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! sentence(worktree, path) // 'the tracked file base.txt in /a/b is marked ..., and its bytes are not ...'
//! ```

use std::path::Path;

/// What:
///  The sentence for one tracked file whose edit a mark hides.
/// Why:
///  The person decides about their own file,
///  so the sentence names it,
///  says why nothing has seen the edit,
///  and gives the ways forward:
///  commit it,
///  move it,
///  or remove the mark so Git itself refuses the removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// sentence(worktree, path) // 'the tracked file base.txt in /a/b is marked ..., and its bytes are not ...'
/// ```
pub(super) fn sentence(
    worktree: &Path,
    path: &[u8],
) -> String {
    let shown: String = String::from_utf8_lossy(path).into_owned();
    // The worktree the edit is in is named too: a removal of an outer worktree takes the worktrees registered inside it,
    // and a sentence that named only the file left a person looking for it in the directory they typed.
    let inside: String = worktree.display().to_string();
    // The path is quoted where it enters the commands the person copies: a name with a space, a quote, a dollar sign
    // or a line break otherwise turns one of them into another one.
    let quoted: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(path);
    return format!(
        "the tracked file {shown} in {inside} is marked assume-unchanged or skip-worktree, and its bytes are not the \
         ones its index entry names, so no command of Git sees that edit. Commit it, move it somewhere else, or remove \
         the mark (`git update-index --no-assume-unchanged -- {quoted}` or `git update-index --no-skip-worktree -- \
         {quoted}`), and remove the worktree again"
    );
}
