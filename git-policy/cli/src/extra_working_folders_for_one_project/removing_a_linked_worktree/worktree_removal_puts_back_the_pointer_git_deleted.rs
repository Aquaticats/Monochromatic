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
/// Import the registry's answer to which registration names a folder.
/// What:
///     `the_registration_naming_the_folder` reads the back-links the way Git's list does.
/// Why:
///     A relative back-link and one through a link name the worktree too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theRegistrationNamingTheFolder } from './registry';
/// ```
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_remove_registry::the_registration_naming_the_folder;
/// Import the opening of a held folder and the rename within it.
/// What:
///     `open_root` holds a folder open and `rename_at` renames a name below it,
/// refusing to replace where told to.
/// Why:
///     The pointer is put into its place in one step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openRoot, renameAt } from './fileOperations';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::rename_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
/// Import the one reader of test-only switches.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as testOnlySwitches from './testOnlySwitches';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::the_one_read_every_test_only_switch_of_the_program_goes_through::test_only_switches;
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
/// Import the conversion of a path to its bytes.
/// What:
///     `OsStrExt` gives a name its bytes on Unix.
/// Why:
///     A path need not be text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: Buffer.from(path)
/// ```
use std::os::unix::ffi::OsStrExt;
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
///     write `target/.git` again where this queued removal began,
///     the file is gone and the registration that names it is still the one the removal was of.
/// Why:
///     The removal then goes on as the removal it is,
///     with the checks every removal makes.
///     The reason comes back where it could not be written,
///     so the removal is tried again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putBackThePointer(commonDir: string, itemId: string, target: string): void; // throws the reason
/// ```
pub(crate) fn put_back_the_pointer_git_deleted(
    common_dir: &Path,
    item_id: &str,
    target: &Path,
) -> Result<(), String> {
    // What:     `let Some(..) = .. else` takes the present value or leaves through the `else` branch.
    // Why:      A removal that never began here may not write anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const began = begunIdentity(commonDir, itemId); if (!began) return;
    // ```
    let Some(began) = begun_identity(common_dir, item_id) else {
        return Ok(());
    };
    // What a writing that a kill stopped left goes first, or Git would report it as a file of the person's and the
    // worktree would be kept over it. The name is this module's own, and a missing file is the ordinary case.
    let _removed: std::io::Result<()> = std::fs::remove_file(target.join(BEING_WRITTEN));
    // Anything at the name, a file or a folder, is left as it is.
    if std::fs::symlink_metadata(target.join(".git")).is_ok() {
        return Ok(());
    }
    // `?` hands the reason to the caller where the registrations cannot be listed.
    let Some(named) = the_registration_naming_the_folder(common_dir, target)? else {
        return Ok(());
    };
    // What:     `canonicalize` answers the path with every link resolved; `let .. else` leaves where it cannot.
    // Why:      The pointer names the registration as Git's own would.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const registration = realpathSync(named);
    // ```
    let Ok(registration) = std::fs::canonicalize(named) else {
        return Ok(());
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
        _ => return Ok(()),
    }
    let mut line: Vec<u8> = b"gitdir: ".to_vec();
    line.extend_from_slice(registration.as_os_str().as_bytes());
    line.push(b'\n');
    // What:     `match` replaces the kernel's failure with a sentence that names the file.
    // Why:      The caller logs it and tries the removal again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { writeThePointer(target, line); } catch (e) { throw new Error(`... ${e}`); }
    // ```
    return match write_the_pointer(target, line.as_slice()) {
        Ok(()) => Ok(()),
        Err(error) => Err(format!(
            "{} could not be written again, so the removal cannot go on yet: {error}",
            target.join(".git").display()
        )),
    };
}

/// What:
///     make `target/.git` hold `line`,
///     whole or not at all,
///     and never over anything already there.
///     `&[u8]` is the line as bytes.
/// Why:
///     A pointer that a kill or a full disk cut short would be taken for the pointer by every later try,
///     and the worktree would stay for good.
///     So the line is written beside its place and renamed onto it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeThePointer(target: string, line: Buffer): void
/// ```
pub(crate) fn write_the_pointer(
    target: &Path,
    line: &[u8],
) -> std::io::Result<()> {
    let beside: PathBuf = target.join(BEING_WRITTEN);
    // What:     `create_new(true)` creates the file only where nothing has its name; `?` returns the failure at once.
    // Why:      Nothing already standing is written into.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const file = openSync(beside, 'wx');
    // ```
    let mut file: std::fs::File = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(beside.as_path())?;
    // The flush is here because nothing else would report a full disk that shows only when the bytes reach it, and a
    // power loss after the rename would leave an empty pointer that no later try replaces.
    let placed: std::io::Result<()> = match fill(&mut file, line) {
        Ok(()) => rename_without_replacing(target),
        Err(error) => Err(error),
    };
    if placed.is_err() {
        // The failure being returned is the one to report; a name that stays is removed by the next try.
        let _removed: std::io::Result<()> = std::fs::remove_file(beside.as_path());
    }
    // What:     `match` on the kind of failure: `AlreadyExists` is the rename refusing to replace.
    // Why:      A `.git` somebody put there meanwhile is theirs, and the removal goes on to judge it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (error.code === 'EEXIST') return;
    // ```
    return match placed {
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        other => other,
    };
}

/// What:
///     put `line` into the new file and flush it.
///     `&mut std::fs::File` lends the open file for writing.
/// Why:
///     Each step's failure ends the writing,
///     and `?` returns it at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function fill(file: number, line: Buffer): void
/// ```
fn fill(
    file: &mut std::fs::File,
    line: &[u8],
) -> std::io::Result<()> {
    stop_here_in_a_test()?;
    file.write_all(line)?;
    return file.sync_all();
}

/// What:
///     rename the file beside the pointer onto `.git`,
///     refusing where anything has that name.
/// Why:
///     The rename is one step,
///     so the name holds the whole line or what it held before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renameWithoutReplacing(target: string): void
/// ```
fn rename_without_replacing(target: &Path) -> std::io::Result<()> {
    let folder: std::fs::File = open_root(target)?;
    return rename_at(
        &folder,
        std::ffi::OsStr::new(BEING_WRITTEN),
        &folder,
        std::ffi::OsStr::new(".git"),
        false,
    );
}

/// The name a pointer has while it is written,
/// beside its place in the worktree.
const BEING_WRITTEN: &str = ".git.monochromatic-git-policy-cli-being-written";

/// What:
///     in a build made for tests,
///     stop the writing of the pointer between the making of the file and its bytes.
///     `std::io::Result<()>` is success or the kernel's kind of failure.
/// Why:
///     A test needs a full disk and a kill at exactly this point,
///     and can arrange neither with a real disk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopHereInATest(): void
/// ```
fn stop_here_in_a_test() -> std::io::Result<()> {
    // What:     `as_deref` reads the optional owned text as an optional borrowed one, which `match` compares.
    // Why:      A release build answers `None` for every switch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (testOnlyText('CLI_GIT_TEST_ONLY_POINTER_WRITE_STOPS')) { ... }
    // ```
    match test_only_switches::text("CLI_GIT_TEST_ONLY_POINTER_WRITE_STOPS").as_deref() {
        Some("full-disk") => return Err(std::io::Error::from_raw_os_error(libc::ENOSPC)),
        // `unsafe` marks the calls into C that end this very process at once, with nothing run after them.
        Some("dies") => unsafe {
            libc::kill(libc::getpid(), libc::SIGKILL);
        },
        _ => {}
    }
    return Ok(());
}
