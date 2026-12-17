//! What:
//!  One fresh all-namespace holder scan,
//! made immediately before a destroy request,
//!  as a seam the removal calls and a control answers.
//! Why:
//!  The design requires fresh root all-namespace verification before the first snapshot delete
//!  and before the head destroy
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Removal and recovery",
//!  steps 3 and 5;
//!  `doc/planning/cli-git-zfs-worktree-implementation-plan.md`,
//!  step 9's notes),
//!  and the wrapper names the holders before each destroy
//!  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`).
//!  The scan reads `/proc` and changes nothing,
//!  and every scan answers under a nonce of its own,
//!  never the clone's request nonce,
//!  because two scans of one removal would otherwise share one.
//!  An incomplete read is reported and does not refuse by itself:
//!  the destroy-anyway decision accepts that residual,
//!  and a scan that saw no holder never proves there is none.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const scan = holders.holdersOf(clone, cloneGuid);
//! if (scan.holders.length) refuse(scan);
//! ```
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::{
    HolderScan,
    HolderScanRequest,
    scan_holders,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::mount_namespace_tasks::RootIdentity;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_other_mount_namespaces::namespace_target;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::holder_scan_mode::{
    PROC_ROOT,
    SELF_TASK,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan_text::escape_path;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holder_words_a_report_prints::{
    the_holder_line_for_a_report,
    the_process_number_of_a_scan_task,
    the_process_words_for_a_process_number,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::held_worktree_record::AHolderOfAHeldWorktree;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_podman_idle_pause::{
    the_only_podman_idle_pause,
    the_podman_pause_holder_line,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_words_of_a_scan_file_refusal::the_words_of_a_scan_file_refusal;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_tasks_a_holder_namespace_has::{
    AHolderNamespacesTasks,
    TaskHolds,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_live_process_table::TheLiveProcessTable;
use std::path::Path;

/// What:
///  The one question a removal asks the mount namespaces.
/// Why:
///  A control answers it from a value and the release answers it from `/proc`,
///  and neither the caller nor the refusal reads more than the scan's own result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface FreshHolderScan { holdersOf(dataset, guid): HolderScan }
/// ```
pub trait FreshHolderScan {
    /// Refuse an unverified service scan or one that saw another namespace at unmount.
    fn check_the_unmount_scan(
        &self,
        dataset: DatasetGuid,
        nonce: &RequestNonce,
        source: &str,
    ) -> Result<(), String>;

    /// The holders a verified unmount scan named, or why it could not be verified.
    fn unmount_scan_holders(
        &self,
        dataset: DatasetGuid,
        nonce: &RequestNonce,
        source: &str,
    ) -> Result<Vec<String>, String>;

    /// The holder namespaces whose tasks are shown to use the clone.
    ///
    /// A namespace whose tasks cannot be read is not shown to use it, and
    /// an incomplete read alone stops no removal.
    ///
    /// # Throws
    /// The scan seam's own refusal.
    fn holders_that_use_the_clone(
        &self,
        scan: &HolderScan,
    ) -> Result<Vec<String>, RemovalStop>;

    /// A fresh scan of every mount namespace for one dataset.
    ///
    /// # Throws
    ///
    /// No nonce could be made,
    /// which would bind the answer to nothing.
    fn holders_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<HolderScan, RemovalStop>;
}

/// What:
///  The release answer:
///  this machine's `/proc`,
///  this process's own namespace and root,
///  and a nonce of the scan's own.
/// Why:
///  The scan's own namespace and root say which rows are the reader's own,
///  and the nonce keeps two scans of one removal apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = TheLiveHolderScan.holdersOf(clone, guid);
/// ```
pub struct TheLiveHolderScan;

impl FreshHolderScan for TheLiveHolderScan {
    fn check_the_unmount_scan(
        &self,
        dataset: DatasetGuid,
        nonce: &RequestNonce,
        source: &str,
    ) -> Result<(), String> {
        return check_the_root_scan_before_a_delete(&ScanFile::live(), dataset, nonce, source);
    }

    fn unmount_scan_holders(
        &self,
        dataset: DatasetGuid,
        nonce: &RequestNonce,
        source: &str,
    ) -> Result<Vec<String>, String> {
        return the_root_scan_holders_before_a_delete(&ScanFile::live(), dataset, nonce, source);
    }

    fn holders_that_use_the_clone(
        &self,
        scan: &HolderScan,
    ) -> Result<Vec<String>, RemovalStop> {
        let table: TheLiveProcessTable<'_> = TheLiveProcessTable {
            records_root: Path::new(PROC_ROOT),
        };
        return Ok(holders_using_the_clone(scan, &table));
    }

    fn holders_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<HolderScan, RemovalStop> {
        let nonce: RequestNonce = RequestNonce::fresh().map_err(|refusal| {
            return RemovalStop::NoRunNonce {
                reason: refusal.message(),
            };
        })?;
        let self_task: &Path = Path::new(SELF_TASK);
        let own_namespace: Option<String> =
            namespace_target(self_task.join("ns").join("mnt").as_path());
        let readers_root: Option<RootIdentity> = RootIdentity::of(self_task.join("root").as_path());
        return Ok(scan_holders(&HolderScanRequest {
            proc_root: Path::new(PROC_ROOT),
            source: dataset,
            own_namespace: own_namespace.as_deref(),
            readers_root,
            dataset: dataset_guid,
            nonce: &nonce,
            time: now_iso(),
        }));
    }
}

/// What:
///  The holders one scan found in the shape the held-worktree record keeps.
/// Why:
///  The record needs the process number,
///  its namespace,
///  mount point and words,
///  and the scan's task path is the one place that names the process.
///
pub(crate) fn holders_for_the_record(scan: &HolderScan) -> Vec<AHolderOfAHeldWorktree> {
    let mut holders: Vec<AHolderOfAHeldWorktree> = Vec::new();
    for holder in &scan.holders {
        let pid: u32 = the_process_number_of_a_scan_task(holder.task.as_path()).unwrap_or(0);
        let words: String = the_process_words_for_a_process_number(pid, Path::new(PROC_ROOT));
        for mount in &holder.mounts {
            holders.push(AHolderOfAHeldWorktree {
                pid,
                namespace: String::from(holder.namespace()),
                mount_point: mount.mount_point.display().to_string(),
                process_words: words.clone(),
            });
        }
    }
    return holders;
}

/// What:
///  The names one scan found,
///  so a refusal and a report print the same list.
/// Why:
///  The result's holders are namespaces with mounts,
///  and a person needs the namespace and each mount it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = theHolderLines(scan);
/// ```
pub fn the_holder_lines(scan: &HolderScan) -> Vec<String> {
    return the_holder_lines_in(scan, Path::new(PROC_ROOT));
}

/// What:
///  The names one scan found,
///  read against the process tree the caller names,
///  so a control's fixture tree decides which holder is Podman's idle pause process.
/// Why:
///  The release reads `/proc` and a control reads a fixture tree,
///  and the two answer one list the refusal and the report both print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = theHolderLinesIn(scan, '/proc');
/// ```
pub(crate) fn the_holder_lines_in(
    scan: &HolderScan,
    records_root: &Path,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    // What: the words naming this process behind the mounts of this process's own namespace.
    // Why:  a person acting on a holder line needs the program, its process number and when it started,
    //  and this process is the one whose table those mounts came from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownProcess = theProcessWordsForAProcessNumber(process.pid, '/proc');
    // ```
    let own_process: String =
        the_process_words_for_a_process_number(std::process::id(), Path::new(PROC_ROOT));
    for mount in &scan.own_mounts {
        lines.push(format!(
            "this process's own namespace holds it at {} ({own_process})",
            escape_path(&mount.mount_point)
        ));
    }
    add_other_namespaces(&mut lines, scan, records_root);
    return lines;
}

/// What:
///  Name the task the scan read through and each mount its namespace held.
/// Why:
///  An unmount refusal is about the copies outside the handler's own namespace.
///  Its own slot is expected to be mounted before an unmount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const holder of scan.holders) for (const mount of holder.mounts) lines.push(describe(holder, mount));
/// ```
fn add_other_namespaces(
    lines: &mut Vec<String>,
    scan: &HolderScan,
    records_root: &Path,
) {
    // What: one holder namespace whose only process is Podman's idle pause process, and nothing when another holder
    //  or a second process in that namespace stands.
    // Why:  the line names Podman's process and the command that frees its copy only where that process alone holds
    //  the clone; every other holder keeps the line it had before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pausePid = scan.holders.length === 1 ? theOnlyPodmanIdlePause(scan.holders[0], recordsRoot) : undefined;
    // ```
    let pause_pid: Option<i32> = match scan.holders.as_slice() {
        [holder] => {
            the_only_podman_idle_pause(holder.task.as_path(), holder.namespace(), records_root)
        }
        _ => None,
    };
    for holder in &scan.holders {
        for mount in &holder.mounts {
            // What: Podman's idle pause process alone, which no removal signals, and every other holder through the
            //  report line that names its program, process number and start time.
            // Why:  prefer the words that give a person the command for Podman's own holder, and keep main's report
            //  line for every holder that is not that one process alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (pausePid !== undefined) lines.push(thePodmanPauseHolderLine(holder.namespace(), ..., pausePid));
            // else lines.push(theHolderLineForAReport(holder.namespace(), holder.task, mount.mountId, mount.mountPoint, '/proc'));
            // ```
            if let Some(pid) = pause_pid {
                lines.push(the_podman_pause_holder_line(
                    holder.namespace(),
                    escape_path(&mount.mount_point).as_str(),
                    mount.mount_id,
                    escape_path(&holder.task).as_str(),
                    pid,
                ));
                continue;
            }
            lines.push(the_holder_line_for_a_report(
                holder.namespace(),
                holder.task.as_path(),
                mount.mount_id,
                mount.mount_point.as_path(),
                Path::new(PROC_ROOT),
            ));
        }
    }
}

/// What:
///  Read the root handler's observations for this refusal alone.
/// Why:
///  The next attempt replaces the scan for this dataset.
///  A missing or mismatched result must leave the refusal intact without naming another attempt's tasks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = readTrustedScan(dataset, nonce);
/// return scan?.source === source && scan.holders.length ? describeOthers(scan) : unavailable;
/// ```
pub(super) fn the_root_scan_for_the_receipt(
    files: &ScanFile,
    dataset: DatasetGuid,
    nonce: &RequestNonce,
    source: &str,
) -> String {
    return match the_other_mounts_at_unmount(files, dataset, nonce, source) {
        Ok(Some(report)) | Err(report) => report,
        Ok(None) => the_scan_named_no_other_namespace(files, dataset, source),
    };
}

/// What:
///  Require the service's own evidence before each irreversible request.
/// Why:
///  A caller may miss a private mount the service saw even when the unmount succeeded.
///  An incomplete namespace read alone does not identify a holder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const report = otherMountsAtUnmount(files, dataset, nonce, source);
/// if (report !== undefined) throw new Error(report);
/// ```
pub(super) fn check_the_root_scan_before_a_delete(
    files: &ScanFile,
    dataset: DatasetGuid,
    nonce: &RequestNonce,
    source: &str,
) -> Result<(), String> {
    return match the_other_mounts_at_unmount(files, dataset, nonce, source)? {
        Some(report) => Err(report),
        None => Ok(()),
    };
}

/// What:
///  The words for a root scan file that answered this request and named no other mount namespace.
/// Why:
///  The next attempt replaces the scan for this dataset,
///  so the report names what the verified file said without naming another request's tasks,
///  and it never calls a valid clear answer an absent or older file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const path = scanFolder.join(entryName(dataset));
/// return `the root holder scan file at ${path} answers this request and named no other mount namespace holding ${source}`;
/// ```
fn the_scan_named_no_other_namespace(
    files: &ScanFile,
    dataset: DatasetGuid,
    source: &str,
) -> String {
    let path: std::path::PathBuf = files.folder().join(files.entry_name(dataset));
    return format!(
        "the root holder scan file at `{}` answers this request and named no other mount namespace holding `{source}`, so the holder the handler named is not named by another namespace of that scan.",
        escape_path(&path)
    );
}

/// What:
///  The words for a root scan file that named another clone than the one at hand.
/// Why:
///  The file is named by the GUID the reader asked for,
///  and one whose own text names another clone cannot name this clone's holders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return `the root holder scan file at ${path} is unreadable for ${source}: it names ${found}`;
/// ```
fn the_scan_file_names_another_clone(
    files: &ScanFile,
    dataset: DatasetGuid,
    source: &str,
    found: &str,
) -> String {
    let path: std::path::PathBuf = files.folder().join(files.entry_name(dataset));
    return format!(
        "the root holder scan file at `{}` is unreadable for `{source}`: it names `{found}` instead.",
        escape_path(&path)
    );
}

/// What:
///  Return the other namespaces in the verified scan,
///  or no report when it saw none.
/// Why:
///  The service's own slot was still mounted when it took this reading.
///  After the unmount the caller takes a new reading which also checks its own namespace.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const scan = readForRequest(dataset, nonce);
/// if (scan.source !== source) throw new Error(noMatchingList());
/// return scan.holders.length ? describe(scan) : undefined;
/// ```
fn the_other_mounts_at_unmount(
    files: &ScanFile,
    dataset: DatasetGuid,
    nonce: &RequestNonce,
    source: &str,
) -> Result<Option<String>, String> {
    let scan = match files.read_the_scan_file(dataset, nonce) {
        Ok(scan) if scan.source == source => scan,
        Ok(other) => {
            return Err(the_scan_file_names_another_clone(
                files,
                dataset,
                source,
                other.source.as_str(),
            ));
        }
        Err(refusal) => {
            debug(
                "theOtherMountsAtUnmount",
                format!("the holder scan for {source} was refused: {refusal:?}").as_str(),
            );
            // What: the sentence saying the file is absent, unreadable or older, never that no holder exists.
            // Why:  the holder that stopped the unmount is unknown when its file did not answer,
            //  and a person must look at the file rather than trust a clear answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return Err(`${theWordsOfAScanFileRefusal(refusal)} Retry the removal to request a fresh scan.`);
            // ```
            return Err(format!(
                "the holders of `{source}` are not named because {} Retry the removal to request a fresh scan.",
                the_words_of_a_scan_file_refusal(&refusal)
            ));
        }
    };
    let mut lines = Vec::new();
    add_other_namespaces(&mut lines, &scan, Path::new(PROC_ROOT));
    if lines.is_empty() {
        return Ok(None);
    }
    let report = format!(
        "At {} the root scan of `{}` reported the following mounts. {} namespace read(s) were incomplete.\n{}\nEach holder names the process its task path names, with the program and the time it started. A task number can be reused after the process ends, so check what still holds the mount before stopping a job.",
        scan.time,
        scan.source,
        scan.incomplete_reads(),
        lines.join("\n")
    );
    return Ok(Some(report));
}

/// What:
///  Classify each holder namespace: one whose task is shown to use the clone
///  (working directory, root, open file, running program or mapping under a mount)
///  names the holder namespace; one whose tasks show none is mount-only.
/// Why:
///  A program that holds only a copy of the mount (Steam's container) and one
///  that uses a file in the clone are told apart by the same per-task reads the
///  forced act uses.  A task whose read is refused is not shown to use it, so an
///  incomplete read alone stops no removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const using = holdersUsingTheClone(scan, namespaces);
/// ```
pub(crate) fn holders_using_the_clone(
    scan: &HolderScan,
    namespaces: &dyn AHolderNamespacesTasks,
) -> Vec<String> {
    let mut using: Vec<String> = Vec::new();
    for holder in &scan.holders {
        let points: Vec<std::path::PathBuf> = holder
            .mounts
            .iter()
            .map(|mount| return mount.mount_point.clone())
            .collect();
        let Ok(tasks) = namespaces.the_processes_of(holder.namespace.as_str()) else {
            continue;
        };
        for task in tasks {
            if let TaskHolds::Holds(how) =
                namespaces.why_this_task_holds(task.as_path(), points.as_slice())
            {
                let pid: String = task
                    .file_name()
                    .and_then(|name| return name.to_str())
                    .map_or_else(|| return String::from("?"), String::from);
                using.push(format!(
                    "namespace {} at {} is used by process {pid} in {}",
                    holder.namespace,
                    points
                        .iter()
                        .map(|point| return point.display().to_string())
                        .collect::<Vec<String>>()
                        .join(", "),
                    how.said()
                ));
                break;
            }
        }
    }
    return using;
}

/// What:
///  The holders a verified unmount scan named, or the reason it could not be verified.
/// Why:
///  A missing or mismatched scan is a missing answer and still stops the
///  removal; a valid scan naming only mount holders is told apart from it here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holders = theRootScanHoldersBeforeADelete(files, dataset, nonce, source);
/// ```
pub(crate) fn the_root_scan_holders_before_a_delete(
    files: &ScanFile,
    dataset: DatasetGuid,
    nonce: &RequestNonce,
    source: &str,
) -> Result<Vec<String>, String> {
    let scan = match files.read_the_scan_file(dataset, nonce) {
        Ok(scan) if scan.source == source => scan,
        Ok(other) => {
            return Err(the_scan_file_names_another_clone(
                files,
                dataset,
                source,
                other.source.as_str(),
            ));
        }
        Err(refusal) => {
            return Err(format!(
                "the holders of `{source}` are not named because {} Retry the removal to request a fresh scan.",
                the_words_of_a_scan_file_refusal(&refusal)
            ));
        }
    };
    let mut lines = Vec::new();
    add_other_namespaces(&mut lines, &scan, Path::new(PROC_ROOT));
    return Ok(lines);
}

/// What:
///  Simulate the handler's clear report only in tests with a simulated unmount.
/// Why:
///  The guest's pool and the caller's fresh namespace scan are real,
///  but its fixture has no service to publish an unmount record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const guest = { checkTheUnmountScan: () => {}, holdersOf: live.holdersOf };
/// ```
#[cfg(test)]
pub(crate) struct TheScanAfterASimulatedUnmount;

#[cfg(test)]
impl FreshHolderScan for TheScanAfterASimulatedUnmount {
    fn check_the_unmount_scan(
        &self,
        _dataset: DatasetGuid,
        _nonce: &RequestNonce,
        _source: &str,
    ) -> Result<(), String> {
        return Ok(());
    }

    fn unmount_scan_holders(
        &self,
        _dataset: DatasetGuid,
        _nonce: &RequestNonce,
        _source: &str,
    ) -> Result<Vec<String>, String> {
        return Ok(Vec::new());
    }

    fn holders_that_use_the_clone(
        &self,
        scan: &HolderScan,
    ) -> Result<Vec<String>, RemovalStop> {
        let table: TheLiveProcessTable<'_> = TheLiveProcessTable {
            records_root: Path::new(PROC_ROOT),
        };
        return Ok(holders_using_the_clone(scan, &table));
    }

    fn holders_of(
        &self,
        dataset: &str,
        dataset_guid: DatasetGuid,
    ) -> Result<HolderScan, RemovalStop> {
        return TheLiveHolderScan.holders_of(dataset, dataset_guid);
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "fresh_holder_scan_tests.rs"]
mod tests;
