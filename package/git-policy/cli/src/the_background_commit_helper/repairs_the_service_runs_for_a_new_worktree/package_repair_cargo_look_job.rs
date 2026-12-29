//! What:
//!  Look at the Cargo workspaces a new worktree's look record names,
//!  inside the commit service,
//!  and fill the build directories their plans decide.
//! Why:
//!   The add no longer waits for `cargo metadata` in every workspace of a new worktree;
//!  it writes one look record for the manifest directories whose build directories lie outside the worktree,
//!  and the service reads those workspaces and fills what they need after the add has answered.
//!  The record is the durable work:
//!  a kill while the look or a filling runs leaves the claim to expire and a later
//!  service pass reads the same record again,
//!  and every filling is safe to repeat.
//!  A removal holds the record exclusively while it runs,
//!  so the look pauses before the next workspace's work exactly as the filling pauses before the next folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const entries = await lookForCargoWorkspaces(item, request); const verdict = entries.length ? await fillEntries(item, entries) : 'done';
//! ```

/// Import the log the commit service writes its timing lines to.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
/// Import the pause and the claim the service holds while a removal waits.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job_pause_for_a_removal::{
    COPY_PAUSE_LONGEST,
    the_claim_holding_the_filling,
    wait_while_a_removal_pauses_the_copy,
};
/// Import the worktree proofs and the shared filling step of the prewarm fill module.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job_fill::{
    fill_the_entries_awaiting_with,
    refusal_of_a_worktree_this_repository_does_not_register,
    waiting_for_the_mount_prewarm,
};
/// Import what one work item came to.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
/// Import the one item a record of the service holds.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
/// Import the Cargo look request and its decoder.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_look_request::CargoLookRequest;
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_look_request::decode as decode_look;
/// Import the library's Cargo repair over explicit manifest directories.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_cargo_directories::repair_cargo_directories_awaiting;
/// Import what the Cargo repair decided to fill.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry;
/// Import the report values the capture program answers with.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_report::{
    Finding,
    Outcome,
    Tool,
};
/// Import the request the repair reads and the ask for the common directory.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::{
    CommonDirectoryAskedAtMostOnce,
    RepairEnvironment,
    RepairRequest,
    RepairSwitch,
};
/// Import the steps the repair measures.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_step_times::StepTimesMeasured;
/// Import the program's own part of a repair and the relink answer this look does not use.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_the_programs_own_part::{
    TheProgramsOwnPartOfARepair,
    WhatTheCommitServiceAnswered,
};
/// Import the pinned future type and pointer the trait methods answer with.
use std::future::Future;
/// Import the borrowed and owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};
/// Import the pinned box a trait future is returned in.
use std::pin::Pin;
/// Import the shared pointer and the lock the entries travel through.
use std::sync::{
    Arc,
    Mutex,
};
/// Import the atomic flag the pause wait sets when a removal held too long.
use std::sync::atomic::{
    AtomicBool,
    Ordering,
};

/// What:
///  The program's part of one Cargo look inside the service:
///  it captures the entries the repair decides and pauses each workspace while a removal waits.
/// Why:
///   The library's repair hands its fillings to this value;
///  the look record fills them itself after the look,
///  so it holds them here without writing a second record,
///  and its pause hook is the same hold the filling checks.
struct TheLookServedByThisProgram {
    /// The entries the library decided to fill.
    entries: Arc<Mutex<Vec<PrewarmEntry>>>,
    /// The claimed look record whose hold pauses a workspace,
    /// when one is held open.
    claim: Option<Arc<std::fs::File>>,
    /// Set when a pause wait ended at its bound,
    /// so the job gives the record back to the queue.
    timed_out: Arc<AtomicBool>,
}

