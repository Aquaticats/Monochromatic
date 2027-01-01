//! What:
//!  The durable claim on a stage container's name,
//! written before the container exists,
//!  and the cleanup of containers whose copy was interrupted before its journal was written.
//! Why:
//!  Staging a worktree's ignored state takes minutes and gigabytes,
//! and the journal is written only after it.
//!  A process killed in between (a signal,
//! the out-of-memory killer,
//! a power loss) leaves a stage nothing names.
//!  The claim names it first,
//! so the next recovery pass,
//! which skips every claim whose owner still runs,
//!  removes it with a notice instead of leaving it to fill the disk.
//!  Every step a command takes on a claim it wrote,
//!  and the release that removes it,
//!  are in `worktree_copy_stage_claim_held_by_a_command.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const claim = await claimStage({ commonDir, destinationRoot });
//! await stageIgnoredSnapshot({ stageContainer: claim.container, ... });
//! await createWorktreeCopyJournal(...);
//! await claim.release();
//! const notices = await reapAbandonedStages(commonDir);
//! ```

/// Import the order in which JavaScript sorts strings,
/// for a sort over names.
use monochromatic_javascript_text::by_javascript_order as by_js_order;

use crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    hex_of_path,
    text_in_one_line,
};
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::{
    OwedCopy,
    planned_record_with,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_atomic_write::{
    write_atomic,
    write_atomic_unsynced,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_error::{
    WorktreeCopyError,
    raw_failure,
    raw_failure_of,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_journal::{
    ensure_journal_root,
    journal_root,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_owner::{
    CopyOwner,
    current_copy_owner,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage::new_stage_container;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_held_by_a_command::StageClaim;
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_claim_record::{
    CONTAINER_HEX_PREFIX,
    OWNER_LINE_PREFIX,
};
use crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_maker_record::record_stage_maker;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
use std::path::{
    Path,
    PathBuf,
};

// The sidecar reads this name through `use super::*`, and the steps that take a binding now live in
// `worktree_copy_stage_claim_held_by_a_command.rs`, so the name stays here for the test build alone.
#[cfg(test)]
#[cfg(test)]
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding_record::Binding;

/// What:
///  The suffix of a stage claim file.
/// Why:
///   Journals end in `.json`;
/// a different suffix keeps a claim from ever being read as a journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLAIM_SUFFIX = '.stage';
/// ```
const CLAIM_SUFFIX: &str = ".stage";

/// What:
///  Chooses the stage container for one destination and records the choice durably,
/// creating no container.
/// Why:
///   The record exists before any staged byte does,
/// so no interruption can leave a stage without a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = await claimStage({ commonDir, destinationRoot });
/// ```
pub fn claim_stage(
    common_dir: &Path,
    destination_root: &Path,
) -> Result<StageClaim, WorktreeCopyError> {
    return claim_stage_for(common_dir, destination_root, &current_copy_owner()?);
}

/// What:
///  The text of a claim:
/// the container's text on the first line when it can hold it,
/// its bytes on a line of its own,
/// and the owner last.
/// Why:
///   The bytes line is the whole path whatever bytes it holds,
/// and a container whose text needs replacement characters or a line break leaves the first line out,
/// so a reader that knows only the first line refuses the record instead of naming the replacement spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${textInOneLine(container) ?? ''}\n${CONTAINER_HEX_PREFIX}${hexOfPath(container)}\n${OWNER_LINE_PREFIX}${owner.token()}\n`
/// ```
fn claim_text(
    container: &Path,
    owner: &CopyOwner,
) -> String {
    return claim_text_for(container, Some(owner));
}

/// What:
///  The text of a claim whose owner is known,
/// or of one written again from the records beside it,
/// which names no owner.
/// Why:
///   A claim that names no owner has none to wait for,
/// which is what an interrupted add is;
/// the release installed before owners writes such a claim and every reader takes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${textInOneLine(container) ?? ''}\n${CONTAINER_HEX_PREFIX}${hexOfPath(container)}\n` + (owner ? `${OWNER_LINE_PREFIX}${owner.token()}\n` : '')
/// ```
fn claim_text_for(
    container: &Path,
    owner: Option<&CopyOwner>,
) -> String {
    let mut text: String = String::new();
    if let Some(line) = text_in_one_line(container) {
        text.push_str(line);
        text.push('\n');
    }
    text.push_str(format!("{CONTAINER_HEX_PREFIX}{}", hex_of_path(container)).as_str());
    text.push('\n');
    if let Some(named) = owner {
        text.push_str(format!("{OWNER_LINE_PREFIX}{}", named.token()).as_str());
        text.push('\n');
    }
    return text;
}

/// What:
///  Writes one claim again for a stage container recovered from the records beside it,
/// naming no owner.
/// Why:
///   A claim sometimes cannot be read,
/// and the records beside it still say which stage folder the add it belongs to claimed:
/// the record of the object that folder's creation made names the folder,
/// and the destination record names the worktree whose parent holds it.
/// Writing the claim again lets the existing sweeps settle that folder and make the ignored-state copy
///  the add still owes;
/// moving the unreadable record aside and writing nothing would leave both to nobody.
/// It is published whole by a rename and flushed by nobody,
/// for the reason `SPEC.md` gives under "The records an add writes for itself".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await rewriteClaim({ claim, container });
/// ```
pub fn rewrite_claim(
    claim: &Path,
    container: &Path,
) -> Result<(), WorktreeCopyError> {
    return write_atomic_unsynced(
        claim,
        claim_text_for(container, None).as_bytes(),
        "stage claim",
    );
}

/// What:
///  Claims a stage name for a named owner:
/// the claim file holds the container path and,
/// on a line of its own,
/// the owner,
/// published whole by a rename and flushed before the call returns.
/// Why:
///   A claim of a live owner is an add or a copy still running;
/// the reaper leaves it alone and removes only a dead owner's.
/// The claim exists before the container does,
/// which is what an interruption needs,
/// and a copy's claim names a stage holding what the copy took from the source,
/// which no later command can make again for nothing,
/// so this one is flushed;
/// an add writes its claim through `claim_stage_for_add_as_owing`,
/// whose records are flushed by nobody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await claimStageFor({ commonDir, destinationRoot, owner });
/// ```
pub fn claim_stage_for(
    common_dir: &Path,
    destination_root: &Path,
    owner: &CopyOwner,
) -> Result<StageClaim, WorktreeCopyError> {
    return claim_stage_for_writing(common_dir, destination_root, owner, RecordWrite::Durable);
}

/// What:
///  Whether a record this module publishes is flushed to disk before the call returns.
/// Why:
///   A copy's claim names a stage holding what the copy took from the source,
/// which no later command can make again for nothing,
///  so it is flushed;
/// an add's records name work that is redone from the source or only reported,
/// and a kill keeps every byte  of them in the page cache,
/// so flushing them only makes the add wait for the disk (see [`StageClaim`]).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordWrite = 'durable' | 'unflushed';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum RecordWrite {
    /// The file and the directory that holds it are flushed:
    /// a power cut finds the claim.
    Durable,
    /// Neither is flushed:
    /// the rename publishes the claim whole,
    /// and the filesystem makes it durable with its next commit.
    Unflushed,
}

/// `claim_stage_for` with the flushing its caller needs.
fn claim_stage_for_writing(
    common_dir: &Path,
    destination_root: &Path,
    owner: &CopyOwner,
    write: RecordWrite,
) -> Result<StageClaim, WorktreeCopyError> {
    let root: PathBuf = ensure_journal_root(common_dir)?;
    let container: PathBuf = new_stage_container(destination_root)?;
    let identifier: String = container
        .file_name()
        .unwrap_or_default()
        .to_string_lossy()
        .trim_start_matches(STAGE_PREFIX)
        .to_string();
    let path: PathBuf = root.join(format!("{identifier}{CLAIM_SUFFIX}"));
    let text: String = claim_text(container.as_path(), owner);
    // `match` on the flushing the caller asked for: the two writers differ in nothing else.
    match write {
        RecordWrite::Durable => write_atomic(path.as_path(), text.as_bytes(), "stage claim")?,
        RecordWrite::Unflushed => {
            write_atomic_unsynced(path.as_path(), text.as_bytes(), "stage claim")?
        }
    }
    // The process that made the stage is recorded beside the claim, published whole by one rename and flushed by nobody:
    // it decides later whether a stage a kill left may be removed once that process is gone, so losing it costs the
    // report of that folder and never a byte of anyone's (`worktree_copy_stage_maker_record.rs`). A record whose
    // identity cannot be spelled is written not at all, and the claim's own owner line decides.
    if let Err(error) = record_stage_maker(path.as_path(), container.as_path(), owner) {
        crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
            "worktreeCopyStageClaim",
            format!(
                "the process that made the stage {} could not be recorded ({}); the claim's own owner line decides whether it is gone",
                container.display(),
                error.0
            )
            .as_str(),
        );
    }
    return Ok(StageClaim {
        path,
        container,
        destination_record: None,
    });
}

/// What:
///  The claim that names one stage container,
/// with the destination record beside it,
/// or nothing when no claim names it any more.
/// Why:
///   A copy's journal names the stage it fills and the claim the add wrote names it too,
/// and a kill between the journal's creation and the claim's release leaves both;
/// the journal's recovery settles the claim through this lookup,
/// so a copy finished later leaves no claim and no record behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = claimNamingStage(commonDir, container); // undefined when no claim names it
/// ```
pub fn claim_naming_stage(
    common_dir: &Path,
    container: &Path,
) -> Option<StageClaim> {
    let name: &str = container.file_name()?.to_str()?;
    let identifier: &str = name.strip_prefix(STAGE_PREFIX)?;
    if identifier.is_empty() {
        return None;
    }
    let path: PathBuf = journal_root(common_dir).join(format!("{identifier}{CLAIM_SUFFIX}"));
    // An absent claim is no claim: the add released it before its journal, which is the state a finished copy leaves.
    std::fs::symlink_metadata(path.as_path()).ok()?;
    let record: PathBuf = path.with_extension(&DESTINATION_SUFFIX[1..]);
    let record_stands: Option<&Path> = match std::fs::symlink_metadata(record.as_path()) {
        Ok(_) => Some(record.as_path()),
        Err(_) => None,
    };
    return StageClaim::adopted(path.as_path(), container, record_stands);
}

pub(crate) const DESTINATION_SUFFIX: &str = ".add";

/// What:
///  The instant the claim on a stage was written,
/// read from the claim file's own modification time,
/// or nothing when the filesystem reports none.
/// Why:
///   The installation keeps a destination entry something wrote after this instant and leaves it as the worktree holds it,
///  so the instant must be the earliest moment of the copy's own history.
/// It is this record's own time:
/// the claim is written before the stage container exists,
/// so a program's write while the stage is filled is later than it.
/// The stage's `.made` record is written once the container exists and its `written` line after the wrapper's last
///  write into the stage,
/// and the journal is written after staging,
/// so either of those would take a write that landed during staging for one that came before the copy.
/// A claim file a command already released answers nothing,
/// which keeps the older rule for a copy whose claim a command already released.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claimMoment = (claim: string) => statSync(claim, { throwIfNoEntry: false })?.mtime;
/// ```
pub(crate) fn claim_moment(claim: &Path) -> Option<std::time::SystemTime> {
    return std::fs::metadata(claim).ok()?.modified().ok();
}

/// What:
///  The claim that names one stage container,
///  settled as the copy that ran under it ended:
///  marked complete when the copy installed,
///  and released when it ended.
/// Why:
///   The copy's own end is the fact the claim's two settle steps rest on,
/// so one function answers both and the recovery reads one line per outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await settledByTheCopy(claim, installed); // complete when installed, released when not
/// ```
pub(crate) fn settled_by_the_copy(
    claim: Option<StageClaim>,
    installed: bool,
) -> Result<(), WorktreeCopyError> {
    let Some(named) = claim else {
        return Ok(());
    };
    if installed {
        return named.settle();
    }
    return named.release();
}

/// What:
///  The claim that names one stage container,
///  with the instant its file was written.
/// Why:
///   A command that finishes a copy needs both before it installs:
/// the claim is settled by the copy's own end,
/// and the installation reads the moment the claim holds to keep what the worktree wrote after it,
/// so one lookup answers both and no caller reads the claim file twice or forgets one of the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const [claim, moment] = claimMomentNaming(commonDir, container);
/// ```
pub(crate) fn claim_moment_naming(
    common_dir: &Path,
    container: &Path,
) -> (Option<StageClaim>, Option<std::time::SystemTime>) {
    let claim: Option<StageClaim> = claim_naming_stage(common_dir, container);
    let moment: Option<std::time::SystemTime> = match claim.as_ref() {
        Some(named) => claim_moment(named.path.as_path()),
        None => None,
    };
    return (claim, moment);
}

/// What:
///  Claims the stage name of a creating command and records the destination it is about to make,
/// or claims nothing when that command will not copy into it.
/// Why:
///   The record comes before real Git runs,
/// so a command killed after Git returned still leaves the destination and the stage name it chose,
/// and the next command names the worktree to the person.
/// Without the record,
/// a worktree registered by a killed add is in every later command's
/// before-set and is never filled and never reported.
/// A command that copies nothing (a bare repository,
/// a main checkout with nothing to hand over,
/// a line whose destination is not read) records nothing,
/// so no record is left that nothing will settle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = copies && destination ? await claimStageForAdd({ commonDir, destinationRoot, owed }) : undefined;
/// ```
pub fn claim_stage_for_creation(
    common_dir: &Path,
    destination: Option<&Path>,
    copies: bool,
    owed: Option<&OwedCopy>,
) -> Result<Option<StageClaim>, WorktreeCopyError> {
    let (true, Some(destination_root)) = (copies, destination) else {
        return Ok(None);
    };
    return claim_stage_for_add_as_owing(
        common_dir,
        destination_root,
        &current_copy_owner()?,
        owed,
    )
    .map(Some);
}

/// What:
///  Claims a stage name as `claim_stage` does and also records the destination of the `git worktree add` it serves.
/// Why:
///   Real Git registers the worktree before the stage is swapped in,
/// so a process killed in between leaves a registered worktree with no checkout;
/// the next recovery names it to the person with the commands that finish or discard it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = await claimStageForAdd({ commonDir, destinationRoot });
/// ```
pub fn claim_stage_for_add(
    common_dir: &Path,
    destination_root: &Path,
) -> Result<StageClaim, WorktreeCopyError> {
    return claim_stage_for_add_as(common_dir, destination_root, &current_copy_owner()?);
}

/// What:
///  Claims a stage name for an add on behalf of a named owner.
/// Why:
///   The add's records stay whole while their owner runs and are settled once it is dead;
/// a control names a dead owner to stand for an add that was killed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = await claimStageForAddAs({ commonDir, destinationRoot, owner });
/// ```
pub fn claim_stage_for_add_as(
    common_dir: &Path,
    destination_root: &Path,
    owner: &CopyOwner,
) -> Result<StageClaim, WorktreeCopyError> {
    return claim_stage_for_add_as_owing(common_dir, destination_root, owner, None);
}

/// What:
///  Claims a stage name for an add that owes a copy of a named source's ignored state,
/// on behalf of a named owner,
/// and records the destination in the add's own record,
/// published whole by a rename and flushed by nobody.
/// Why:
///   The destination alone says nothing about where the ignored state would come from,
/// so a command killed before its copy ran would leave a worktree no later command could fill.
/// The source and which of its ignored paths the copy takes go into the record beside the destination,
/// so the next command makes the copy the add owed.
/// The record exists before real Git runs,
/// which is what a killed command needs;
/// the flush would buy only that a power cut finds it,
/// and native Git flushes nothing for the worktree add it serves,
/// while a flush of it is a commit of the whole btrfs filesystem on the add's waiting path
/// (`SPEC.md`,
/// "Local durability follows what the remote already holds").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const claim = await claimStageForAddAsOwing({ commonDir, destinationRoot, owner, owed });
/// ```
pub fn claim_stage_for_add_as_owing(
    common_dir: &Path,
    destination_root: &Path,
    owner: &CopyOwner,
    owed: Option<&OwedCopy>,
) -> Result<StageClaim, WorktreeCopyError> {
    // Neither record is flushed: a `git worktree add` waited 15 to 44 seconds for these two writes under load (a loaded
    // host of 2026-11-11, `recordDestination` in the add timing record), and a kill keeps both in the page cache. What a
    // power cut can take away is the report of an interrupted add and the name of a stage nothing else removes, and the
    // next command answers a missing record at once (`settle_interrupted_add`) rather than losing anything of the person's.
    let mut claim: StageClaim =
        claim_stage_for_writing(common_dir, destination_root, owner, RecordWrite::Unflushed)?;
    let record: PathBuf = claim.path.with_extension(&DESTINATION_SUFFIX[1..]);
    write_atomic_unsynced(
        record.as_path(),
        planned_record_with(destination_root, owed, None).as_bytes(),
        "destination record",
    )?;
    claim.destination_record = Some(record);
    return Ok(claim);
}

/// What:
///  The names of the stage claim files under a journal root,
/// in journal-name order.
/// Why:
///   The pending check and the cleanup read the same set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readdir(root)).filter((name) => name.endsWith('.stage')).sort(jsOrder)
/// ```
pub(crate) fn claim_names(root: &Path) -> Result<Vec<String>, WorktreeCopyError> {
    // `match` treats an absent root as having no claims, and every other failure as fatal.
    let listing = match std::fs::read_dir(root) {
        Ok(listing) => listing,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(raw_failure(&error)),
    };
    let mut names: Vec<String> = Vec::new();
    for listed in listing {
        let name: String = listed
            .map_err(raw_failure_of)?
            .file_name()
            .to_string_lossy()
            .into_owned();
        if name.ends_with(CLAIM_SUFFIX) {
            names.push(name);
        }
    }
    names.sort_by(by_js_order);
    return Ok(names);
}

/// What:
///  Whether any stage claim is recorded for a repository.
/// Why:
///   A forwarded command looks for recovery work only when something is pending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (await readStageClaimNames(commonDir)).length > 0
/// ```
pub fn stage_claims_exist(common_dir: &Path) -> Result<bool, WorktreeCopyError> {
    return Ok(!claim_names(journal_root(common_dir).as_path())?.is_empty());
}

/// Claim controls stay out of the release executable.
#[cfg(test)]
#[path = "worktree_copy_stage_claim_tests.rs"]
mod tests;
