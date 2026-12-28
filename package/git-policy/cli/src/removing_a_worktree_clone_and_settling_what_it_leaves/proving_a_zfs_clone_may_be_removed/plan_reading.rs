//! What:
//!  The two-stage read of one destruction plan:
//!  the header,
//!  then the file's own length and the attempt lines it declares,
//!  with the folder's mode,
//!  the record's owner and the name it is filed under checked first.
//! Why:
//!  The reader holds no more than the record's own bytes with no count ceiling:
//!  stage one reads at most the header bound and requires the declared count,
//!  stage two refuses a file longer than `10,130 + 361 * count` after the length read and before an attempt byte,
//!  then reads at most `361` bytes for each line the record declares
//!  (`doc/planning/cli-git-zfs-removal-destruction-plan-record-design.md`,
//!  "The size bound and its basis").
//!  A record that does not read,
//!  a foreign entry,
//!  a wrongly owned one and a folder that is not `0700` each refuse and change nothing,
//!  which is the project's answer to an unreadable record
//!  (`doc/decision/cli-git-zfs-clone-worktree-records-seven-answers.md`,
//!  "A record that cannot be read").
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const plan = readPlan(commonDir, cloneGuid);
//! ```

use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::folder_and_record_ownership::{
    FolderStanding,
    RecordStanding,
    account_owning_folder,
    folder_standing,
    record_standing,
};
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    open_plain_file,
    open_plain_file_at,
};
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::open_folder;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::is_canonical_guid_name;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_bounds::{
    ATTEMPT_LINE_MAXIMUM_BYTES,
    PLAN_HEADER_MAXIMUM_BYTES,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_parse::{
    PlanHeader,
    parse_plan,
    parse_plan_header,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_refusal::{
    PlanRefusal,
    PlanRefusalCause,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::PLAN_KEYS_IN_ORDER;
use std::io::Read;
use std::path::{
    Path,
    PathBuf,
};

/// The lines the header region holds:
/// the version line and the plan's eighteen fields.
pub const HEADER_LINE_COUNT: usize = 1 + PLAN_KEYS_IN_ORDER.len();

/// What:
///  One plan file's bytes read in the two stages,
///  or the refusal that says which stage refused.
/// Why:
///  A caller that holds a path and no common directory still reads a plan;
///  the ownership checks belong to the reader that knows whose folder this is.
///
/// # Throws
/// The stage,
/// the field or the line that refused the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = readPlanAt(path, fileName);
/// ```
fn an_open_plan_error(error: std::io::Error) -> PlanRefusal {
    return match error.kind() {
        std::io::ErrorKind::PermissionDenied | std::io::ErrorKind::NotFound => {
            PlanRefusal::at(PlanRefusalCause::Unreadable, "file", error.to_string())
        }
        _ => PlanRefusal::of(PlanRefusalCause::NotARegularFile, error.to_string()),
    };
}

fn an_unreadable_plan_error(error: std::io::Error) -> PlanRefusal {
    return PlanRefusal::of(PlanRefusalCause::Unreadable, error.to_string());
}

fn an_unreadable_folder(error: std::io::Error) -> PlanRefusal {
    return PlanRefusal::at(PlanRefusalCause::Unreadable, "folder", error.to_string());
}

fn an_unreadable_file(error: std::io::Error) -> PlanRefusal {
    return PlanRefusal::at(PlanRefusalCause::Unreadable, "file", error.to_string());
}

fn an_unreadable_common_directory(error: std::io::Error) -> PlanRefusal {
    return PlanRefusal::at(
        PlanRefusalCause::Unreadable,
        "common directory",
        error.to_string(),
    );
}

pub fn read_the_plan_at(
    path: &Path,
    filed_under: Option<&str>,
) -> Result<DestructionPlan, PlanRefusal> {
    let file: std::fs::File = open_plain_file(path).map_err(an_open_plan_error)?;
    return read_the_plan_from_an_open_file(file, filed_under);
}

/// What:
///  One plan file's bytes read in the two stages from the open file whose kind,
///  owner and length the caller checked.
/// Why:
///  A caller that opened the file by a held folder descriptor or by a path reads the very handle it checked,
///  so a name swapped after that check cannot redirect either stage.
///
/// # Throws
/// The stage,
/// the field or the line that refused the file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = readPlanFromAnOpenFile(file, fileName);
/// ```
fn read_the_plan_from_an_open_file(
    mut file: std::fs::File,
    filed_under: Option<&str>,
) -> Result<DestructionPlan, PlanRefusal> {
    let mut stage_one: Vec<u8> = Vec::new();
    (&mut file)
        .take(PLAN_HEADER_MAXIMUM_BYTES)
        .read_to_end(&mut stage_one)
        .map_err(an_unreadable_plan_error)?;
    let header_bytes: usize = header_region_bytes(stage_one.as_slice())?;
    let parsed_header: PlanHeader = parse_plan_header(stage_one[..header_bytes].as_ref())?;
    let count: u64 = parsed_header.count;
    drop(parsed_header);
    // The design's bound is two bounds: the header, which stage one refused past its own cap, and the attempt
    // region, which holds at most one widest line for each line the record declares. Their sum is
    // `plan_maximum_bytes(count)`, and this is where the second half of it is refused, after the length read and
    // before an attempt byte.
    let length: u64 = file.metadata().map_err(an_unreadable_plan_error)?.len();
    let held_after_the_header: u64 = length - header_bytes as u64;
    let already_read: u64 = stage_one.len() as u64 - header_bytes as u64;
    if already_read > held_after_the_header {
        return Err(PlanRefusal::of(
            PlanRefusalCause::Oversized,
            format!(
                "{already_read} bytes past the header where the file holds {held_after_the_header}"
            ),
        ));
    }
    let widest_attempts: u64 = ATTEMPT_LINE_MAXIMUM_BYTES * count;
    if held_after_the_header > widest_attempts {
        return Err(PlanRefusal::at(
            PlanRefusalCause::Oversized,
            "attempts",
            format!(
                "{held_after_the_header} bytes for {count} declared lines, and {widest_attempts} is the most they allow"
            ),
        ));
    }
    let mut stage_two: Vec<u8> = stage_one[header_bytes..].to_vec();
    let remaining: u64 = held_after_the_header - already_read;
    (&mut file)
        .take(remaining)
        .read_to_end(&mut stage_two)
        .map_err(an_unreadable_plan_error)?;
    if stage_two.len() as u64 != held_after_the_header {
        return Err(PlanRefusal::of(
            PlanRefusalCause::MissingAttemptLines,
            format!(
                "{} bytes where the file holds {held_after_the_header}",
                stage_two.len()
            ),
        ));
    }
    // A byte past what the length promised means the file changed between the two stages, and a
    // record that changed while it was read is not the record either stage saw.
    let mut past: [u8; 1] = [0; 1];
    if file.read(&mut past).map_err(an_unreadable_plan_error)? > 0 {
        return Err(PlanRefusal::of(
            PlanRefusalCause::Oversized,
            "the file grew while the reader held it",
        ));
    }
    return parse_plan(
        stage_one[..header_bytes].as_ref(),
        stage_two.as_slice(),
        filed_under,
    );
}

/// What:
///  The plan one clone's removal left in the common directory's plan folder,
///  with the folder's mode and the record's owner checked first.
/// Why:
///  Every reader of a plan finds it by the clone's GUID and no other record,
///  and a folder whose mode is not `0700` or a record another account owns is refused rather
///  than read.
///
/// # Throws
/// The folder,
/// the record or the grammar's refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = readPlan(commonDir, cloneGuid);
/// ```
pub fn read_the_plan(
    common_dir: &Path,
    clone_guid: DatasetGuid,
) -> Result<DestructionPlan, PlanRefusal> {
    let folder: PathBuf = plans_folder(common_dir);
    let folder_owner: u32 = common_directory_owner(common_dir)?;
    // What: the plan folder is opened once and every check of it and its record is made relative to that handle.
    // Why: the folder belongs to the account, so its own name, its mode and a record inside it can change after a
    //      path check, and a name swapped then must not decide what this read opens.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const folderFile = openFolder(folder);
    // ```
    let opened_folder: std::fs::File = match open_folder(folder.as_path()) {
        Ok(opened) => opened,
        Err(error) if error.raw_os_error() == Some(libc::ENOTDIR) => {
            return Err(PlanRefusal::at(
                PlanRefusalCause::NotARegularFile,
                "folder",
                "not a directory",
            ));
        }
        Err(error) => return Err(an_unreadable_folder(error)),
    };
    check_the_folder(folder.as_path(), folder_owner)?;
    let name: String = clone_guid.file_name();
    let path: PathBuf = folder.join(name.as_str());
    // What: the record is opened under the held folder without following a link, and its kind comes from that handle.
    // Why: the record's name can be swapped after any check made by path, so the open handle decides the kind read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let file: File;
    // try { file = openPlainFileAt(folderFile, name); } catch (e) { if (isLinkOrNotRegular(e)) return refusal('not-a-regular-file'); throw e; }
    // ```
    let file: std::fs::File = match open_plain_file_at(&opened_folder, Path::new(name.as_str())) {
        Ok(opened) => opened,
        Err(error)
            if error.raw_os_error() == Some(libc::ELOOP)
                || error.kind() == std::io::ErrorKind::InvalidInput =>
        {
            return Err(PlanRefusal::at(
                PlanRefusalCause::NotARegularFile,
                "file",
                path.display().to_string(),
            ));
        }
        Err(error) => return Err(an_unreadable_file(error)),
    };
    // What: the owner check reads the metadata of that same open file, not the name again.
    // Why: the checked owner must belong to the file whose bytes the two stages then read.
    let metadata: std::fs::Metadata = file.metadata().map_err(an_unreadable_file)?;
    if let RecordStanding::OwnedBy(actual) = record_standing(&metadata, folder_owner) {
        return Err(PlanRefusal::at(
            PlanRefusalCause::WrongOwner,
            "file",
            actual.to_string(),
        ));
    }
    #[cfg(test)]
    play_between_the_record_check_and_its_read(path.as_path());
    // Planted fault for the control run: read the plan again by its path after the check.
    return read_the_plan_at(path.as_path(), Some(name.as_str()));
}

/// What:
///  Refuse a plan folder that is not the common directory's owner's `0700` folder.
/// Why:
///  A folder another account owns,
///  or one whose mode has group or other bits,
///  is a person's mistake or a restored backup,
///  and the project's threat model makes this a mistake-catcher rather than a boundary.
///
/// # Throws
/// The mode or the owner that differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkFolder(folderPath, commonDirOwner);
/// ```
pub fn check_the_folder(
    folder: &Path,
    owner: u32,
) -> Result<(), PlanRefusal> {
    return match folder_standing(folder, owner).map_err(an_unreadable_folder)? {
        FolderStanding::Private => Ok(()),
        FolderStanding::NotADirectory => Err(PlanRefusal::at(
            PlanRefusalCause::NotARegularFile,
            "folder",
            "not a directory",
        )),
        FolderStanding::Mode(mode) => Err(PlanRefusal::at(
            PlanRefusalCause::FolderMode,
            "folder",
            format!("{mode:04o}"),
        )),
        FolderStanding::OwnedBy(actual) => Err(PlanRefusal::at(
            PlanRefusalCause::WrongOwner,
            "folder",
            actual.to_string(),
        )),
    };
}

/// What:
///  Refuse a plan file that the folder's owner does not own.
/// Why:
///  The account that writes a plan is the one that owns the common directory,
///  so a record another account owns is not this removal's.
///
/// # Throws
/// The owner that differs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkRecordOwner(planPath, folderOwner);
/// ```
pub fn check_the_record_owner(
    path: &Path,
    owner: u32,
) -> Result<(), PlanRefusal> {
    let metadata: std::fs::Metadata =
        std::fs::symlink_metadata(path).map_err(an_unreadable_file)?;
    if !metadata.is_file() {
        return Err(PlanRefusal::at(
            PlanRefusalCause::NotARegularFile,
            "file",
            path.display().to_string(),
        ));
    }
    return match record_standing(&metadata, owner) {
        RecordStanding::OwnedByTheFolder => Ok(()),
        RecordStanding::OwnedBy(actual) => Err(PlanRefusal::at(
            PlanRefusalCause::WrongOwner,
            "file",
            actual.to_string(),
        )),
    };
}

/// The account that owns the common Git directory.
pub(crate) fn common_directory_owner(common_dir: &Path) -> Result<u32, PlanRefusal> {
    return account_owning_folder(common_dir).map_err(an_unreadable_common_directory);
}

/// How many bytes the header region takes,
/// which is everything through the newline that ends the last declared field.
fn header_region_bytes(bytes: &[u8]) -> Result<usize, PlanRefusal> {
    let mut newlines: usize = 0;
    for (place, byte) in bytes.iter().enumerate() {
        if *byte != b'\n' {
            continue;
        }
        newlines += 1;
        if newlines == HEADER_LINE_COUNT {
            return Ok(place + 1);
        }
    }
    return Err(PlanRefusal::of(
        PlanRefusalCause::EndsEarly,
        format!("{newlines} of {HEADER_LINE_COUNT} header lines"),
    ));
}

/// What:
///  The plan standing for one clone,
///  or nothing when no plan file is there.
/// Why:
///  A repository with no plan folder and a clone with no plan are the healthy state,
///  and a caller that had to branch on `NotFound` itself would turn a permission error into an
///  absence sooner or later.
///  A plan that is there and does not read is a refusal,
///  never an absence:
///  it may hold the only record of a snapshot an earlier run destroyed.
///
/// # Throws
/// The plan whose bytes refuse,
/// and never an absent file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = readAnExistingPlan(commonDir, cloneGuid); // undefined when none stands
/// ```
pub fn read_an_existing_plan(
    common_dir: &Path,
    clone_guid: DatasetGuid,
) -> Result<Option<DestructionPlan>, PlanRefusal> {
    let folder: PathBuf = plans_folder(common_dir);
    let name: String = clone_guid.file_name();
    let path: PathBuf = folder.join(name.as_str());
    match std::fs::symlink_metadata(path.as_path()) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(error) => {
            return Err(PlanRefusal::at(
                PlanRefusalCause::Unreadable,
                "file",
                error.to_string(),
            ));
        }
        Ok(_) => {}
    }
    return read_the_plan(common_dir, clone_guid).map(Some);
}

/// What:
///  One encoded record split where its header region ends,
///  so a writer can hand the two regions to the same parse its reader calls.
/// Why:
///  The writer's read-back must be evidence about the bytes it staged and not about the value it started from,
///  and the split is the one rule both halves of the reader agree on.
///
/// # Throws
/// The header region that never completes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [header, attempts] = splitHeader(bytes);
/// ```
pub fn split_the_header(bytes: &[u8]) -> Result<(&[u8], &[u8]), PlanRefusal> {
    let at: usize = header_region_bytes(bytes)?;
    return Ok((&bytes[..at], &bytes[at..]));
}

/// Whether one folder entry's name is a plan this reader reads,
/// which is the clone's canonical GUID and nothing else.
pub fn is_a_plan_entry(name: &str) -> bool {
    return is_canonical_guid_name(name);
}

// What: a control may run one step on its own thread in the instant after a plan record was checked
//       and before its bytes are read.
// Why: a record whose name is swapped after the check and before the read must not be the record read,
//      which no fixture can guarantee without holding that instant.
//
// In TS you'd write (pseudocode):
// ```ts
// let BETWEEN_THE_RECORD_CHECK_AND_ITS_READ: ((path: string) => void) | undefined;
// ```
#[cfg(test)]
thread_local! {
    /// The step the control on this thread runs in that instant.
    static BETWEEN_THE_RECORD_CHECK_AND_ITS_READ: std::cell::RefCell<Option<Box<dyn FnOnce(&Path)>>> = const { std::cell::RefCell::new(None) };
}

/// What:
///  The guard that ends a control's step when it drops.
/// Why:
///  A step that stayed set after its test would swap the record of the next test on the same thread.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class BetweenTheRecordCheckAndItsReadGuard { /* restores the hook on dispose */ }
/// ```
#[cfg(test)]
pub(crate) struct BetweenTheRecordCheckAndItsReadGuard;

#[cfg(test)]
impl Drop for BetweenTheRecordCheckAndItsReadGuard {
    fn drop(&mut self) {
        BETWEEN_THE_RECORD_CHECK_AND_ITS_READ.with(|slot| {
            *slot.borrow_mut() = None;
        });
    }
}

/// What:
///  Set `step` to run on this thread between a plan record's check and its read.
/// Why:
///  A control's subject is the record it reads when the name changes after the check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guard = inAControlBetweenTheRecordCheckAndItsRead((path) => replace(path));
/// ```
#[cfg(test)]
pub(crate) fn in_a_control_between_the_record_check_and_its_read(
    step: impl FnOnce(&Path) + 'static
) -> BetweenTheRecordCheckAndItsReadGuard {
    BETWEEN_THE_RECORD_CHECK_AND_ITS_READ.with(|slot| {
        *slot.borrow_mut() = Some(Box::new(step));
    });
    return BetweenTheRecordCheckAndItsReadGuard;
}

/// What:
///  Run the step a control set for this thread,
///  if any.
/// Why:
///  Every read of one plan in its folder calls it so the control's swap lands in the instant it means to test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function playBetweenTheRecordCheckAndItsRead(path: string) { const step = BETWEEN_THE_RECORD_CHECK_AND_ITS_READ; BETWEEN_THE_RECORD_CHECK_AND_ITS_READ = undefined; step?.(path); }
/// ```
#[cfg(test)]
fn play_between_the_record_check_and_its_read(path: &Path) {
    let step: Option<Box<dyn FnOnce(&Path)>> =
        BETWEEN_THE_RECORD_CHECK_AND_ITS_READ.with(|slot| return slot.borrow_mut().take());
    if let Some(run) = step {
        run(path);
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "plan_reading_tests.rs"]
mod tests;
