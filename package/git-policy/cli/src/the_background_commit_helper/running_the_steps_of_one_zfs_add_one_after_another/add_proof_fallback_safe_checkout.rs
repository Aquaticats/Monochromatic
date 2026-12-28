//! What:
//!  Finishing Git's own checkout in a slot that already holds files without writing over any of them:
//!  reading the slot's entries beside its pointer,
//!  clearing a dead `index.lock` on the package's proof,
//!  writing the index from the commit,
//!  and creating only the missing tracked files.
//! Why:
//!  A kill inside Git's checkout leaves files,
//!  no index and sometimes a dead `index.lock`,
//!  and a person can put a file at a tracked path while no index stands.
//!  A hard reset would overwrite them,
//!  so this pass keeps every standing file byte for byte and says how many were there.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const standing = entriesBesideThePointer(slot);
//! clearTheDeadIndexLock(steps, registration);
//! finishTheCheckoutKeepingFiles(steps, slot, admin);
//! ```

use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::{
    StepRefusal,
    Steps,
};
use crate::running_the_real_git_program::the_word_a_typed_line_names_and_running_git_for_it::transaction_git::run_git;
use crate::waiting_your_turn_to_change_git_files::gathering_the_evidence_about_a_foreign_index_lock::index_lock_evidence_holder_scans::the_bounded_holder_scan_where_only_a_writer_counts;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::putting_the_marked_file_in_place_as_the_lock::SYSTEM;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal::remove_if_unowned;
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::service_index_unheld_removal_proof::{
    Unheld,
    kept_for_an_unseen_git_words,
    told_words,
};
use crate::waiting_your_turn_to_change_git_files::holding_the_index_lock_for_the_commit_service::the_names_of_the_index_lock::lock_path_of;
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::entries_of_one_open_folder::{
    entry_names,
    open_folder,
};
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::{
    GitOutput,
    GitRequest,
};
use std::ffi::{
    OsStr,
    OsString,
};
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Hold the add at one fallback step when a control named it.
/// Why:
///  The fallback's stops are both kills and holds,
///  as the guest controls use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// steps.stops.hold(step);
/// ```
pub(super) fn hold_fallback_step(
    steps: &Steps<'_>,
    step: &str,
) -> Result<(), StepRefusal> {
    return steps.stops.hold(step).map_err(StepRefusal::refused);
}

/// What:
///  The names of the entries of `slot` other than its `.git` pointer.
/// Why:
///  A slot whose checkout did not finish can hold files Git wrote,
///  a person's file,
///  or both;
///  the safe finish keeps them and writes only what is missing.
///  A folder that cannot be listed is no empty folder:
///  the checkout an empty one gets would write over whatever stands there.
///
/// # Errors
/// The folder cannot be opened or listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = entriesOf(slot).filter((name) => name !== '.git');
/// ```
pub(super) fn entries_beside_the_pointer(slot: &Path) -> Result<Vec<OsString>, StepRefusal> {
    let folder: std::fs::File = match open_folder(slot) {
        Ok(folder) => folder,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the folder {} cannot be opened ({error}), so nobody can say whether files stand in it, and Git's own checkout did not run",
                slot.display()
            )));
        }
    };
    let names: Vec<OsString> = match entry_names(&folder) {
        Ok(names) => names,
        Err(error) => {
            return Err(StepRefusal::refused(format!(
                "the folder {} cannot be listed ({error}), so nobody can say whether files stand in it, and Git's own checkout did not run",
                slot.display()
            )));
        }
    };
    let mut standing: Vec<OsString> = Vec::new();
    for name in names {
        if name.as_os_str() != OsStr::new(".git") {
            standing.push(name);
        }
    }
    return Ok(standing);
}

/// What:
///  Remove a dead `index.lock` of the registration on the package's proof that no live Git holds it,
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
/// removeIfUnowned(SYSTEM, index, holderScan);
/// if (exists(join(registration, 'index.lock'))) throw 'the index lock stands';
/// ```
pub(super) fn clear_the_dead_index_lock(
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
    if let Unheld::KeptForAnUnseenGit = &outcome {
        return Err(StepRefusal::refused(kept_for_an_unseen_git_words(
            lock.as_path(),
        )));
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
    return match run_git(steps.context, &request) {
        Ok(output) => Ok(output),
        Err(error) => Err(StepRefusal::refused(format!(
            "Git's own checkout of {} could not start ({error})",
            slot.display()
        ))),
    };
}

/// What:
///  Finish Git's own checkout in a slot that already holds files without writing over any of them:
///  write the index from the commit where none stands,
///  then create only the tracked files that are missing.
/// Why:
///  Files stand in the slot from a killed checkout or a person's work;
///  a hard reset would overwrite them.
///  An index that stands can hold what a person staged after the checkout ended,
///  when a later Git command died and left the lock this pass cleared,
///  so it is kept as it is.
///  Every file that stands stays byte for byte,
///  and one line says how many entries were already there and that `git status` shows those that differ.
///
/// # Errors
/// Git could not write the index or create a missing file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standing = entriesBesideThePointer(slot).length;
/// if (!exists(join(admin, 'index'))) git(['read-tree', 'HEAD']);
/// const missing = git(['ls-files', '--deleted', '-z']).stdout;
/// if (missing.length) git(['checkout-index', '-z', '--stdin'], { input: missing });
/// ```
pub(super) fn finish_the_checkout_keeping_files(
    steps: &Steps<'_>,
    slot: &Path,
    admin: &Path,
) -> Result<(), StepRefusal> {
    let standing: usize = entries_beside_the_pointer(slot)?.len();
    if std::fs::symlink_metadata(admin.join("index")).is_err() {
        let read: GitOutput =
            run_git_in_the_slot(steps, slot, admin, &["read-tree", "HEAD"], None)?;
        if !read.succeeded() {
            return Err(StepRefusal::refused(format!(
                "Git's own checkout in {} did not succeed writing its index ({})",
                slot.display(),
                read.error_text()
            )));
        }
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
