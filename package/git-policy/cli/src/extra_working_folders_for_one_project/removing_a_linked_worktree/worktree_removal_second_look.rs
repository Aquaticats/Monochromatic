//! What:
//!  The proof that a removal may go,
//!  made again immediately before the destruction.
//! Why:
//!  The proof a landed sweep makes is made on the merge's side,
//! and the destruction is made later,
//!  by the commit service,
//! for as long as the handed-over record waits there.
//!  Everything the proof looked at can change in between:
//!  a worktree registered inside the candidate,
//!  a lock,
//!  an unfinished merge or rebase,
//!  a process that started working in it,
//!  an ignored file the person wrote,
//!  a push failure recorded in its own Git directory.
//!  So the proof belongs where the destruction is,
//!  and this is that proof:
//!  one function,
//!  called by the sweep before it decides what becomes of a candidate,
//!  and by the service's own removal immediately before Git deletes the worktree.
//!  It answers the reason the worktree stays,
//!  or nothing when every condition still holds.
//!  Nothing here decides what stands in the way of the removal itself:
//!  a modified or an untracked file is Git's own refusal,
//!  in Git's own words,
//!  and the destroy of a subvolume has the proofs of `worktree_remove.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const why = whyTheWorktreeStays({ context, commonDir, procRoot, source }, worktree, admin); // string | undefined
//! ```

use crate::running_the_real_git_program::the_merge_command_line_its_values_and_the_record_of_a_persons_work::merge_isolation_run_types::IN_PROGRESS_MARKERS;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::an_ignored_file_unchanged_since_a_second::AddMoment;
use crate::extra_working_folders_for_one_project::reading_the_ignored_files_and_stage_containers_standing_in_the_tree::worktree_landed_ignored_files::{
    TheAddsSnapshot,
    ignored_entries_alone_here,
};
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_landed_registrations::{
    RegisteredWorktree,
    registrations_a_removal_takes,
};
/// Import the walk of the process table.
/// What:
///  `process_working_inside` answers which process works inside a folder.
/// Why:
///  The look asks it of the process table its caller names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { processWorkingInside } from './worktree_process_inside';
/// ```
use crate::extra_working_folders_for_one_project::filling_one_worktree_from_the_whole_source_and_reading_the_worktrees_already_there::worktree_process_inside::process_working_inside;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_a_worktree_inside_keeps_the_outer_one::nested_worktree_reason_of_every_registration;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_git_work_it_would_destroy::git_work_it_would_destroy;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_rescue::snapshot_one;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::Creation;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_checkout_a_landed_commit_is_compared_in::{
    Landed,
    compared_checkout,
};
/// Import the cell that keeps an answer once asked.
/// What:
///  `OnceCell` holds nothing until the first question fills it,
///  and answers the same value afterwards.
/// Why:
///  Several differing files of one worktree ask the pool once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let cached: number | undefined; const once = () => (cached ??= ask());
/// ```
use std::cell::OnceCell;
use std::path::{
    Path,
    PathBuf,
};

/// The start of every name Git gives a file an unfinished bisect keeps in a worktree's Git directory.
/// Why:
///  `IN_PROGRESS_MARKERS` answers the same question for a merge the wrapper runs itself,
///  so its list is reused rather than written again,
///  and a bisect needs the question answered too,
/// because it never touches `HEAD`:
///  the checkout stays on its branch and every file stays clean,
///  and `git worktree remove` deletes the worktree and Git's own bisect records without a word.
///  `git bisect start` writes `BISECT_START`,
/// then `BISECT_NAMES`,
/// and opens `BISECT_LOG` only after both
///  (measured with Git 2.56 under `strace`),
///  so a process killed between those writes leaves a bisect whose marks are only the files written before the kill.
///  A proof that knew only the log let the removal take the worktree with the rest:
///  a fixture whose bisect was killed at the first open of `BISECT_LOG` had `BISECT_START` and `BISECT_NAMES`,
///  no log,
///  a clean checkout on its branch,
///  and the wrapped merge removed it and every file with it
///  (a cross-vendor audit of the landed sweep).
///  Every file a bisect keeps in that directory is named under this prefix,
///  and `git bisect reset` removes every one of them
///  (a fixture had none left after the reset),
///  so the prefix is what a removal can ask for without falling behind a Git that adds another file.
const BISECT_MARK_PREFIX: &str = "BISECT_";

