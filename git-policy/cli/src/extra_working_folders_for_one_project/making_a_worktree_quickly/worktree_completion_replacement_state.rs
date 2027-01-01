//! What:
//!  What the worktree file at a destination carries that its replacement must keep,
//!  and the checks that judge the file the exchange displaced after the swap.
//! Why:
//!  A replacement either carries every permission bit,
//!  owner,
//!  group and extended attribute the file had,
//!  or it is not installed at all,
//!  and the exchange leaves the displaced file readable so its identity,
//!  attributes and bytes can be compared with the inspection that started the replacement.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = keptOfDestination(destination, identity);
//! const displacedWasTheCheckedFile = displacedIsTheCheckedFile(prepared, identity, kept, original);
//! ```

/// Diagnostics.
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// The plain-file reader that opens without blocking and refuses anything but a regular file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readPlainFile } from './waiting/.../plain_file';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::read_plain_file;
/// The extended attributes a file carries outside its bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attributesOf } from './direct_fix_install_attributes';
/// ```
use crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_attributes::attributes_of;
/// The file's complete permission bits,
/// owner,
/// group and extended attributes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Kept } from './direct_fix_install_writes';
/// ```
use crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_writes::Kept;
/// The identity fields of an inspected worktree copy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WorktreeFileIdentity, identityOf, isConflictError, linkCount } from './worktree_completion_file_inspection';
/// ```
/// The identity of an unchanged worktree copy and its reading from metadata.
use crate::waits_logs_names_and_checksums_used_everywhere::the_identity_of_a_file_on_disk::file_identity::{
    WorktreeFileIdentity,
    identity_of,
};
/// The checks and counts of an inspected worktree copy.
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_completion_file_inspection::{
    is_conflict_error,
    link_count,
};
/// `Path` is a borrowed filesystem path.
use std::path::Path;

// What: A control's step between the last look and the exchange, where an editor may save.
// Why:  A save in that seam cannot be provoked without a step there; nothing outside the tests sets it.
//
// In TS you'd write (pseudocode):
// ```ts
// // if (test) beforeExchange.push((destination) => { ... });
// ```
#[cfg(test)]
thread_local! {
    // The control's step, if one is running on this thread.
    pub(crate) static BETWEEN_LAST_LOOK_AND_EXCHANGE: std::cell::RefCell<Option<Box<dyn FnMut(&Path)>>> = const { std::cell::RefCell::new(None) };
    // Whether a control makes the filesystem refuse an exchange on this thread.
    pub(crate) static THE_FILESYSTEM_REFUSES_EXCHANGE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    // Whether a control makes the replacement carry an attribute this account cannot set on this thread.
    pub(crate) static THE_ACCOUNT_CANNOT_SET_AN_ATTRIBUTE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// What:
///  Run the control's step between the last look and the exchange,
///  when a control is running.
/// Why:
///   The production path has no step here,
///  and the exchange stays adjacent to the look it follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // betweenLastLookAndExchange.forEach((step) => step(destination));
/// ```
pub(crate) fn between_last_look_and_exchange(destination: &Path) {
    #[cfg(test)]
    {
        BETWEEN_LAST_LOOK_AND_EXCHANGE.with(|hook| {
            let mut borrowed = hook.borrow_mut();
            if let Some(step) = borrowed.as_mut() {
                step(destination);
            }
        });
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(test))]
    {
        let _ = destination;
    }
}

/// What:
///  Whether a control makes this thread's exchange fail as a filesystem without exchange does.
/// Why:
///  No filesystem of the test host refuses an exchange,
///  so a control states that refusal on the thread it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return THE_FILESYSTEM_REFUSES_EXCHANGE.get();
/// ```
pub(crate) fn filesystem_refuses_exchange() -> bool {
    #[cfg(test)]
    {
        return THE_FILESYSTEM_REFUSES_EXCHANGE.with(|flag| return flag.get());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(test))]
    {
        return false;
    }
}