impl TheProgramsOwnPartOfARepair for TheLookServedByThisProgram {
    /// What:
    ///  The look record asks for no relink.
    /// Why:
    ///   The trait carries the relink hand-over beside the Cargo hand-overs,
    ///  and this program's answer says it has none.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// carryTheRelinkRecord() { return { kind: 'not-held', reason: 'this look asks for no relink' }; }
    /// ```
    fn carry_the_relink_record<'a>(
        &'a self,
        _request: &'a RepairRequest<'_>,
        _tools: &'a [&'a str],
        _steps: &'a StepTimesMeasured,
    ) -> Pin<Box<dyn Future<Output = WhatTheCommitServiceAnswered> + Send + 'a>> {
        return Box::pin(async move {
            return WhatTheCommitServiceAnswered::NotHeld {
                reason: String::from("this Cargo look asks for no relink"),
                queued: None,
            };
        });
    }

    /// What:
    ///  The look record writes no relink notice.
    /// Why:
    ///   The look fills build directories and never relinks links,
    ///  so it has no notice to leave.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// recordANotice() { return false; }
    /// ```
    fn record_a_notice(
        &self,
        _worktree: &Path,
        _id: &str,
        _text: &str,
    ) -> Result<bool, String> {
        return Ok(false);
    }

    /// What:
    ///  Capture the entries the repair decided to fill,
    ///  for this look job to fill after its look phase.
    /// Why:
    ///   The look record itself is the durable work,
    ///  so the filling runs in this job after the look instead of writing another record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// handTheCargoFillingOver(_request, entries) { captured.push(...entries); return { tool: 'cargo', outcome: { kind: 'repaired', detail: 'captured', millis: 0 } }; }
    /// ```
    fn hand_the_cargo_filling_over<'a>(
        &'a self,
        _request: &'a RepairRequest<'_>,
        entries: &'a [PrewarmEntry],
        _common_dir: Option<&'a Path>,
        _steps: &'a StepTimesMeasured,
    ) -> Pin<Box<dyn Future<Output = Finding> + Send + 'a>> {
        return Box::pin(async move {
            if let Ok(mut held) = self.entries.lock() {
                held.extend_from_slice(entries);
            }
            return Finding {
                tool: Tool::Cargo,
                outcome: Outcome::Repaired {
                    detail: String::from(
                        "the Cargo look holds the fillings for its own filling step",
                    ),
                    millis: 0,
                },
                note: None,
            };
        });
    }

    /// What:
    ///  The service look takes only workspaces whose build directory is provably outside the worktree.
    /// Why:
    ///  The add promised that only outside build directories are handed over;
    ///  the service has its own environment and checks the directory itself.
    fn cargo_look_keeps_only_outside_workspaces(&self) -> bool {
        return true;
    }

    /// What:
    ///  Write the journal line naming a workspace left alone and its build directory.
    /// Why:
    ///  The person reads what the service skipped and where that directory lay.
    fn a_cargo_workspace_was_left_alone(
        &self,
        workspace: &Path,
        build_directory: &Path,
    ) {
        log(format!(
            "the Cargo look left the workspace {} alone: its build directory {} is not provably outside the worktree",
            workspace.display(),
            build_directory.display()
        )
        .as_str());
    }

    /// What:
    ///  Wait while a removal holds this look record before the next workspace's Cargo work.
    /// Why:
    ///   The removal's exclusive hold is on the claimed record;
    ///  waiting on it lets the removal empty the worktree between two workspaces and sets the timeout flag
    ///  so the job gives the record back when the hold outlasts the pause bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// beforeAWorkspaceWork() { if (!await waitWhilePaused(claim, longest)) timedOut = true; }
    /// ```
    fn before_a_workspace_work<'a>(&'a self) -> Pin<Box<dyn Future<Output = ()> + Send + 'a>> {
        let claim: Option<Arc<std::fs::File>> = self.claim.clone();
        let timed_out: Arc<AtomicBool> = Arc::clone(&self.timed_out);
        return Box::pin(async move {
            let Some(file) = claim.as_deref() else {
                return;
            };
            if !wait_while_a_removal_pauses_the_copy(Some(file), COPY_PAUSE_LONGEST).await {
                timed_out.store(true, Ordering::SeqCst);
            }
        });
    }
}

/// What:
///  Whether one manifest directory is relative or empty.
/// Why:
///   A relative directory would resolve against a process directory the service does not share.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isNotAnAbsoluteDirectory = (directory) => !isAbsolute(directory) || directory === '';
/// ```
fn is_not_an_absolute_directory(directory: &Path) -> bool {
    return !directory.is_absolute() || directory.as_os_str().is_empty();
}

/// What:
///  The words of one failed workspace finding,
///  or nothing for a successful or queued one.
/// Why:
///   The look's verdict names the first failure after all fillings it decided have run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failedWorkspaceWords = (finding) => finding.outcome.kind === 'failed' ? `${finding.outcome.reason}; run ${finding.outcome.runInstead}` : undefined;
/// ```
fn failed_workspace_words(finding: &Finding) -> Option<String> {
    return match &finding.outcome {
        Outcome::Failed {
            reason,
            run_instead,
        } => Some(format!("{reason}; run {run_instead}")),
        Outcome::Repaired {
            ..
        }
        | Outcome::Queued {
            ..
        } => None,
    };
}