/// What:
///  Where one reading of the proof looks,
/// and what it compares the worktree's ignored files with.
///  `landed_on` is the short name of the branch the worktree's work landed on,
///  whose checkout is compared wherever the looking command runs,
///  and `source` is the folder compared when no landing names a branch,
///  as for a record an earlier release queued.
/// Why:
///   The sweep and the service read the same facts from different processes:
///  the repository is the common Git directory both name,
///  the process table is the machine's for a service and a fixture's for a control,
///  and the checkout the ignored files are compared with is found at the moment of the look,
///  from the branch the landing record in the registration names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SecondLook = { context: GitContext; commonDir: string; procRoot: string; landedOn?: string; source?: string };
/// ```
pub(crate) struct SecondLook<'a> {
    /// How to start real Git.
    pub(crate) context: &'a GitContext,
    /// The canonical common Git directory,
    /// which owns every registration.
    pub(crate) common_dir: &'a Path,
    /// The process table to read.
    pub(crate) proc_root: &'a Path,
    /// What:
    ///     `Option<Landed<'a>>` is a branch and a commit,
    ///     or nothing;
    ///     `'a` says their text lives as long as the other borrowed fields.
    /// Why:
    ///     The branch the work landed on and the commit that landed,
    ///     when a landing is known.
    pub(crate) landed_on: Option<Landed<'a>>,
    /// The folder the ignored files are compared with when no landing names a branch.
    pub(crate) source: Option<&'a Path>,
}

