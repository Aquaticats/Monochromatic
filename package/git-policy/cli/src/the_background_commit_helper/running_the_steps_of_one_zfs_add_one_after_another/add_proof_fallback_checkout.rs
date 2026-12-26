//! What:
//!  The fallback's checkout half:
//!  releasing the managed lock,
//!  running Git's own checkout in the kept slot,
//!  and removing the records the add left.
//! Why:
//!  The fallback's next step needs the registration,
//!  so the lock goes but the registration and slot folder stay;
//!  the checkout runs only against the association this add's record and pointer prove.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = await releaseAndCheckoutWithGit(steps, record, fate);
//! removeTheAddsRecords(steps);
//! ```

use super::add_proof_objects::remove_a_record;
use super::add_proof_retry::remove_settle_marker;
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_add_binding::bind_registration;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_ladder_finish_git_checkout::checkout_like_git_with;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_capture_store::{
    capture_name,
    clone_written_name,
    marker_name,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_mount::the_mount_at;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_git::RouteGit;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_encoding::FolderIdentity;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::binding_record::BindingRecord;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::clone_destruction_proof::{
    CloneDestructionProof,
    TheLiveCloneAnswer,
    prove_the_recorded_clone_is_gone,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_installation::{
    InstallAnswer,
    write_the_lost_lock,
};
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::lock_release::release_the_managed_lock;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::recorded_lock_facts::read_the_recorded_facts;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::{
    binding_name,
    clone_inventory_name,
    home_folder,
    origin_inventory_name,
};
use crate::making_and_mounting_a_worktree_clone::attaching_a_zfs_clone_folder::clone_slot_folder_contents::{
    SlotFolderRefusal,
    check_the_slot_folder,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::remove_if_unowned;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::{
    Unheld,
    told_words,
};
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence::the_bounded_holder_scan_where_only_a_writer_counts;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names,
    open_folder,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitOutput,
    GitRequest,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What became of the clone whose worktree Git's own checkout is about to fill.
///  An `enum` is one of several shapes,
///  like a TypeScript union.
/// Why:
///  The managed lock is released on the word that the clone was destroyed,
///  or that it was set aside and is this worktree's no longer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheClonesFate = 'destroyed' | 'set-aside';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum TheClonesFate {
    /// The clone and its origin snapshot are destroyed.
    Destroyed,
    /// The clone stands,
    /// unmounted,
    /// for the commit service.
    SetAside,
}

/// What:
///  Whether Git's own checkout already ended in the slot:
///  the registration has its index,
///  the slot folder holds files beside its `.git` pointer,
///  and the add's clone is not mounted there.
/// Why:
///  Git writes the index at the end of a checkout,
///  and a second add at such a slot must keep whatever a person did there rather than run the checkout over it.
///  The index alone does not say that:
///  the add's fill publishes one while its clone is still mounted at the slot,
///  and once that clone is gone the folder holds the pointer and no file,
///  so taking the index for a finished checkout would leave a worktree whose every file reads as deleted.
///
/// # Errors
/// The slot's mount cannot be read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ended = exists(join(registration, 'index')) && holdsMoreThanItsPointer(slot) && !isMounted(clone, slot);
/// ```
pub(super) fn gits_own_checkout_ended(
    slot_path: &Path,
    slot: &str,
    record: &BindingRecord,
) -> Result<bool, StepRefusal> {
    // `let Some` leaves when the record names no registration.
    let Some(registration) = record.registration_path() else {
        return Ok(false);
    };
    if !registration.join("index").is_file() {
        return Ok(false);
    }
    // A standing index.lock means the checkout did not end, as the interrupted-add proof also reads.
    if registration.join("index.lock").exists() {
        return Ok(false);
    }
    // A folder that cannot be opened proves no finished checkout, and the steps after this one refuse it in their own words.
    let Ok(folder) = open_folder(slot_path) else {
        return Ok(false);
    };
    // `matches!` answers whether the folder holds an entry other than the pointer.
    let holds_files: bool = matches!(
        check_the_slot_folder(&folder, slot_path, registration.as_path(), slot),
        Err(SlotFolderRefusal::ForeignEntries { .. })
    );
    if !holds_files {
        return Ok(false);
    }
    return match the_mount_at(slot_path, record.clone_dataset.as_str()) {
        Ok(mounted) => Ok(mounted.is_none()),
        Err(reason) => Err(StepRefusal::refused(reason)),
    };
}

/// What:
///  The names of the entries of `slot` other than its `.git` pointer.
/// Why:
///  A slot whose checkout did not finish can hold files Git wrote,
///  a person's file,
///  or both;
///  the safe finish keeps them and writes only what is missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = entriesOf(slot).filter((name) => name !== '.git');
/// ```
fn entries_beside_the_pointer(slot: &Path) -> Vec<OsString> {
    let Ok(folder) = open_folder(slot) else {
        return Vec::new();
    };
    let Ok(names) = entry_names(&folder) else {
        return Vec::new();
    };
    return names
        .into_iter()
        .filter(|name| return name.as_os_str() != std::ffi::OsStr::new(".git"))
        .collect();
}

/// What:
///  Remove a dead `index.lock` of the registration on the package's own proof,
///  or refuse when a lock still stands.
/// Why:
///  A kill inside Git's checkout leaves the lock behind and Git's own commands refuse to start;
///  a live holder's lock is never taken and the add changes nothing.
///
/// # Errors
/// The lock still stands after the proof judged it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// clearAbandonedLocksOfTheOptionalIndexLock(registration);
/// if (exists(join(registration, 'index.lock'))) throw 'the index lock stands';
/// ```
fn clear_the_dead_index_lock(
    steps: &Steps<'_>,
    registration: &Path,
) -> Result<(), StepRefusal> {
    let index: PathBuf = registration.join("index");
    let lock: PathBuf = lock_path_of(index.as_path());
    if std::fs::symlink_metadata(lock.as_path()).is_err() {
        return Ok(());
    }
    let outcome: Unheld = remove_if_unowned(
        &SYSTEM,
        index.as_path(),
        &the_bounded_holder_scan_where_only_a_writer_counts,
    );
    if let Unheld::Removed(proof) = &outcome {
        steps.out.borrow_mut().push(told_words(proof));
    }
    if std::fs::symlink_metadata(lock.as_path()).is_ok() {
        return Err(StepRefusal::refused(format!(
            "the index lock {} stands and no proof says its writer is gone, so Git's own checkout did not run and nothing was changed",
            lock.display()
        )));
    }
    return Ok(());
}

/// What:
///  Run one Git command in the slot through the add's own context,
///  with the slot's registration as its Git directory and the slot as its work tree.
/// Why:
///  The safe finish needs Git's answers as bytes (the missing paths and their status),
///  and it runs the real Git directly with no wrapper policy.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// runGit(context, { cwd: slot, args, env: { GIT_DIR: admin, GIT_WORK_TREE: slot }, input });
/// ```
fn run_git_in_the_slot(
    steps: &Steps<'_>,
    slot: &Path,
    admin: &Path,
    arguments: &[&str],
    input: Option<Vec<u8>>,
) -> Result<GitOutput, StepRefusal> {
    let request: GitRequest = GitRequest {
        cwd: slot.to_path_buf(),
        arguments: arguments.iter().map(OsString::from).collect(),
        without_prefix: true,
        environment: vec![
            (OsString::from("GIT_DIR"), admin.as_os_str().to_os_string()),
            (
                OsString::from("GIT_WORK_TREE"),
                slot.as_os_str().to_os_string(),
            ),
        ],
        input,
        ..GitRequest::default()
    };
    return run_git(steps.context, &request).map_err(|error| {
        return StepRefusal::refused(format!(
            "Git's own checkout of {} could not start ({error})",
            slot.display()
        ));
    });
}

/// What:
///  Finish Git's own checkout in a slot that already holds files without writing over any of them:
///  write the index from the commit,
///  then create only the tracked files that are missing.
/// Why:
///  Files stand in the slot from a killed checkout or a person's work;
///  a hard reset would overwrite them.
///  Every file that stands stays byte for byte,
///  and one line says how many entries were already there and that `git status` shows those that differ.
///
/// # Errors
/// Git could not write the index or create a missing file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = entriesBesidePointer(slot).length;
/// git(['read-tree', 'HEAD']);
/// const missing = git(['ls-files', '--deleted', '-z']).stdout;
/// if (missing.length) git(['checkout-index', '-z', '--stdin'], { input: missing });
/// ```
fn finish_the_checkout_keeping_files(
    steps: &Steps<'_>,
    slot: &Path,
    admin: &Path,
) -> Result<(), StepRefusal> {
    let standing: usize = entries_beside_the_pointer(slot).len();
    let read: GitOutput = run_git_in_the_slot(steps, slot, admin, &["read-tree", "HEAD"], None)?;
    if !read.succeeded() {
        return Err(StepRefusal::refused(format!(
            "Git's own checkout in {} did not succeed writing its index ({})",
            slot.display(),
            read.error_text()
        )));
    }
    let listed: GitOutput =
        run_git_in_the_slot(steps, slot, admin, &["ls-files", "--deleted", "-z"], None)?;
    if !listed.succeeded() {
        return Err(StepRefusal::refused(format!(
            "Git's own checkout in {} did not succeed listing its missing files ({})",
            slot.display(),
            listed.error_text()
        )));
    }
    if !listed.stdout.is_empty() {
        let checked: GitOutput = run_git_in_the_slot(
            steps,
            slot,
            admin,
            &["checkout-index", "-z", "--stdin"],
            Some(listed.stdout),
        )?;
        if !checked.succeeded() {
            return Err(StepRefusal::refused(format!(
                "Git's own checkout in {} did not succeed creating its missing files ({})",
                slot.display(),
                checked.error_text()
            )));
        }
    }
    steps.out.borrow_mut().push(format!(
        "monochromatic-git-policy-cli: finished Git's own checkout in {}: {standing} entries already stood in the folder and were left unchanged; `git status` there shows any that differ from the commit.\n",
        slot.display()
    ));
    return Ok(());
}

/// What:
///  Release the managed lock and run Git's own checkout in the kept slot.
/// Why:
///  The fallback's next step needs the registration,
///  so the lock goes but the registration and slot folder stay;
///  the checkout runs only against the association this add's record and pointer prove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = await releaseAndCheckoutWithGit(steps, record, fate);
/// ```
pub(super) fn release_and_checkout_with_git(
    steps: &Steps<'_>,
    record: &BindingRecord,
    fate: TheClonesFate,
) -> Result<Vec<String>, StepRefusal> {
    // What: nothing is left to check out where Git's own checkout already ended.
    // Why:  the managed lock was released before that checkout,
    //  and only the add's records still need removing; running the checkout again would reset a person's work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (gitsOwnCheckoutEnded(slotPath, slot, record)) return [];
    // ```
    if gits_own_checkout_ended(
        steps.route.destination.as_path(),
        steps.route.slot.as_str(),
        record,
    )? {
        return Ok(Vec::new());
    }
    if let Some(registration) = record.registration_path() {
        clear_the_dead_index_lock(steps, registration.as_path())?;
    }
    let mut lines: Vec<String> = Vec::new();
    let home_path: PathBuf = home_folder(steps.route.common_dir.as_path());
    let facts = match read_the_recorded_facts(
        steps.route.common_dir.as_path(),
        steps.route.slot.as_str(),
    ) {
        Ok(facts) => facts,
        Err(refusal) => {
            return Err(StepRefusal::refused(format!(
                "the lock's facts cannot be read ({})",
                refusal.words(steps.route.slot.as_str(), home_path.as_path())
            )));
        }
    };
    let Some(registration_path) = record.registration_path() else {
        return Err(StepRefusal::refused(String::from(
            "the record names no registration, so the managed lock cannot be released",
        )));
    };
    let registration: std::fs::File = match std::fs::File::open(registration_path.as_path()) {
        Ok(registration) => registration,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the registration {} cannot be opened ({error})",
                registration_path.display()
            )));
        }
    };
    match write_the_lost_lock(
        registration_path.as_path(),
        steps.route.slot.as_str(),
        &facts.nonce,
    ) {
        InstallAnswer::Wrote {
            line,
        } => lines.push(format!("monochromatic-git-policy-cli: {line}\n")),
        InstallAnswer::ALockStands => {}
        InstallAnswer::Refused {
            reason,
        } => {
            return Err(StepRefusal::refused(format!(
                "the managed lock could not be written again before its release ({reason})"
            )));
        }
    }
    // `match` takes the two variants apart: a destroyed clone is proved gone, a clone set aside still stands.
    let proof: CloneDestructionProof = match fate {
        TheClonesFate::Destroyed => match prove_the_recorded_clone_is_gone(
            steps.route.slot.as_str(),
            &facts.clone,
            &TheLiveCloneAnswer::Absent,
        ) {
            Ok(proof) => proof,
            Err(refusal) => return Err(StepRefusal::refused(refusal.words())),
        },
        TheClonesFate::SetAside => {
            let Some(guid) = facts.clone.guid else {
                return Err(StepRefusal::refused(String::from(
                    "the record names no clone GUID, so the managed lock cannot be released for the clone set aside",
                )));
            };
            CloneDestructionProof::a_clone_set_aside(
                steps.route.slot.as_str(),
                facts.clone.dataset.as_str(),
                guid,
            )
        }
    };
    let released = match release_the_managed_lock(
        &registration,
        registration_path.as_path(),
        steps.route.slot.as_str(),
        &facts,
        &proof,
    ) {
        Ok(released) => released,
        Err(refusal) => return Err(StepRefusal::refused(refusal.words())),
    };
    let _registration: &Path = released.registration.as_path();
    if let Some(recorded) = record.slot_identity {
        let live: FolderIdentity =
            match FolderIdentity::of_folder(steps.route.destination.as_path()) {
                Ok(live) => live,
                Err(error) => {
                    return Err(StepRefusal::refused(format!(
                        "the slot {} cannot be identified ({error})",
                        steps.route.destination.display()
                    )));
                }
            };
        if live != recorded {
            return Err(StepRefusal::refused(format!(
                "the slot {} is another folder than the one the registration was made in, so Git's own checkout did not run",
                steps.route.destination.display()
            )));
        }
    }
    let bound = bind_registration(
        steps.route.common_dir.as_path(),
        steps.route.destination.as_path(),
    )
    .map_err(StepRefusal::refused)?;
    if !entries_beside_the_pointer(steps.route.destination.as_path()).is_empty() {
        finish_the_checkout_keeping_files(
            steps,
            steps.route.destination.as_path(),
            bound.binding.admin.as_path(),
        )?;
        return Ok(lines);
    }
    let mut runner: RouteGit<'_> = RouteGit {
        real_git: steps.real_git,
        overlay: steps.overlay,
    };
    let status = checkout_like_git_with((steps.plan, &bound, &mut runner), None, steps.quiet);
    if !status.succeeded() {
        let ended: String = match status.code {
            Some(code) => code.to_string(),
            None => String::from("signal"),
        };
        return Err(StepRefusal::refused(format!(
            "Git's own checkout in {} did not succeed (status {ended})",
            steps.route.destination.display()
        )));
    }
    return Ok(lines);
}

/// Remove every record the add left,
/// the marker and capture before the settle marker and the binding last.
pub(super) fn remove_the_adds_records(steps: &Steps<'_>) -> Result<(), StepRefusal> {
    remove_a_record(
        steps.home_path,
        marker_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        capture_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        clone_written_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_settle_marker(steps.home_path, steps.route.slot.as_str())
        .map_err(StepRefusal::refused)?;
    remove_a_record(
        steps.home_path,
        origin_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        clone_inventory_name(steps.route.slot.as_str()).as_str(),
    )?;
    remove_a_record(
        steps.home_path,
        binding_name(steps.route.slot.as_str()).as_str(),
    )?;
    crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::leave_out_list_names::remove_lists_for_slot(steps.home_path, steps.route.slot.as_str());
    return Ok(());
}
