//! What:
//!  Fill the Cargo build directories a new worktree's record asks for,
//! inside the commit service,
//! after the add that queued it has returned.
//! Why:
//!  The clone of a source checkout's build directory is the heaviest step the package repair does,
//! and it only ever fills a directory the new worktree does not have yet,
//! so nothing about the worktree's correctness depends on it finishing inside the add
//! (`package_repair_prewarm.rs`).
//! The filling is three steps per workspace:
//! clone the source's build directory into a staging directory beside the destination,
//! clean the worktree's own crates out of the staging copy,
//! and publish the staging copy under the destination's name by a rename that never replaces.
//! Both directories the clean reads and writes are named here,
//! so the filling deletes nothing from the worktree itself:
//! its only effects there are the one rename that publishes a directory the worktree did not have
//! and the `Cargo.lock` the checked-out one goes back over,
//! because Cargo resolves the worktree's workspace for the clean.
//! That lock is never written by the clean:
//! it runs with `--locked`,
//! a lock such a clean refuses is resolved by Cargo first,
//! and the checked-out bytes go back only when the file still holds exactly what that resolution wrote,
//! so a write of the person's lands in their own file and stays there.
//! Nothing of the filling starts before the directory the record names is proved to be a registration of this
//! repository,
//! and the proof is made again before every workspace,
//! so a worktree a removal took between the queue and the drain is left exactly as it is and its folder is not put back.
//! A removal of the worktree holds its claimed record exclusively while it runs,
//! so between two folders the filling waits on that hold and starts no further folder,
//! and the removal finds no process of the copy left in the worktree.
//! A destination that exists means a build got there first,
//! so the staging copy is dropped and the build keeps everything it made.
//! The staging directory,
//! the clean's target directory and the marker beside them are names of this job's own,
//! and the marker holding this job's own text is what proves a directory at one of them is its leftover:
//! anything at those names without that proof is somebody's work and is never removed,
//! so a workspace whose usual names are taken is filled under names of this run's own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await prewarmAwaiting(item); // for each entry: clone to the staging name, clean it, publish it unless the destination exists
//! ```
//!
//! The names a filling works in,
//! the add's own move of the copied state and the three steps of one workspace's filling are the repair's own work,
//! and they stand in library files of this folder beside this one
//! (`package_repair_prewarm_job_names.rs`,
//! `package_repair_prewarm_job_staged_state.rs` and `package_repair_prewarm_job_filling.rs`),
//! so what stands here is the one part of the filling that speaks to the commit service:
//! the record's drain and the environment a repair is handed.

/// Import the one diagnostic log this crate writes.
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::mount_check_before_a_service_writes::wait_line_before_a_service_write;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::log_lines_of_the_commit_service::service_timing_log_entry::log;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::instant_of_iso;
/// Import the lookup of a filling's claimed record.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_claim_taking::find_claim;
/// Import the plain-file open that submits no blocking read.
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::open_plain_file;
/// Import what one work item came to.
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::work_item_kinds_and_their_names::Verdict;
/// Import the one item a record of the service holds and the queue it stands in.
use crate::a_hidden_copy_of_git_data_for_preparing_commits::keeping_the_queue_of_work_a_landed_commit_leaves::work_item_record::{
    WorkItem,
    work_directory,
};
/// Import the lookup of the program a filling runs.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_command_finding_the_program::find_program;
/// Import the record's entries and the reading of them,
/// which the library the split gives the repair owns.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_entry::{
    PrewarmEntry,
    decode,
};
/// Import the filling work one entry is handed and the one workspace it fills.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::{
    Fill,
    Filled,
    fill_one_with_stats_classified,
};
/// Import the test for an out-of-open-files error in the words a filling failed with,
/// and the bound and pauses its wait takes.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_tree_clone_open_files::{
    FIRST_OPEN_FILE_PAUSE,
    LONGEST_OPEN_FILE_PAUSE,
    WAIT_FOR_OPEN_FILES,
    said_out_of_open_files,
};
/// Import what one refusal of a worktree's registration settles this item as.
use crate::the_background_commit_helper::repairs_the_service_runs_for_a_new_worktree::package_repair_relink_job_worktree_proof::verdict_for_a_refusal;
/// Import what the process offers a filling.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_request::{
    PATH_VARIABLE,
    REPAIR_TOOL_CEILING,
    RepairEnvironment,
    TOOL_QUIET_WINDOW,
    workers_for,
};
/// Import the six bounds a tool of a repair runs under;
/// this module reads four of them from here,
/// the window a silent open connection is stopped at among them.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::{
    CONNECTED_PUSH_QUIET_WINDOW,
    REPAIR_NOTICE_WRITE_CEILING,
    REPAIR_TOOL_NOTICE_AFTER,
    REPAIR_TOOL_START_CEILING,
};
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

