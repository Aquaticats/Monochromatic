//! What:
//!  Fill every Cargo build directory one record's entries name,
//!  inside the commit service,
//!  under the worktree's proof and the pause a removal makes.
//! Why:
//!  A prewarm record and a Cargo look record that found entries to fill run the same filling loop,
//!  so the proof,
//!  the pause,
//!  the retry bounds,
//!  the line and the source staleness check have one owner.
//!  The look job uses this file and the prewarm job uses it too,
//!  with no loop between their files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const verdict = await fillTheEntriesAwaitingWith(item, entries, environment);
//! ```

/// Import the message a service writes before it writes to an unmounted worktree.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::wait_line_before_a_service_write;
/// Import the commit service's log.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
/// Import the ISO time parser that measures how long a record waited.
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
/// Import the pause a removal makes the filling take between two folders.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_prewarm_job_pause_for_a_removal::{
    COPY_PAUSE_LONGEST,
    the_claim_holding_the_filling,
    wait_while_a_removal_pauses_the_copy,
};
/// Import what one work item came to.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
/// Import the one item a record of the service holds.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::WorkItem;
/// Import the lookup of the program a filling runs.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_finding_the_program::find_program;
/// Import the entries the filling names and their payload decoder is not needed here.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::PrewarmEntry;
/// Import the filling work one entry is handed.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::build_folder_filling::{
    Fill,
    FillFailure,
    Filled,
    FillingRequest,
    FillingStats,
    fill_one_with_stats_classified,
};
/// Import the thread of its own that runs the filling outside the process runtime.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::starting_a_job_on_a_helper_thread::{
    refused_thread_sentence,
    spawn_named,
};
/// Import the test for an out-of-open-files error and the bounds of its wait.
use monochromatic_cargo_build_folder_copy::copying_a_build_folder::tree_clone_open_files::{
    FIRST_OPEN_FILE_PAUSE,
    LONGEST_OPEN_FILE_PAUSE,
    WAIT_FOR_OPEN_FILES,
    said_out_of_open_files,
};
/// Import what a refusal of a worktree's registration settles this item as.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job_worktree_proof::verdict_for_a_refusal;
/// Import what the process offers a filling.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::RepairEnvironment;
/// Import the proof that a directory is still one of this repository's registrations.
use crate::extra_working_folders_for_one_project::planning_a_worktree_add_and_what_git_made::worktree_registration_proof::registration_of;
/// Import native paths.
use std::path::{
    Path,
    PathBuf,
};

/// The program the filling resolves,
/// as the repair does.
const PROGRAM: &str = "cargo";

/// The thread name one filling carries in a process listing.
const FILLING_THREAD_NAME: &str = "cli-git-build-folder-fill";

/// What:
///  The program that cleans a staging copy:
/// the search path's `cargo`,
/// else the worktree's own link to the toolchain's.
/// Why:
///   The service is a user unit whose search path need not hold the toolchain the worktree's launchers name,
///  and the worktree's own link is the one its commands use.
///  The link sits at the worktree's root,
///  so the caller passes the worktree root and not the workspace below it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const cargoFor = (worktreeRoot, environment) => findProgram('cargo', environment.path()) ?? toolchainLinkFor(worktreeRoot, 'cargo');
/// ```
pub(crate) fn cargo_for(
    root: &Path,
    environment: &RepairEnvironment,
) -> Option<PathBuf> {
    if let Some(found) = find_program(PROGRAM, environment.path(), &environment.start_directory) {
        return Some(found);
    }
    return monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_toolchain::names_and_bounds::toolchain_link_for(root, PROGRAM);
}