/// What:
///  Why this worktree may not be removed now,
///  or nothing when everything the proof asks for still holds.
/// Why:
///   A removal that goes on past a process whose readable entries show no work in the worktree must still keep
///  the worktree for every readable piece of evidence that a program works there.
///  The service that performs a handed-over removal reads the same answer and keeps the complete list for its own log.
///  `complete` receives the complete list of every process that kept the worktree when processes kept it,
///  so the service logs that list once while the message a person reads names only a few.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let complete: string | undefined;
/// const why = whyTheWorktreeStays(look, worktree, admin, creation, complete);
/// ```
pub(crate) fn why_the_worktree_stays(
    look: &SecondLook<'_>,
    worktree: &Path,
    admin: &Path,
    creation: &Creation,
    complete: &mut Option<String>,
) -> Option<String> {
    // A worktree a command added inside this one is in the registrations only once that command has finished, so the
    // list any earlier reading answered with proves nothing about it: a removal of the outer one takes the nested
    // worktree's changed files and its own record with it (a cross-vendor review of the landed sweep, round 208).
    // Every registration inside this one, whether or not its `HEAD` names a branch: a worktree a command added here
    // with `--detach` holds files that exist nowhere else, and a reading that kept only branch-bearing registrations
    // could not see it (issue 6428's finding 3).
    let inside: Vec<RegisteredWorktree> = match registrations_a_removal_takes(
        look.common_dir,
        worktree,
    ) {
        Ok(found) => found,
        Err(reason) => {
            return Some(format!(
                "nothing proves no other worktree lies inside this one, so nothing is removed: {reason}"
            ));
        }
    };
    if !inside.is_empty() {
        let named: Vec<&RegisteredWorktree> = inside.iter().collect();
        return Some(nested_worktree_reason_of_every_registration(
            named.as_slice(),
        ));
    }
    match creation {
        Creation::Ordinary => {
            // What: a clone binding requires the managed removal even if its lock disappeared.
            // Why: the merge and its service both reach this check before ordinary Git can remove a worktree.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (cloneBindingMayExist(commonDir, worktree)) return "use the managed clone removal"
            // ```
            #[cfg(target_os = "linux")]
    if let Ok(slot) = crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::slot_of(worktree) {
        use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::{
            registration_home::home_folder,
            slot_state_readings::{BindingReading, read_binding_reading},
        };
        if !matches!(
            read_binding_reading(&home_folder(look.common_dir), &slot),
            BindingReading::Absent
        ) {
            return Some(String::from(
                "a ZFS clone record requires the managed removal checks. Ordinary Git cannot remove this worktree automatically",
            ));
        }
    }
            if admin.join("locked").exists() {
                return Some(String::from(
                    "it is locked, and a lock is a promise to keep it",
                ));
            }
        }
        #[cfg(target_os = "linux")]
        Creation::Clone(binding) => {
            use crate::extra_working_folders_for_one_project::reading_the_state_and_link_of_a_worktree_clone::the_slot_at;
            use crate::making_and_mounting_a_worktree_clone::the_state_of_one_zfs_clone_slot::slot_state_classification::SlotRouteState;

            // What: permit only the exact lock checked by the fresh creation reader.
            // Why: an offline slot, an incomplete removal and a pointer that needs repair all need a person.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (slot.state !== 'mounted' || slot.linkNeedsRepair) return keep
            // ```
            let Some(slot) = binding.slot_name() else {
                return Some(String::from("the completed ZFS add names no slot"));
            };
            use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_words::Phase;
            let at = the_slot_at(look.common_dir, &slot, worktree);
            let mounted: bool = matches!(
                at.state,
                SlotRouteState::MountedManagedClone { clone_dataset } if clone_dataset == binding.clone_dataset
            );
            // A binding still settling was never handed to anybody, and its copied .git folder is no pointer:
            //  the binding's dataset, pool and GUID, its registration and its mount prove the slot. A clone
            //  handed over in any later phase keeps the pointer check, and so does any other slot whose .git
            //  is a folder.
            let settling_with_its_proof: bool = binding.phase == Phase::Settling
                && binding.clone_guid.is_some()
                && binding.registration_identity.is_some();
            if !mounted || (at.link.is_some() && !settling_with_its_proof) {
                return Some(String::from(
                    "the ZFS clone is not proved mounted with its own registration and pointer",
                ));
            }
        }
    }
    for marker in IN_PROGRESS_MARKERS {
        if admin.join(marker).exists() {
            return Some(format!(
                "a {marker} stands in it, so an operation there is unfinished"
            ));
        }
    }
    if let Some(mark) = bisect_mark_in(admin) {
        return Some(format!(
            "a bisect is unfinished there, and its {mark} is still in the worktree"
        ));
    }
    // A commit only this worktree's own state names dies with it, and an edit a mark hides goes with it unseen: both are
    // Git work no removal destroys, and one question asks about both.
    if let Some(why) = git_work_it_would_destroy(
        look.context,
        look.common_dir,
        worktree,
        admin,
        look.landed_on.is_some(),
    ) {
        return Some(why);
    }
    // What the readable entries of every process show: a folder, root, program, open file or command line path in it.
    match process_working_inside(worktree, admin, look.proc_root) {
        Ok(Some(working)) => {
            // What: the complete list of every process that keeps the worktree, for the service's log.
            // Why:  the person's message names only a few, and the journal still holds every process once.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // *complete = working.allNamed();
            // ```
            *complete = Some(working.all_named());
            return Some(working.why());
        }
        Ok(None) => {}
        Err(reason) => {
            log(format!(
                "the worktree {} stays for a later pass because {reason}",
                worktree.display()
            )
            .as_str());
            return Some(reason);
        }
    }
    // What: `match` takes the two cases apart; `(Option<PathBuf>, String)` is a pair of the folder, or nothing when no
    //       checkout holds the work, and the words naming it.
    // Why:  a landing is compared with a checkout that holds its work, never with where a command happens to run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [source, named]: [string | undefined, string] = look.landedOn ? comparedCheckout(look.landedOn) : [look.source, look.source];
    // ```
    let (source, named): (Option<PathBuf>, String) = match look.landed_on {
        Some(landed) => match compared_checkout(look.context, look.common_dir, landed, worktree) {
            // What: `Ok(found)` is the answer, whose two parts are handed on as the pair.
            // Why:  with no folder, only a file that would be lost keeps the worktree, so the files are still listed below.
            Ok(found) => (found.folder, found.named),
            Err(reason) => {
                return Some(format!(
                    "the checkout to compare with cannot be found for the work that landed on {}, so nothing is removed: {reason}",
                    landed.branch
                ));
            }
        },
        None => match look.source {
            // What: `to_path_buf` copies the borrowed path into an owned one.
            // Why:  both arms of the outer `match` answer with the same owned pair.
            Some(recorded) => (Some(recorded.to_path_buf()), recorded.display().to_string()),
            None => {
                return Some(String::from(
                    "nothing records a checkout to compare its ignored files with, as in a repository without a worktree, so nothing proves they are not yours",
                ));
            }
        },
    };
    // What: a struct value holding what the question needs, with `OnceCell::new()` as its still empty answer.
    // Why:  nothing is asked until a file differs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = new SnapshotOfTheAdd(creation, worktree, admin);
    // ```
    let snapshot: SnapshotOfTheAdd<'_> = SnapshotOfTheAdd {
        creation,
        worktree,
        admin,
        asked: OnceCell::new(),
    };
    // What: `as_deref` lends the folder inside the optional value, and `&snapshot` lends the value above.
    // Why:  with no folder, every ignored file and link is listed as one the removal would lose.
    match ignored_entries_alone_here(look.context, worktree, admin, source.as_deref(), &snapshot) {
        Ok(alone) if alone.is_empty() => {}
        // What: `if source.is_none()` asks whether there was a folder to compare with.
        // Why:  the sentence must not say that a folder lacks the files when no folder was read.
        Ok(alone) if source.is_none() => {
            return Some(format!(
                "it holds ignored files ({}) and {named} so nothing proves they are not yours",
                alone.list()
            ));
        }
        Ok(alone) => {
            return Some(format!(
                "it holds ignored files that {named} does not hold with the same bytes ({}), and nothing proves they are not yours",
                alone.list()
            ));
        }
        Err(reason) => {
            return Some(format!(
                "nothing proves the ignored files there are not yours, so nothing is removed: {reason}"
            ));
        }
    }
    // The unshown push failures and the unfinished pushes of this worktree live in its own Git directory, which the
    // removal deletes, so they are copied into a removal snapshot before anything is deleted. A record that cannot be
    // copied keeps the worktree, because the copy is the only thing left of it after the removal.
    let unsaved: Vec<String> = snapshot_one(look.common_dir, admin);
    if !unsaved.is_empty() {
        return Some(format!(
            "the unshown push failures and the unfinished pushes its own Git directory holds could not all be copied into a removal snapshot, so nothing is removed and they stay in {}: {}",
            admin.display(),
            unsaved.join(" ")
        ));
    }
    return None;
}