/// How often a filling paused by a removal looks at the hold before the next folder.
///  Why 50 ms:
///  the removal looks at the process table every 50 ms (`OWN_SERVICE_LOOK_PAUSE`),
///  so this pause wakes it at the same pace and costs no folder while the removal waits.
const COPY_PAUSED_LOOK_PAUSE: std::time::Duration = std::time::Duration::from_millis(50);

/// How long one filling stays paused before it goes back to the queue.
///  Why a bound:
///  a removal a person stopped (`Ctrl+Z`) keeps its hold for as long as it stands,
///  and nothing in this program waits without an end.
///  Why this long:
///  a removal may use its whole `OWN_SERVICE_RELINK_WAIT` before it begins,
///  and the longest removal measured on 2026-12-29 took 9,841 ms,
///  so four of those waits leave a removal at work three of them for its own steps.
const COPY_PAUSE_LONGEST: std::time::Duration =
    crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::OWN_SERVICE_RELINK_WAIT
        .saturating_mul(4);

/// What:
///  The claimed record of this filling,
///  opened once before its folders begin,
///  so a removal's exclusive hold on the record pauses the copy between folders.
/// Why:
///  The record keeps its inode through the claim and every renewal,
///  so one open descriptor sees a hold the removal placed on any name of the record.
fn the_claim_holding_the_filling(item: &WorkItem) -> Option<std::fs::File> {
    let work: PathBuf = work_directory(item.git_dir.as_path());
    let path: PathBuf = find_claim(work.as_path(), item.id().as_str())?;
    return open_plain_file(path.as_path()).ok();
}

/// What:
///  Wait while a removal holds this filling's record exclusively.
/// Why:
///  A removal that waits for the own service holds the record until it goes through,
///  is refused or dies,
///  so the copy starts no further folder and holds no file open in the worktree while the removal looks,
///  and goes on where it paused when the kernel drops that hold.
///  The answer is `false` when the hold outlasted `longest`,
///  so the caller gives the filling back to the queue instead of waiting on.
async fn wait_while_a_removal_pauses_the_copy(
    claim: Option<&std::fs::File>,
    longest: std::time::Duration,
) -> bool {
    let Some(file) = claim else {
        return true;
    };
    let began: std::time::Instant = std::time::Instant::now();
    loop {
        match file.try_lock_shared() {
            Ok(()) => {
                let _released = file.unlock();
                return true;
            }
            Err(std::fs::TryLockError::WouldBlock) => {
                if began.elapsed() >= longest {
                    return false;
                }
                tokio::time::sleep(COPY_PAUSED_LOOK_PAUSE).await;
            }
            Err(std::fs::TryLockError::Error(_)) => return true,
        }
    }
}

/// What:
///  The program that cleans a staging copy:
/// the search path's `cargo`,
/// else the worktree's own link to the toolchain's.
/// Why:
///   The service is a user unit whose search path need not hold the toolchain the worktree's launchers name,
/// and the worktree's own link is the one its commands use.
/// The link sits at the worktree's root,
/// so the caller passes the worktree root and not the workspace below it.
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
    // What: the worktree's own link to Cargo under either folder name, through the repair library that owns the names.
    // Why:  a worktree from an older commit has only the older folder, and the new checkout has the new name.
    // In TS: `return toolchainLinkFor(root, 'cargo')`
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
fn refusal_of_a_worktree_this_repository_does_not_register(item: &WorkItem) -> Option<Verdict> {
    return match registration_of(item.git_dir.as_path(), item.repository.as_path()) {
        // The directory is this repository's registration at the path the record carries, so the filling goes on.
        Ok(_registration) => None,
        // What was left is worded as the relink words it: a directory that is no worktree of this repository any more
        //  settles this record, and one that could not be read now is tried again when its claim runs out.
        Err(refusal) => Some(verdict_for_a_refusal(refusal)),
    };
}

/// What:
///  Leave the filling whole and pending while the worktree's clone is not mounted.
/// Why:
///  The filling publishes build directories and rewrites the lock inside the worktree,
///  which the bare folder below an unmounted clone cannot receive.
fn waiting_for_the_mount_prewarm(root: &Path) -> Option<Verdict> {
    let line: String = wait_line_before_a_service_write(root)?;
    log(line.as_str());
    return Some(Verdict::Retry(line));
}

