//! What:
//!  The add's read of the removal's destruction-plan folder:
//!  it finds the plan that names the clone the add is about to fill,
//!  and answers what that plan records about its own head destroy and its snapshot attempts.
//! Why:
//!  An add that closed its binding over a standing plan would leave the plan with no clone,
//!  no binding and no command,
//!  and the plan is the record of what a refused removal had already destroyed
//!  (`doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  `V24`;
//!  the project kept the choice on 2026-11-23 and builds the read in step 10).
//!  The person who meets a standing plan reads the one command that ends it,
//!  which the plan's head word and the clone the pool can find decide
//!  (`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
//!  choice 2C),
//!  so this reader answers those two fields and the add's own stop picks the
//!  command from them (`extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_plan_stop`).
//!  The plan grammar is the plan design's
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The grammar"),
//!  and this reader asks only the fields the refusal and its command need:
//!  the clone's two identities,
//!  the head word,
//!  and whether every attempt line still says `planned`.
//!  A plan it cannot read refuses too,
//!  because nothing proves that plan does not name this clone.
//!  The folder's file-name rule is this file's,
//!  and the removal's plan reader calls it rather than repeating it,
//!  so one grammar's plans are found one way.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const found = thePlanNamingTheClone(commonDir, cloneGuid, cloneDataset);
//! ```

use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::add_state_commands::PlanHeadWord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_file_read::read_a_plan_file;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_record_fields_read::{
    ThePlansRecordedFields,
    names_the_clone,
    read_the_plan_fields,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::folder_and_record_ownership::{
    FolderStanding,
    account_owning_folder,
    folder_standing,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names,
    open_folder,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The first line every plan of this route carries,
/// which names its grammar and its version.
///
/// Why:
///  A file under a clone's GUID that does not carry it is not a plan this add can read,
///  and nothing proves such a file does not name this clone.
pub const PLAN_HEADER: &str =
    "# monochromatic-git-policy-cli zfs worktree clone destruction plan, version 1";

/// Whether a byte is an ASCII decimal digit.
fn is_decimal_byte(byte: u8) -> bool {
    return byte.is_ascii_digit();
}

/// What:
///  Whether one entry's name is a clone's canonical numeric dataset GUID,
///  which is the plan's key and file name.
/// Why:
///  The plan's grammar is one grammar across the add,
///  the removal and the later steps that read a plan,
///  so this is the route's only GUID-name check:
///  the name reader in
///  `removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_name` calls it rather than repeating it
///  (plan step 10's binding record;
///  `doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
///  "The key,
///  and why it is the clone's GUID").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isCanonicalGuidName = (name: string) => /^(0|[1-9][0-9]{0,19})$/.test(name);
/// ```
pub fn is_canonical_guid_name(name: &str) -> bool {
    if name.is_empty() || name.len() > 20 || (name.len() > 1 && name.starts_with('0')) {
        return false;
    }
    return name.bytes().all(is_decimal_byte);
}

/// What:
///  One readable plan that names the clone this add would fill,
///  with the parts of its record the add's stop reads.
/// Why:
///  The person's next command follows from the plan's head word and the clone the pool can find,
///  and the cancel command is named beside it only where the plan witnesses nothing destroyed,
///  so the stop needs the recorded clone's two identities,
///  its head word and whether every attempt line still says `planned`
///  (`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
///  choice 2C).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type APlanThatNamesTheClone = { plan: string; cloneDataset: string; cloneGuid: string; head: PlanHeadWord; everyTuplePlanned: boolean; unmountNonce: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct APlanThatNamesTheClone {
    /// The plan file.
    pub plan: PathBuf,
    /// The clone's dataset name as the plan records it,
    /// which is the name the pool's copy would answer under.
    pub clone_dataset: String,
    /// The clone's own GUID as the plan records it,
    /// which is the identity a child of the container carries.
    pub clone_guid: DatasetGuid,
    /// The plan's head word,
    /// which is the state of the clone's own destroy.
    pub head: PlanHeadWord,
    /// Whether every attempt line the plan holds still says `planned`,
    /// so the plan witnesses nothing destroyed.
    pub every_tuple_planned: bool,
    /// The nonce of the unmount request the plan's removal verified.
    pub unmount_nonce: String,
}

/// What:
///  Why a file in the plan folder could not be read as a plan.
/// Why:
///  A plan that cannot be read may name this clone,
///  and refusing changes nothing,
///  which is the same answer the design gives an unreadable record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlanUnreadable = { plan: string; sentence: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlanUnreadable {
    /// The plan file,
    /// or the folder when the folder itself could not be listed.
    pub plan: PathBuf,
    /// The sentence a person reads.
    pub sentence: String,
}