/// What:
///  What one look needs to date the add of a worktree,
///  and the answer once asked.
///  `'a` says the two borrowed values live as long as the struct.
/// Why:
///  Several differing files of one worktree ask the pool once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SnapshotOfTheAdd { asked?: AddMoment | undefined; constructor(creation, admin) {} }
/// ```
struct SnapshotOfTheAdd<'a> {
    /// How the worktree was made.
    creation: &'a Creation,
    /// The worktree whose root tells an ordinary copy from a btrfs snapshot.
    worktree: &'a Path,
    /// The worktree's registration folder.
    admin: &'a Path,
    /// The answer,
    /// empty until the first question.
    asked: OnceCell<Option<AddMoment>>,
}

/// What:
///  The second an add's moment names.
/// Why:
///  `Option::map` takes a named function for the second of a present moment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const secondOfTheAddMoment = (moment: AddMoment) => moment.second;
/// ```
fn second_of_the_add_moment(moment: AddMoment) -> i64 {
    return moment.second;
}

impl TheAddsSnapshot for SnapshotOfTheAdd<'_> {
    fn second(&self) -> Option<i64> {
        return self.moment().map(second_of_the_add_moment);
    }

    fn moment(&self) -> Option<AddMoment> {
        // What: `if let Some(..)` runs when an answer is already kept; `*` copies it out.
        // Why:  the pool or the add's record is read once.
        if let Some(kept) = self.asked.get() {
            return *kept;
        }
        let answered: Option<AddMoment> = the_moment_of(self.creation, self.worktree, self.admin);
        // What: `set` fills the cell, and `let _` drops the answer that says it was already full.
        // Why:  the next file reads the kept value.
        let _already_full = self.asked.set(answered);
        return answered;
    }
}

/// What:
///  The moment the add finished giving the worktree its bytes:
///  the origin snapshot's creation second for a ZFS clone,
///  or the modification time of the add's record beside an ordinary registration,
///  or nothing when that cannot be read.
/// Why:
///  A worktree without that moment keeps every ignored file that differs,
///  and the log says why a clone had none or why an ordinary add's record cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// theMomentOf(creation, admin) // AddMoment | undefined
/// ```
fn the_moment_of(
    creation: &Creation,
    worktree: &Path,
    admin: &Path,
) -> Option<AddMoment> {
    // What: `match` takes the two kinds of creation apart; `#[cfg(..)]` compiles the clone's arm on Linux alone.
    // Why:  the clone dates its files by its snapshot, the ordinary add by the record it writes after its copy.
    return match creation {
        Creation::Ordinary => the_moment_of_an_ordinary_add(worktree, admin),
        #[cfg(target_os = "linux")]
        Creation::Clone(binding) => {
            match crate::extra_working_folders_for_one_project::removing_a_linked_worktree::worktree_removal_the_second_a_clones_origin_snapshot_was_taken::second_the_add_took_its_snapshot(binding, admin) {
                // `Some(..)` is "present".
                Ok(second) => Some(AddMoment::snapshot(second)),
                Err(reason) => {
                    log(format!(
                        "no ignored file of the worktree whose registration is {} can be shown unchanged since the add: {reason}",
                        admin.display()
                    )
                    .as_str());
                    None
                }
            }
        }
    };
}