/// What:
///  The environment this process hands every repair it starts:
///  the person's search path,
///  the six bounds a tool of a repair runs under,
///  the most threads the repairs use together,
///  and the directory this process was started in.
/// Why:
///   The values are the process's,
///  so a caller that starts a repair builds its environment here,
///  reading the directory and the search path as it does,
///  and hands that one value to every repair it starts:
///  no file of the repair reads the process's directory,
///  and no file of the repair names a ceiling,
///  so the library they are placed in stands alone
///  (`doc/planning/cli-git-source-layout-target-tree.md`,
///  "Round 5's rest:
///  the uses no change of the plan names,
///  decided").
///  The ceilings the program owns come from `wait_ceilings.rs`,
///  the window a silent open connection is stopped at among them,
///  and the two the repair owns come from its own request file,
///  so each number keeps one owner.
///  The directory arrives as the two outcomes `PathBuf` and `String` carry
///  rather than as `understanding_the_git_command_you_typed/the_control_words_policy_names_and_process_start_directory/start_directory.rs`'s own type,
///  because a library may name no file of the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theEnvironmentOfThisProcess = () => ({
///   searchPath: process.env.PATH,
///   quietWindow: TOOL_QUIET_WINDOW,
///   connectedWindow: CONNECTED_PUSH_QUIET_WINDOW,
///   ceiling: REPAIR_TOOL_CEILING,
///   noticeAfter: REPAIR_TOOL_NOTICE_AFTER,
///   startCeiling: REPAIR_TOOL_START_CEILING,
///   noticeWriteCeiling: REPAIR_NOTICE_WRITE_CEILING,
///   workers: workersFor(hardwareConcurrency()),
///   startDirectory: cwdOrError(),
/// });
/// ```
pub(crate) fn the_environment_of_this_process() -> RepairEnvironment {
    // What: how many threads this process may run, which the standard library reads from the CPU quota of the control group.
    // Why:  a capped session gets its own share, and a host that reports nothing still runs one worker.
    let available: usize =
        std::thread::available_parallelism().map_or(1, std::num::NonZeroUsize::get);
    // What: the directory this process was started in, or the operating system's own words for why there is none.
    // Why:  a relative entry of the person's search path names a directory of it, and the value is read once per
    //       environment built, as `from_process` read it once per call on main.
    let start: crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory =
        crate::understanding_the_git_command_you_typed::the_control_words_policy_names_and_process_start_directory::start_directory::StartDirectory::read_from_the_process();
    return RepairEnvironment {
        search_path: std::env::var_os(PATH_VARIABLE),
        quiet_window: TOOL_QUIET_WINDOW,
        connected_window: CONNECTED_PUSH_QUIET_WINDOW,
        ceiling: REPAIR_TOOL_CEILING,
        notice_after: REPAIR_TOOL_NOTICE_AFTER,
        start_ceiling: REPAIR_TOOL_START_CEILING,
        notice_write_ceiling: REPAIR_NOTICE_WRITE_CEILING,
        workers: workers_for(available),
        start_directory: start.into_outcome(),
    };
}