/// What:
///  Whether a control makes this thread's replacement carry an attribute its account may not set.
/// Why:
///  An attribute this account can set on the original can also be set on its replacement,
///  so a control states the refusal the kernel would give on the thread it runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // return THE_ACCOUNT_CANNOT_SET_AN_ATTRIBUTE.get();
/// ```
fn account_cannot_set_an_attribute() -> bool {
    #[cfg(test)]
    {
        return THE_ACCOUNT_CANNOT_SET_AN_ATTRIBUTE.with(|flag| return flag.get());
    }
    // UNTESTED ON WINDOWS: no gate compiles or runs this branch (the crate does not build for Windows; README, Requirements).
    #[cfg(not(test))]
    {
        return false;
    }
}

/// What:
///  What the file at `destination` carries that its replacement must keep,
///  or nothing when the copy is no longer the one the inspection read.
/// Why:
///  A replacement gets the original's permission bits,
///  owner,
///  group and extended attributes,
///  or it is not installed at all;
///  a copy that moved since the inspection is kept rather than read again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keptOfDestination(destination, identity): Kept | undefined;
/// ```
pub(crate) fn kept_of_destination(
    destination: &Path,
    identity: &WorktreeFileIdentity,
) -> Result<Option<Kept>, std::io::Error> {
    let described: std::fs::Metadata = match std::fs::symlink_metadata(destination) {
        Ok(found) => found,
        // A copy already gone is the conflict the last look reports; the prepared file still tries the directory so a missing one fails as before.
        Err(error) if is_conflict_error(&error) => {
            return Ok(Some(Kept {
                mode: identity.mode,
                uid: identity.uid,
                gid: identity.gid,
                attributes: Vec::new(),
            }));
        }
        Err(error) => return Err(error),
    };
    // What: Whether the name still holds the plain single-name file the inspection identified.
    // Why:  A copy that changed before the replacement was prepared is kept without preparing one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!plain(described) || identityOf(described) !== identity) return undefined;
    // ```
    if !described.file_type().is_file()
        || link_count(&described) != 1
        || identity_of(&described) != *identity
    {
        return Ok(None);
    }
    // What: The permission bits and owner the replacement starts with, before the attributes go on.
    // Why:  `Kept::of` keeps every mode bit including the special ones and both account numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = Kept.of(described);
    // ```
    let mut kept: Kept = Kept::of(&described);
    // What: Every extended attribute the original lists,
    // including its access-control list where the system stores one as an attribute.
    // Why:  Attribute data exists in no commit, so a replacement must carry exactly the original's or stay uninstalled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // kept.attributes = attributesOf(destination);
    // ```
    match attributes_of(
        destination,
        "reading the worktree file's extended attributes",
    ) {
        Ok(found) => kept.attributes = found,
        Err(detail) => {
            debug(
                "replaceWorktreeFile",
                format!(
                    "the worktree copy of {} was kept because its attributes could not be read: {detail}",
                    destination.display()
                )
                .as_str(),
            );
            return Ok(None);
        }
    }
    // What: A control's impossible attribute, from a namespace no account may set.
    // Why:  Carrying it makes `write_new` refuse the replacement, which is the state the account meets when a real attribute may not be set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (testFlag) kept.attributes.push({ name: 'bogus.never', value: 'x' });
    // ```
    if account_cannot_set_an_attribute() {
        use crate::running_every_check_in_order::the_built_in_policies::direct_fix_install_attributes::Attribute;
        kept.attributes.push(Attribute {
            name: b"bogus.never".to_vec(),
            value: b"x".to_vec(),
        });
    }
    return Ok(Some(kept));
}