/// What:
///  Why this record is not acted on now:
///  the directory it names is no longer a registration of this repository.
/// Why:
///   A record outlives the worktree it was written for:
///  a service that died holds a claim,
///  a claim that ran out is queued again,
///  and a person may remove the worktree and put their own directory at that path meanwhile.
///  The filling makes the worktree's own directories again and publishes a build directory into it,
///  so a directory this repository no longer registers there is left exactly as it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = (item) => registrationOf(item.gitDir, item.repository)?.error;
/// ```
pub(super) fn refusal_of_a_worktree_this_repository_does_not_register(
    item: &WorkItem
) -> Option<Verdict> {
    return match registration_of(item.git_dir.as_path(), item.repository.as_path()) {
        Ok(_registration) => None,
        Err(refusal) => Some(verdict_for_a_refusal(refusal)),
    };
}

/// What:
///  Leave the filling whole and pending while the worktree's clone is not mounted.
/// Why:
///  The filling publishes build directories and rewrites the lock inside the worktree,
///  which the bare folder below an unmounted clone cannot receive.
pub(super) fn waiting_for_the_mount_prewarm(root: &Path) -> Option<Verdict> {
    let line: String = wait_line_before_a_service_write(root)?;
    log(line.as_str());
    return Some(Verdict::Retry(line));
}

/// What:
///  Fill every build directory the given entries name under the worktree's proof and pause.
/// Why:
///   A prewarm record and a Cargo look record that found fillings both fill them here,
///  with the proof made again before every folder and the pause a removal sets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function fillTheEntriesAwaitingWith(item, entries, environment): Promise<Verdict> {
///   if (entries.length === 0) return { kind: 'skipped', text: 'the record names no workspaces' };
///   if (await mountWait(item.repository)) return retry;
///   const cargo = cargoFor(item.repository, environment); if (!cargo) return failed;
///   const fill = { cargo, limits: environment.limits(), keptIn: item.gitDir, write: writeExclusiveSynced, encode: hexOfPath, copy: copyFileExclusive };
///   for (const entry of entries) { if (!await waitWhilePaused(claim, longest)) return retry; if (!sameWorktree(item)) return refusal; const outcome = await fillWithOpenFilesRetry(fill, entry); ... }
///   log(fillingRecordLine(...)); return verdict;
/// }
/// ```
pub(crate) async fn fill_the_entries_awaiting_with(
    item: &WorkItem,
    entries: &[PrewarmEntry],
    environment: &RepairEnvironment,
) -> Verdict {
    if entries.is_empty() {
        return Verdict::Skipped(String::from("the record names no workspaces"));
    }
    if let Some(verdict) = waiting_for_the_mount_prewarm(item.repository.as_path()) {
        return verdict;
    }
    let Some(cargo) = cargo_for(item.repository.as_path(), environment) else {
        return Verdict::Failed(format!(
            "no `{PROGRAM}` could be found to clean the copies with"
        ));
    };
    let fill: Fill = Fill {
        cargo,
        limits: environment.limits(),
        kept_in: Some(item.git_dir.clone()),
        write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        encode: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
        copy: crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::copy_file_exclusive,
        run_tool: monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command::run_tool,
    };
    let work_began: std::time::Instant = std::time::Instant::now();
    let waited_ms: u128 = match instant_of_iso(item.created.as_str()) {
        Some(created) => match waited_since_created(created) {
            Some(waited) => waited.as_millis(),
            None => 0,
        },
        None => 0,
    };
    let mut published: usize = 0;
    let mut kept: usize = 0;
    let mut failures: Vec<(String, bool)> = Vec::new();
    let mut entries_cloned: u64 = 0;
    let mut bytes_cloned: u64 = 0;
    let mut source_stale: bool = false;
    let claim: Option<std::fs::File> = the_claim_holding_the_filling(item);
    for entry in entries {
        if !wait_while_a_removal_pauses_the_copy(claim.as_ref(), COPY_PAUSE_LONGEST).await {
            return Verdict::Retry(format!(
                "a removal of {} still holds this filling's record after {} s, so a later round fills the rest",
                item.repository.display(),
                COPY_PAUSE_LONGEST.as_secs()
            ));
        }
        if let Some(verdict) = waiting_for_the_mount_prewarm(item.repository.as_path()) {
            return verdict;
        }
        if let Some(refusal) = refusal_of_a_worktree_this_repository_does_not_register(item) {
            return refusal;
        }
        source_stale = source_stale || source_build_stale(entry);
        let mut outcome: Result<(Filled, FillingStats), FillFailure> =
            fill_one_on_its_own_thread(&fill, entry).await;
        let mut waited: std::time::Duration = std::time::Duration::ZERO;
        let mut pause: std::time::Duration = FIRST_OPEN_FILE_PAUSE;
        while let Err(failure) = &outcome
            && said_out_of_open_files(failure.reason.as_str())
            && waited < WAIT_FOR_OPEN_FILES
        {
            tokio::time::sleep(pause).await;
            waited += pause;
            pause = (pause * 2).min(LONGEST_OPEN_FILE_PAUSE);
            outcome = fill_one_on_its_own_thread(&fill, entry).await;
        }
        match outcome {
            Ok((Filled::Published, stats)) => {
                published += 1;
                entries_cloned += stats.entries;
                bytes_cloned += stats.bytes;
            }
            Ok((Filled::Kept, stats)) => {
                kept += 1;
                entries_cloned += stats.entries;
                bytes_cloned += stats.bytes;
            }
            Err(failure) => failures.push((failure.reason, failure.source_missing)),
        }
    }
    let worked_ms: u128 = work_began.elapsed().as_millis();
    let line: String = filling_record_line(
        item.repository.as_path(),
        published,
        kept,
        failures.len(),
        entries_cloned,
        bytes_cloned,
        waited_ms,
        worked_ms,
        source_stale,
    );
    log(line.as_str());
    let Some((first_failure, _)) = failures.first() else {
        return Verdict::Done;
    };
    if said_out_of_open_files(first_failure.as_str()) {
        return Verdict::Retry(first_failure.clone());
    }
    if failures.iter().all(all_missing_their_source) {
        return Verdict::Retry(first_failure.clone());
    }
    return Verdict::Failed(first_failure.clone());
}