/// What:
///  Fill every build directory one prewarm record names,
/// awaited by the service's round,
/// with the bounds and the search path the program hands in.
/// Why:
///   The add no longer does this work (`package_repair_prewarm.rs`);
/// the record says which workspaces,
/// which source checkout,
/// and which members must not be carried,
/// so no metadata read is repeated here.
/// A record whose payload cannot be read is a failure that says why,
/// and one workspace that fails does not stop the others.
///  The environment arrives as the value the program built,
///  so the library asks the process for nothing,
///  and a control that proves where the worktree's own Cargo is found hands its own environment in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// prewarmAwaitingWith(item, environment);
/// ```
pub(crate) async fn prewarm_awaiting_with(
    item: &WorkItem,
    environment: &RepairEnvironment,
) -> Verdict {
    let entries: Vec<PrewarmEntry> = match decode(item.parent.as_str()) {
        Ok(decoded) => decoded,
        Err(reason) => return Verdict::Failed(reason),
    };
    if entries.is_empty() {
        return Verdict::Skipped(String::from("the record names no workspaces"));
    }
    if let Some(verdict) = waiting_for_the_mount_prewarm(item.repository.as_path()) {
        return verdict;
    }
    // The worktree's own link to the toolchain's Cargo sits at the worktree's root, whatever workspace the first entry
    //  names, so the record's repository is what the lookup starts from.
    let Some(cargo) = cargo_for(item.repository.as_path(), environment) else {
        return Verdict::Failed(format!(
            "no `{PROGRAM}` could be found to clean the copies with"
        ));
    };
    let fill: Fill = Fill {
        cargo,
        limits: environment.limits(),
        kept_in: Some(item.git_dir.clone()),
        // The service's own copy of the worktree's lock is written by the program's own exclusive write, which keeps the
        //  owner's fallback for a disk that has neither a rename that refuses to replace nor hard links.
        write: crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::saving_private_files::write_exclusive_synced,
        // The program's own encoder names each entry's copies directory, so the library builds no hexadecimal text of a path.
        encode: crate::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::hex_of_path,
        // The program's own exclusive copy of one file, which the clone of a source build directory makes for every file
        //  it places: it creates the destination exclusively and shares the disk's data where the file system allows a
        //  clone, and it refuses a source that is no regular file without waiting for a writer.
        copy: crate::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_stage_file_copying::copy_file_exclusive,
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
    for entry in &entries {
        // What: a filling whose worktree a removal still holds after the bound keeps its record pending for a later round.
        // Why:  the folders filled so far are kept by that round, and this one gives the worktree's turn back.
        if !wait_while_a_removal_pauses_the_copy(claim.as_ref(), COPY_PAUSE_LONGEST).await {
            return Verdict::Retry(format!(
                "a removal of {} still holds this filling's record after {} s, so a later round fills the rest",
                item.repository.display(),
                COPY_PAUSE_LONGEST.as_secs()
            ));
        }
        // A filling of one workspace can take minutes, so the worktree the record names is proved again here, before
        //  anything of this job makes a directory there: a worktree a removal took between the queue and this drain is
        //  left exactly as it is, and the folder that removal freed is not put back.
        if let Some(verdict) = waiting_for_the_mount_prewarm(item.repository.as_path()) {
            return verdict;
        }
        if let Some(refusal) = refusal_of_a_worktree_this_repository_does_not_register(item) {
            return refusal;
        }
        source_stale = source_stale || source_build_stale(entry);
        // What: a filling that met the process or the system out of open files waits and goes on, for a bounded time.
        // Why:  another filling, a commit or a background sync closes its files meanwhile, and a filling given up on
        //       leaves the worktree without its build directory for good.
        // In TS: `let outcome = await fillOne(fill, entry); while (outcome fails with EMFILE && waited < 30s) { await wait(pause); outcome = await fillOne(fill, entry); }`
        let mut outcome: Result<(Filled, monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::FillingStats), monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::FillFailure> =
            fill_one_with_stats_classified(&fill, entry).await;
        let mut waited: std::time::Duration = std::time::Duration::ZERO;
        let mut pause: std::time::Duration = FIRST_OPEN_FILE_PAUSE;
        while let Err(failure) = &outcome
            && said_out_of_open_files(failure.reason.as_str())
            && waited < WAIT_FOR_OPEN_FILES
        {
            tokio::time::sleep(pause).await;
            waited += pause;
            pause = (pause * 2).min(LONGEST_OPEN_FILE_PAUSE);
            outcome = fill_one_with_stats_classified(&fill, entry).await;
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
    // What: a filling still out of open files keeps its record pending for the next round, which finishes it.
    // Why:  a failed record is never scanned again and leaves the worktree without its build directory.
    // In TS: `if (outOfOpenFiles(firstFailure)) return retry(firstFailure)`
    if said_out_of_open_files(first_failure.as_str()) {
        return Verdict::Retry(first_failure.clone());
    }
    // A source that disappeared while it was copied (a cleanup between its build and this filling) may be built again,
    // so a failure whose source folder was absent returns to the queue rather than staying a failed record nothing scans.
    if failures.iter().all(|(_, missing)| return *missing) {
        return Verdict::Retry(first_failure.clone());
    }
    return Verdict::Failed(first_failure.clone());
}

/// What:
///  One line a person reads about what a finished filling did.
/// Why:
///   The line names every count and duration the filling recorded,
///  in fixed field names a control checks.
fn filling_record_line(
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
fn source_build_stale(entry: &PrewarmEntry) -> bool {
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

/// What:
///  `fill_one` for a control,
/// which may not be a task of the runtime.
/// Why:
///   The filling awaits a tree clone and a Cargo child,
/// so a control enters the process's runtime once and waits there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fillOneInAControl = (fill, entry) => runOnRuntime(fillOne(fill, entry));
/// ```
#[cfg(test)]
pub(crate) fn fill_one_in_a_control(
    fill: &Fill,
    entry: &PrewarmEntry,
) -> Result<Filled, String> {
    return match monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::lazy_runtime::run_on_runtime(monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::package_repair_prewarm_job_filling::fill_one(fill, entry)) {
        Ok(filled) => filled,
        Err(refusal) => Err(format!("the filling could not run ({refusal})")),
    };
}

/// The filling's controls stay out of the release executable.
#[cfg(test)]
#[path = "package_repair_prewarm_job_tests.rs"]
mod tests;

/// The control of a workspace whose copied build state is staged before the add answers,
/// which compares the folder it found with this file's own name for it.
#[cfg(test)]
#[path = "a_staged_workspace_waits_at_its_prewarm_name_tests.rs"]
mod a_staged_workspace_waits_at_its_prewarm_name_tests;