/// What:
///  The plan that names the clone this add would fill,
///  or nothing when the folder holds none,
///  or the file that could not be read as a plan.
/// Why:
///  This is the add's only read of another design's folder,
///  made to refuse and for nothing else:
///  it acts on no plan and removes none,
///  and it answers the plan rather than a sentence because the command the person reads needs the pool as well
///  (`extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_plan_stop`).
///  A folder that is absent holds no plan,
///  and a folder that cannot be listed refuses,
///  because nothing then proves no plan names this clone.
///
/// # Errors
/// The plan that could not be read,
/// with the sentence the add prints before it changes anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const found = thePlanNamingTheClone(commonDir, cloneGuid, cloneDataset); // undefined when none stands
/// ```
pub fn the_plan_naming_the_clone(
    common_dir: &Path,
    clone_guid: Option<DatasetGuid>,
    clone_dataset: &str,
) -> Result<Option<APlanThatNamesTheClone>, PlanUnreadable> {
    let folder: PathBuf = super::registration_home::plans_folder(common_dir);
    let opened_folder: std::fs::File = match open_folder(folder.as_path()) {
        Ok(opened) => opened,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(a_folder_that_could_not_be_listed(
                folder.as_path(),
                format!("the plan folder could not be listed ({error})").as_str(),
            ));
        }
    };
    let folder_owner: u32 = match account_owning_folder(common_dir) {
        Ok(owner) => owner,
        Err(error) => {
            return Err(a_folder_that_could_not_be_listed(
                folder.as_path(),
                format!("the plan folder's owner could not be read ({error})").as_str(),
            ));
        }
    };
    let standing: FolderStanding = match folder_standing(folder.as_path(), folder_owner) {
        Ok(standing) => standing,
        Err(error) => {
            return Err(a_folder_that_could_not_be_listed(
                folder.as_path(),
                format!("the plan folder could not be listed ({error})").as_str(),
            ));
        }
    };
    match standing {
        FolderStanding::Private => {}
        FolderStanding::NotADirectory => {
            return Err(a_folder_that_could_not_be_listed(
                folder.as_path(),
                "the plan folder is not a directory",
            ));
        }
        FolderStanding::Mode(mode) => {
            return Err(a_folder_that_could_not_be_listed(
                folder.as_path(),
                format!("the plan folder's mode is {mode:04o} rather than 0700").as_str(),
            ));
        }
        FolderStanding::OwnedBy(actual) => {
            return Err(a_folder_that_could_not_be_listed(
                folder.as_path(),
                format!(
                    "the plan folder belongs to account {actual} rather than account {folder_owner}"
                )
                .as_str(),
            ));
        }
    }
    let names: Vec<OsString> = match entry_names(&opened_folder) {
        Ok(names) => names,
        Err(error) => {
            return Err(a_folder_that_could_not_be_listed(
                folder.as_path(),
                format!("the plan folder could not be listed ({error})").as_str(),
            ));
        }
    };
    for name in names {
        if name.as_os_str().as_encoded_bytes().starts_with(b".") {
            continue;
        }
        let Some(name_text) = name.to_str() else {
            continue;
        };
        // The plan's key is the clone's GUID, and its name is that key:
        // every other entry is foreign, reported by `doctor` and read by nobody here.
        if !is_canonical_guid_name(name_text) {
            continue;
        }
        let path: PathBuf = folder.join(name_text);
        // A plan filed under this clone's own GUID is this clone's whatever its fields say,
        // so the key decides before any field is compared.
        let by_its_key: bool = match clone_guid {
            Some(guid) => name_text == guid.file_name(),
            None => false,
        };
        let bytes: Vec<u8> = read_a_plan(&opened_folder, name_text, path.as_path(), folder_owner)?;
        if !by_its_key && !names_the_clone(bytes.as_slice(), clone_guid, clone_dataset) {
            continue;
        }
        return Ok(Some(what_the_plan_records(
            path.as_path(),
            bytes.as_slice(),
        )?));
    }
    return Ok(None);
}