/// What:
///  The filling request one record's entry names.
/// Why:
///  The record's entry carries the workspace,
///  both build directories and the member names,
///  which are the manifest facts the build-folder copy library's filling works from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fillingRequestOf = (entry: PrewarmEntry): FillingRequest => ({ root: entry.root, from: entry.from, to: entry.to, members: entry.members, stagedIn: entry.stagedIn });
/// ```
fn filling_request_of(entry: &PrewarmEntry) -> FillingRequest {
    return FillingRequest {
        root: entry.root.clone(),
        from: entry.from.clone(),
        to: entry.to.clone(),
        members: entry.members.clone(),
        staged_in: entry.staged_in.clone(),
    };
}

/// What:
///  One filling on a thread of its own,
///  awaited by the task that serves the record.
/// Why:
///  The copy library's tool runner enters the process's runtime for a Cargo run,
///  and a thread of the blocking pool still carries the runtime,
///  so the runner answers that the runtime was asked for from inside itself and runs nothing.
///  The thread this starts carries no runtime and leaves no worker of the runtime holding the wait.
///  A thread refused is a failure of this entry that says so,
///  and every other answer is the filling's own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fillOneOnItsOwnThread = async (fill: Fill, entry: PrewarmEntry) => new Promise((resolve) => spawnThread(() => resolve(fillOneWithStatsClassified(fill, fillingRequestOf(entry)))));
/// ```
async fn fill_one_on_its_own_thread(
    fill: &Fill,
    entry: &PrewarmEntry,
) -> Result<(Filled, FillingStats), FillFailure> {
    let held_fill: Fill = fill.clone();
    let held_entry: PrewarmEntry = entry.clone();
    let (sender, receiver): (
        tokio::sync::oneshot::Sender<Result<(Filled, FillingStats), FillFailure>>,
        tokio::sync::oneshot::Receiver<Result<(Filled, FillingStats), FillFailure>>,
    ) = tokio::sync::oneshot::channel();
    let _handle = match spawn_named(FILLING_THREAD_NAME, move || {
        let request: FillingRequest = filling_request_of(&held_entry);
        let _sent = sender.send(fill_one_with_stats_classified(&held_fill, &request));
    }) {
        Ok(handle) => handle,
        Err(error) => {
            return Err(FillFailure {
                reason: refused_thread_sentence("copy the Cargo build folder", &error),
                source_missing: false,
            });
        }
    };
    return match receiver.await {
        Ok(outcome) => outcome,
        Err(_dropped) => Err(FillFailure {
            reason: String::from("the filling ended on its own thread without an answer"),
            source_missing: false,
        }),
    };
}