/// What:
///  Look at the workspaces one look record names and fill the build directories the plans decide.
/// Why:
///   The record travels through the prewarm queue,
///  and this function is what the service runs for it instead of filling entries it was already given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function lookAwaitingWith(item, environment): Promise<Verdict>;
/// ```
pub(super) async fn look_awaiting_with(
    item: &WorkItem,
    environment: &RepairEnvironment,
) -> Verdict {
    let look: CargoLookRequest = match decode_look(item.parent.as_str()) {
        Ok(decoded) => decoded,
        Err(reason) => return Verdict::Failed(reason),
    };
    if !look.source.is_absolute()
        || look
            .manifest_directories
            .iter()
            .map(PathBuf::as_path)
            .any(is_not_an_absolute_directory)
    {
        return Verdict::Failed(String::from(
            "the Cargo look names a path that is not absolute, so it is left exactly as it is",
        ));
    }
    if let Some(verdict) = waiting_for_the_mount_prewarm(item.repository.as_path()) {
        return verdict;
    }
    if let Some(refusal) = refusal_of_a_worktree_this_repository_does_not_register(item) {
        return refusal;
    }
    let claim: Option<Arc<std::fs::File>> = the_claim_holding_the_filling(item).map(Arc::new);
    if !wait_while_a_removal_pauses_the_copy(claim.as_deref(), COPY_PAUSE_LONGEST).await {
        return Verdict::Retry(format!(
            "a removal of {} still holds this Cargo look after {} s, so a later round looks again",
            item.repository.display(),
            COPY_PAUSE_LONGEST.as_secs()
        ));
    }
    let entries: Arc<Mutex<Vec<PrewarmEntry>>> = Arc::new(Mutex::new(Vec::new()));
    let timed_out: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
    let program: Arc<TheLookServedByThisProgram> = Arc::new(TheLookServedByThisProgram {
        entries: Arc::clone(&entries),
        claim,
        timed_out: Arc::clone(&timed_out),
    });
    let git_dir: PathBuf = item.git_dir.clone();
    let common_directory: CommonDirectoryAskedAtMostOnce =
        CommonDirectoryAskedAtMostOnce::of(Box::new(move || {
            let directory: PathBuf = git_dir.clone();
            return Box::pin(async move {
                let answer: Result<PathBuf, String> = Ok(directory);
                return answer;
            });
        }));
    let steps: StepTimesMeasured = StepTimesMeasured::default();
    let request: RepairRequest<'_> = RepairRequest {
        manifest_directories: Some(Ok(look.manifest_directories.as_slice())),
        common_directory: &common_directory,
        git_program: Path::new("git"),
        source: look.source.as_path(),
        destination: item.repository.as_path(),
        switch: RepairSwitch::default(),
        environment,
        exclusive_write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encoded_name_of_a_path: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
    };
    let as_trait: Arc<dyn TheProgramsOwnPartOfARepair> = program;
    let findings: Vec<Finding> = repair_cargo_directories_awaiting(
        &request,
        look.manifest_directories.as_slice(),
        Vec::new(),
        &steps,
        &as_trait,
    )
    .await;
    if timed_out.load(Ordering::SeqCst) {
        return Verdict::Retry(format!(
            "a removal of {} still held this Cargo look after {} s, so a later round looks again",
            item.repository.display(),
            COPY_PAUSE_LONGEST.as_secs()
        ));
    }
    let failures: Vec<String> = findings.iter().filter_map(failed_workspace_words).collect();
    let captured: Vec<PrewarmEntry> = match entries.lock() {
        Ok(mut held) => std::mem::take(&mut *held),
        Err(_) => Vec::new(),
    };
    let filled: Verdict = if captured.is_empty() {
        log(format!(
            "the Cargo look of {} ended: looked_at={} fillings=0 failed={}",
            item.repository.display(),
            look.manifest_directories.len(),
            failures.len()
        )
        .as_str());
        Verdict::Done
    } else {
        fill_the_entries_awaiting_with(item, captured.as_slice(), environment).await
    };
    return match (failures.first(), filled) {
        (_, Verdict::Retry(reason)) => Verdict::Retry(reason),
        (Some(first), _) => Verdict::Failed(format!(
            "the Cargo look of {} reported {first}",
            item.repository.display()
        )),
        (None, other) => other,
    };
}
