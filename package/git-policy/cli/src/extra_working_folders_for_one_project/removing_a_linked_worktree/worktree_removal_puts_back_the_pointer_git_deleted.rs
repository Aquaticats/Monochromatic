//! What:
//!     write a worktree's `.git` file again where the commit service's own removal deleted it and was then killed
//!     before Git ended the registration.
//! Why:
//!     Git deletes a worktree file by file in the order the folder lists them,
//!     so the `.git` file can go early.
//!     Without it nothing that asks Git about the worktree can run,
//!     and the removal could not be taken up again.
//!     The registration still names the file,
//!     and the record the service made before Git ran says which worktree the removal was of.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! putBackThePointer(commonDir, itemId, target); // only for a removal that began here
//! ```

/// Import the record that a removal by the commit service began.
/// What:
///     `begun_identity` reads which worktree the item with that name began to remove.
/// Why:
///     Only a removal that began may write into its worktree again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { begunIdentity } from './begunRecord';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_begun_record::begun_identity;
/// Import the identity of a worktree a removal is about.
/// What:
///     `read_removal_identity` reads who the folder and its registration are.
/// Why:
///     The pointer is written only for the worktree the record was made of.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readRemovalIdentity } from './recordsBesideTheRegistration';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_hand_over_records_beside_the_registration::read_removal_identity;
/// Import the reader that opens only a plain file.
/// What:
///     `read_plain_file` reads at most a stated number of bytes and follows no link;
/// `SMALL_FILE_LIMIT` is that number for a file of a line.
/// Why:
///     A back-link is one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainFile, SMALL_FILE_LIMIT } from './plainFile';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    SMALL_FILE_LIMIT,
    read_plain_file,
};
/// Import the warning line of the commit service.
/// What:
///     `warn` adds one line to the service's log.
/// Why:
///     A pointer that cannot be written is logged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { warn } from './serviceTimingLog';
/// ```
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::warn;
/// Import the trait that lets bytes be written to a file.
/// What:
///     `Write` is the standard library's interface of everything bytes can be written to;
/// `write_all` comes from it.
/// Why:
///     The pointer is written to a new file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: fs.writeFileSync
/// ```
use std::io::Write;
/// Import the conversions between paths and their bytes.
/// What:
///     `OsStrExt` and `OsStringExt` give a borrowed and an owned name their bytes on Unix.
/// Why:
///     A path need not be text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(path)
/// ```
use std::os::unix::ffi::{
    OsStrExt,
    OsStringExt,
};
/// Import the two path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` an owned one (the siblings are `&str` and `String`).
/// Why:
///     Folders are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     the registration whose back-link names `pointer`.
///     `Option<PathBuf>` is its folder,
///     or absent.
/// Why:
///     With the pointer gone,
///     the back-link is the one thing that says which registration is the worktree's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function registrationNaming(commonDir: string, pointer: string): string | undefined
/// ```
fn the_registration_naming(
    common_dir: &Path,
    pointer: &Path,
) -> Option<PathBuf> {
    // What:     `?` returns `None` at once when there is no folder of registrations; `.ok()` turns success-or-error
    //           into present-or-absent.
    // Why:      A repository with no linked worktree has no registration to name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = readdirOrUndefined(join(commonDir, 'worktrees'));
    // ```
    let listing: std::fs::ReadDir = std::fs::read_dir(common_dir.join("worktrees")).ok()?;
    // `.flatten()` walks the entries that could be read and passes over the rest.
    for entry in listing.flatten() {
        let Ok(mut line) = read_plain_file(entry.path().join("gitdir").as_path(), SMALL_FILE_LIMIT)
        else {
            continue;
        };
        // What:     `.last()` is the final byte, `b'\n'` the line feed as one byte; `.pop()` removes it.
        // Why:      Git ends the line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const named = line.trimEnd();
        // ```
        while line.last() == Some(&b'\n') {
            line.pop();
        }
        let named: std::ffi::OsString = std::ffi::OsString::from_vec(line);
        // What:     `entry.path().join(..)` reads a relative back-link from the registration's own folder; an absolute
        //           one replaces the whole path.
        // Why:      Git writes either spelling.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (resolve(entry, named) === pointer) return entry;
        // ```
        if entry.path().join(named) == pointer {
            return Some(entry.path());
        }
    }
    return None;
}

/// What:
///     write `target/.git` again where this queued removal began,
///     the file is gone and the registration that names it is still the one the removal was of.
/// Why:
///     The removal then goes on as the removal it is,
///     with the checks every removal makes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putBackThePointer(commonDir: string, itemId: string, target: string): void
/// ```
pub(crate) fn put_back_the_pointer_git_deleted(
    common_dir: &Path,
    item_id: &str,
    target: &Path,
) {
    let pointer: PathBuf = target.join(".git");
    // Anything at the name, a file or a folder, is left as it is.
    if std::fs::symlink_metadata(pointer.as_path()).is_ok() {
        return;
    }
    // What:     `let Some(..) = .. else` takes the present value or leaves through the `else` branch.
    // Why:      A removal that never began here may not write anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = begunIdentity(commonDir, itemId); if (!began) return;
    // ```
    let Some(began) = begun_identity(common_dir, item_id) else {
        return;
    };
    let Some(registration) = the_registration_naming(common_dir, pointer.as_path()) else {
        return;
    };
    // What:     `match` takes the success-or-error answer apart; `!..matches(..)` is true for another worktree.
    // Why:      A worktree added again at the path is not this removal's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!readRemovalIdentity(target, registration).matches(began)) return;
    // ```
    match read_removal_identity(target, registration.as_path()) {
        Ok(identity) if identity.matches(&began) => {}
        _ => return,
    }
    let mut line: Vec<u8> = b"gitdir: ".to_vec();
    line.extend_from_slice(registration.as_os_str().as_bytes());
    line.push(b'\n');
    // What:     `create_new(true)` creates the file only where nothing has its name; `match` writes into it when the
    //           opening succeeded and keeps the reason otherwise.
    // Why:      A file somebody made meanwhile is not overwritten.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // writeFileSync(pointer, line, { flag: 'wx' });
    // ```
    let written: std::io::Result<()> = match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(pointer.as_path())
    {
        Ok(mut file) => file.write_all(line.as_slice()),
        Err(error) => Err(error),
    };
    if let Err(error) = written {
        warn(
            format!(
                "{} could not be written again, so the removal cannot go on: {error}",
                pointer.display()
            )
            .as_str(),
        );
    }
}