/// What:
///  The modification time of the record the ordinary add writes after its ignored-file copy,
///  with the registration folder's birth time carried for the copy proof.
/// Why:
///  The record is written only once the copy has finished,
///  so a file whose change time is before it was put there by the add and not by a later person;
///  the registration folder was made before Git filled the worktree and before the wrapper copied the ignored files,
///  so a copied file was born not before it.
///  This is also the btrfs add route:
///  the wrapper makes an empty subvolume,
///  Git fills the worktree into it,
///  the wrapper copies the ignored files,
///  and only then is the record written.
///  A record that cannot be read dates nothing and keeps a differing file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const record = lstat(join(admin, ADDED_RECORD_NAME)); return AddMoment.ordinary(record.mtime, record.mtime_nsec, admin);
/// ```
fn the_moment_of_an_ordinary_add(
    worktree: &Path,
    admin: &Path,
) -> Option<AddMoment> {
    use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_added_by_the_wrapper::ADDED_RECORD_NAME;
    use std::os::unix::fs::MetadataExt as _;
    let record: PathBuf = admin.join(ADDED_RECORD_NAME);
    return match std::fs::symlink_metadata(record.as_path()) {
        Ok(metadata) => {
            let second: i64 = metadata.mtime();
            let nanosecond: u32 = u32::try_from(metadata.mtime_nsec()).unwrap_or(0);
            // What: `if in_a_btrfs_snapshot(..)` picks the snapshot rule when the worktree root is a snapshot subvolume.
            // Why:  that add swapped in its source's tree with birth times older than the registration folder,
            //       so it must not be judged by the ordinary copy's younger-birth rule.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return inABtrfsSnapshot(worktree) ? AddMoment.btrfsSnapshot(second, nanosecond) : AddMoment.ordinary(second, nanosecond, admin);
            // ```
            if in_a_btrfs_snapshot(worktree) {
                return Some(AddMoment::btrfs_snapshot(second, nanosecond));
            }
            return Some(AddMoment::ordinary(second, nanosecond, admin));
        }
        Err(error) => {
            log(format!(
                "no ignored file of the worktree whose registration is {} can be shown unchanged since the add: the record of the add in {} cannot be read ({error})",
                admin.display(),
                admin.display()
            )
            .as_str());
            None
        }
    };
}

/// What:
///  Whether `worktree` is the root of a btrfs subvolume that is a snapshot of another subvolume.
/// Why:
///  The btrfs snapshot rung swaps such a snapshot into the destination whole;
///  its root is inode 256 with a nonzero parent UUID,
///  while a fresh subvolume the wrapper made for Git to fill has no parent UUID.
///  A failed ioctl or another filesystem answers no.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inABtrfsSnapshot = (worktree) => isSubvolumeRoot(worktree) && subvolumeInfo(worktree).parentUuid !== zero;
/// ```
#[cfg(target_os = "linux")]
fn in_a_btrfs_snapshot(worktree: &Path) -> bool {
    use crate::linux_file_and_disk_calls::fast_copies_and_swaps_on_linux::btrfs_folder_copy_calls::subvolume_info;
    use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::is_subvolume_root;
    if !is_subvolume_root(worktree).unwrap_or(false) {
        return false;
    }
    // `match` on the ioctl answers yes only for a snapshot whose parent UUID is not all zero.
    return match subvolume_info(worktree) {
        Ok(info) => info.parent_uuid != [0; 16],
        Err(_) => false,
    };
}

/// What:
///  Whether `worktree` is a btrfs snapshot on a system without that ioctl.
/// Why:
///  This build has no btrfs snapshot route,
///  so no worktree it made is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inABtrfsSnapshot = (_worktree) => false;
/// ```
#[cfg(not(target_os = "linux"))]
fn in_a_btrfs_snapshot(_worktree: &Path) -> bool {
    return false;
}

/// What:
///  The name of a file an unfinished bisect left in `admin`,
///  or nothing when no bisect is in progress there.
/// Why:
///   The file is Git's own record that a bisect is unfinished,
///  and its name is what tells a person where Git kept the bisect,
///  while a question about `BISECT_LOG` alone answers nothing when the kill came before that file was opened.
///  The smallest name is taken,
/// not the one the filesystem listed first,
///  so the reason reads the same every time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// bisectMarkIn(admin) // 'BISECT_NAMES'
/// ```
fn bisect_mark_in(admin: &Path) -> Option<String> {
    let mut marks: Vec<String> = Vec::new();
    for entry in std::fs::read_dir(admin).ok()?.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with(BISECT_MARK_PREFIX) {
            marks.push(name);
        }
    }
    marks.sort();
    return marks.into_iter().next();
}

/// Controls of the proof made again stay out of the release executable.
#[cfg(test)]
#[path = "worktree_removal_second_look_tests.rs"]
mod tests;
