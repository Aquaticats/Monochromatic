//! What:
//!  Who empties a trash that stays when the hand-over could not tell the commit service,
//!  and the words that name it to the person.
//! Why:
//!  A trash the service could not be told about outlives the command,
//!  so the add's warning names the trash,
//!  the reason it stays,
//!  and who removes it next;
//!  the three possible answers are one enum so no branch can forget one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const words = staysWords({ trash, why, next }); // the warning names the trash, the reason and who removes it
//! ```

use crate::linux_file_and_disk_calls::the_names_a_trash_shares_and_the_manifest_it_records::the_names_and_the_manifest_of_the_trash::{
    PendingTrash,
    TRASH_PARENT,
};
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Who empties a trash that stays.
/// Why:
///   The last part of the report says what happens to the trash next,
/// and three states have three answers:
/// no record names it,
/// a written record means the service empties it when it next runs,
/// and a record the service gave up on means only the person will.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Next = { kind: 'nobody' } | { kind: 'service' | 'given-up', record: string };
/// ```
pub(super) enum Next<'a> {
    /// No record names the trash.
    Nobody,
    /// A pending record names it,
    /// and the service empties it when it next runs.
    TheService(&'a Path),
    /// The service gave up on its record and never claims it again.
    GivenUp(&'a Path),
}

/// What:
///  What stays when the service could not be told,
///  named with the reason,
///  the trash and the record that holds it.
/// Why:
///   The trash outlives the command in that case,
/// so the person is told which directory to look at and why nothing empties it now,
/// and who empties it if anything will.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const staysWords = (trash, why, next) => next.kind === 'nobody' ? `... no record names them, so only you will remove them` : next.kind === 'given-up' ? `... the record ${next.record} is settled as failed, so only you will remove them` : `... the record ${next.record} names them, so the commit service empties them when it next runs for this repository`;
/// ```
pub(super) fn stays_words(
    trash: &PendingTrash,
    why: &str,
    next: Next<'_>,
) -> String {
    let trash_shown: PathBuf = trash
        .destination
        .join(TRASH_PARENT)
        .join(&trash.manifest.name);
    let quoted: String =
        monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote(trash_shown.as_os_str().as_bytes());
    let empties: String = match next {
        Next::Nobody => String::from("no record names them, so only you will remove them"),
        Next::TheService(path) => format!(
            "the record {} names them, so the commit service empties them when it next runs for this repository",
            path.display()
        ),
        Next::GivenUp(path) => format!(
            "the record {} holds its failure, and the commit service never claims it again, so only you will remove them",
            path.display()
        ),
    };
    return format!(
        "the directories left out of the new worktree {} were not handed to the commit service ({why}); the trash {quoted} stays inside the worktree, {empties}, and every later command in this worktree names it and deletes nothing from it.",
        trash.destination.display()
    );
}