/// What:
///  The refusal of a plan folder this reader could not list.
/// Why:
///  Nothing then proves that no plan names the clone,
///  so every cause gives one sentence that says what stood in the way and changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = { plan: folder, sentence: `${what}, so nothing proves no plan names this clone. Nothing was changed. Ways forward: fix the folder's access and run the command again.` };
/// ```
fn a_folder_that_could_not_be_listed(
    folder: &Path,
    what: &str,
) -> PlanUnreadable {
    return PlanUnreadable {
        plan: PathBuf::from(folder),
        sentence: format!(
            "{what}, so nothing proves no plan names this clone. Nothing was changed. Ways forward: fix the folder's access and run the command again."
        ),
    };
}

/// What:
///  The parts of one plan's record the add's stop reads,
///  from the bytes already proved to begin with the route's plan header.
/// Why:
///  The command a standing plan leaves the person follows from these four values alone,
///  so the parse stops at them and refuses the lines it cannot read,
///  because a plan this add cannot read is one nothing proves harmless.
///
/// # Errors
/// The sentence naming the field or the line that refused the plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = whatThePlanRecords(path, bytes); // throws the sentence for a field it cannot read
/// ```
fn what_the_plan_records(
    path: &Path,
    bytes: &[u8],
) -> Result<APlanThatNamesTheClone, PlanUnreadable> {
    let fields: ThePlansRecordedFields = match read_the_plan_fields(bytes) {
        Ok(fields) => fields,
        Err(what) => return Err(unreadable(path, what.as_str())),
    };
    // What:     `Ok(APlanThatNamesTheClone { .. })` builds the success variant
    //           of `Result`, wrapping the four values the stop reads.
    // Why:      Hand the add's stop a whole record, or one sentence saying
    //           which field refused it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { plan, cloneDataset: fields.cloneDataset, cloneGuid: fields.cloneGuid, head: fields.head, everyTuplePlanned: fields.everyTuplePlanned };
    // ```
    return Ok(APlanThatNamesTheClone {
        plan: PathBuf::from(path),
        clone_dataset: fields.clone_dataset,
        clone_guid: fields.clone_guid,
        head: fields.head,
        every_tuple_planned: fields.every_tuple_planned,
        unmount_nonce: fields.unmount_nonce,
    });
}

/// The sentence for a plan this reader cannot read,
/// which names the file and what the plan failed to say.
fn unreadable(
    path: &Path,
    what: &str,
) -> PlanUnreadable {
    return PlanUnreadable {
        plan: PathBuf::from(path),
        sentence: format!(
            "the plan at {} was not read as a plan: {what}. Nothing was changed. Ways forward: inspect the plan's file and run the command again.",
            path.display()
        ),
    };
}

/// What:
///  One plan's bytes from the open file read,
///  once the route's plan header has also been checked.
/// Why:
///  The open-file read proves the bytes came from the file whose kind,
///  owner and size were checked,
///  and this proves the bytes are one of this route's plans before its fields are parsed.
///
/// # Errors
/// The sentence that says why the plan was not read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const bytes = readAPlan(folder, name, path, folderOwner);
/// ```
fn read_a_plan(
    folder: &std::fs::File,
    name: &str,
    path: &Path,
    folder_owner: u32,
) -> Result<Vec<u8>, PlanUnreadable> {
    let bytes: Vec<u8> = match read_a_plan_file(folder, name, path, folder_owner) {
        Ok(bytes) => bytes,
        Err(what) => return Err(unreadable(path, what.as_str())),
    };
    if !bytes.starts_with(PLAN_HEADER.as_bytes()) {
        return Err(unreadable(
            path,
            "it does not begin with this route's plan header",
        ));
    }
    // What:     `Ok(bytes)` wraps the plan's bytes in the success variant of
    //           `Result`.
    // Why:      The caller parses the bytes this read proved to be one plan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return bytes;
    // ```
    return Ok(bytes);
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "plan_folder_read_tests.rs"]
mod tests;