/// What:
///  Whether one failure is a source folder absent while it was copied.
/// Why:
///   A source a cleanup removed can be built again,
///  so a filling whose failures are all that keeps its record pending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const allMissingTheirSource = ([, missing]) => missing;
/// ```
fn all_missing_their_source(failure: &(String, bool)) -> bool {
    return failure.1;
}

/// What:
///  One line a person reads about what a finished filling did.
/// Why:
///   The line names every count and duration the filling recorded,
///  in fixed field names a control checks.
pub(crate) fn filling_record_line(
    repository: &Path,
    published: usize,
    kept: usize,
    failed: usize,
    entries: u64,
    bytes: u64,
    waited_ms: u128,
    worked_ms: u128,
    source_stale: bool,
) -> String {
    return format!(
        "the Cargo build directory of {} ended: published={published} kept={kept} failed={failed} entries={entries} bytes={bytes} waited_ms={waited_ms} worked_ms={worked_ms} source_stale={source_stale}",
        repository.display(),
    );
}

/// What:
///  How long ago `created` was.
/// Why:
///  `Option::and_then` takes a named function for the elapsed duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function waitedSinceCreated(created: Date): Duration | undefined { return Date.now() - created; }
/// ```
fn waited_since_created(created: std::time::SystemTime) -> Option<std::time::Duration> {
    return std::time::SystemTime::now().duration_since(created).ok();
}

/// What:
///  The last modification time of `path`,
///  or nothing.
/// Why:
///  The source build check reads the modification time of several paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function modifiedTime(path: string): Date | undefined { try { return statSync(path).mtime; } catch { return undefined; } }
/// ```
fn modified_time(path: &Path) -> Option<std::time::SystemTime> {
    return match std::fs::metadata(path) {
        Ok(meta) => match meta.modified() {
            Ok(time) => Some(time),
            Err(_) => None,
        },
        Err(_) => None,
    };
}

/// What:
///  Whether the source build directory `entry` names is older than the source workspace's lock,
///  manifest or profile.
/// Why:
///   A build whose lock,
///  manifest or profile changed after the last build record is stale,
///   and the first build in the new worktree must compile nearly everything anyway.
///   One look at the source build directory's top level finds its profile locks and no walk reads below it.
pub(crate) fn source_build_stale(entry: &PrewarmEntry) -> bool {
    let Some(from) = entry.from.as_ref() else {
        return false;
    };
    let Ok(listing) = std::fs::read_dir(from) else {
        return false;
    };
    let mut last_build: Option<std::time::SystemTime> = None;
    let mut profile_times: Vec<std::time::SystemTime> = Vec::new();
    for item in listing.flatten() {
        let path: PathBuf = item.path();
        if !path.is_dir() {
            continue;
        }
        for lock in [".cargo-build-lock", ".cargo-lock"] {
            if let Some(time) = modified_time(&path.join(lock)) {
                last_build = Some(match last_build {
                    Some(earlier) => earlier.max(time),
                    None => time,
                });
            }
        }
        if let Some(time) = modified_time(path.as_path()) {
            profile_times.push(time);
        }
    }
    let Some(newest) = last_build else {
        return false;
    };
    for path in [entry.root.join("Cargo.lock"), entry.root.join("Cargo.toml")] {
        if let Some(time) = modified_time(path.as_path())
            && time > newest
        {
            return true;
        }
    }
    for time in profile_times {
        if time > newest {
            return true;
        }
    }
    return false;
}