/// What:
///  Whether the file now at `prepared` is the unchanged copy the inspection read,
///  its bytes,
///  permission bits,
///  owner,
///  group and extended attributes included.
/// Why:
///  The exchange put the replacement at the destination,
///  and the file it displaced is read here to tell an untouched original from an editor's save;
///  a rename updates the change time,
///  so the check compares the modification time and never the change time the exchange itself set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function displacedIsTheCheckedFile(prepared, identity, kept, original): boolean;
/// ```
pub(crate) fn displaced_is_the_checked_file(
    prepared: &Path,
    identity: &WorktreeFileIdentity,
    kept: &Kept,
    original: Option<&[u8]>,
) -> bool {
    let Ok(described) = std::fs::symlink_metadata(prepared) else {
        return false;
    };
    if !described.file_type().is_file() || link_count(&described) != 1 {
        return false;
    }
    // What: The fields the exchange can change, compared with the inspection's record.
    // Why:  A new inode, size, mode, owner or group means an editor replaced or changed the copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = identityOf(described); if (now.device !== identity.device || now.inode !== identity.inode || now.modified !== identity.modified || now.size !== identity.size || now.mode !== identity.mode || now.uid !== identity.uid || now.gid !== identity.gid) return false;
    // ```
    let now: WorktreeFileIdentity = identity_of(&described);
    if now.device != identity.device
        || now.inode != identity.inode
        || now.modified != identity.modified
        || now.size != identity.size
        || now.mode != identity.mode
        || now.uid != identity.uid
        || now.gid != identity.gid
    {
        return false;
    }
    // What: What the displaced file carries outside its bytes, compared with the original's list.
    // Why:  An attribute or access-control list changed at the seam is the person's work too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const actual = Kept.of(described); actual.attributes = attributesOf(prepared); if (!actual.sameAs(kept)) return false;
    // ```
    let mut actual: Kept = Kept::of(&described);
    match attributes_of(
        prepared,
        "reading the displaced worktree file's extended attributes",
    ) {
        Ok(found) => actual.attributes = found,
        Err(_detail) => return false,
    }
    if !actual.same_as(kept) {
        return false;
    }
    // What: Whether the displaced bytes are the exact input the inspection read,
    // read through the non-blocking plain-file reader no longer than that input.
    // Why:  The check catches a same-size write whose time the filesystem kept coarse,
    // and a named pipe swapped in at the temporary name must not hold it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = original === undefined ? undefined : readPlainFile(prepared, BigInt(original.length));
    // if (original !== undefined && (found === undefined || !equal(found, original))) return false;
    // ```
    if let Some(expected) = original {
        let limit: u64 = expected.len() as u64;
        let Ok(found) = read_plain_file(prepared, limit) else {
            return false;
        };
        if found.as_slice() != expected {
            return false;
        }
    }
    return true;
}

/// What:
///  Whether the file now at `prepared` still holds exactly the replacement this call wrote.
/// Why:
///  After an exchange back,
///  a write through the destination path may have reached the replacement;
///  such bytes are kept rather than removed with the temporary name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function preparedIsOurReplacement(prepared, bytes, kept): boolean;
/// ```
pub(crate) fn prepared_is_our_replacement(
    prepared: &Path,
    bytes: &[u8],
    kept: &Kept,
) -> bool {
    let Ok(described) = std::fs::symlink_metadata(prepared) else {
        return false;
    };
    if !described.file_type().is_file() {
        return false;
    }
    let mut actual: Kept = Kept::of(&described);
    match attributes_of(
        prepared,
        "reading the exchanged replacement's extended attributes",
    ) {
        Ok(found) => actual.attributes = found,
        Err(_detail) => return false,
    }
    if !actual.same_as(kept) {
        return false;
    }
    // What: Read the exchanged temporary through the non-blocking plain-file reader,
    // no longer than this call's replacement.
    // Why:  A named pipe at the temporary name must not hold the removal,
    // and a longer file cannot be the replacement this call wrote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const found = readPlainFile(prepared, BigInt(bytes.length));
    // return found !== undefined && equal(found, bytes);
    // ```
    let limit: u64 = bytes.len() as u64;
    let Ok(found) = read_plain_file(prepared, limit) else {
        return false;
    };
    return found.as_slice() == bytes;
}
