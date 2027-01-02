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
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_words_of_a_scan_file_refusal::the_words_of_a_scan_file_refusal;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::removal_stop::RemovalStop;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_live_process_table::TheLiveProcessTable;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holders_that_use_the_clone::holders_using_the_clone;
use std::path::Path;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_refusal_names::{
    TheHoldersARefusalNames,
    the_holders_a_refusal_names,
};
use super::the_report_of_a_root_scan::the_report_of_the_root_scan;
/// The search for who keeps a refused dataset busy.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::who_keeps_a_refused_destroy_busy::{
    SEARCH_BOUND,
    TheRefusedDestroySearch,
    WhoKeepsItBusy,
    who_keeps_it_busy,
};
use super::the_holder_lines_a_scan_prints::{
    add_other_namespaces,
    add_own_namespace_path_holders,
};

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

    /// The holders a verified unmount scan named,
    /// or why it could not be verified.
    fn unmount_scan_holders(
        &self,
        dataset: DatasetGuid,
        nonce: &RequestNonce,
        source: &str,
    ) -> Result<Vec<String>, String>;

    /// The holder namespaces whose tasks are shown to use the clone.
    ///
    /// A namespace whose tasks cannot be read is not shown to use it,
    /// and an incomplete read alone stops no removal.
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

    /// What:
    ///  Who keeps a dataset busy that the pool refused to destroy.
    ///  `&Path` is a borrowed path.
    /// Why:
    ///  A user of the dataset that names it in no mount table row is found only by looking for the worktree's folder.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// whoKeepsItBusy(dataset: string, worktree: string): Found;
    /// ```
    fn who_keeps_it_busy(
        &self,
        dataset: &str,
        worktree: &Path,
    ) -> WhoKeepsItBusy;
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
    fn who_keeps_it_busy(
        &self,
        dataset: &str,
        worktree: &Path,
    ) -> WhoKeepsItBusy {
        // What: `&[...]` lends a list of one path.
        // Why:  the worktree is the one place whose use keeps its dataset.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return whoKeepsItBusy({ procRoot: '/proc', dataset, places: [worktree], bound: SEARCH_BOUND });
        // ```
        return who_keeps_it_busy(&TheRefusedDestroySearch {
            proc_root: Path::new(PROC_ROOT),
            dataset,
            places: &[worktree.to_path_buf()],
            bound: SEARCH_BOUND,
        });
    }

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
        let nonce: RequestNonce = match RequestNonce::fresh() {
            Ok(nonce) => nonce,
            Err(refusal) => {
                return Err(RemovalStop::NoRunNonce {
                    reason: refusal.message(),
                });
            }
        };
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
    return match the_other_mounts_at_unmount(files, dataset, nonce, source, true) {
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
    return match the_other_mounts_at_unmount(files, dataset, nonce, source, false)? {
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
    include_own_path_holders: bool,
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
    // Put open files and current directories in sight before the list of
    // propagated mount copies, which can include every system service.
    // After a successful unmount no process of this namespace can keep the clone:
    // an open file or a working folder there would have made the unmount answer EBUSY.
    if include_own_path_holders {
        add_own_namespace_path_holders(&mut lines, &scan, Path::new(PROC_ROOT));
    }
    // What: the copies that follow the host's unmount and that nothing uses, counted and left out of the list.
    // Why:  they hold nothing, and listing them buries what does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const told = theHoldersARefusalNames(scan, '/proc');
    // ```
    let told: TheHoldersARefusalNames = the_holders_a_refusal_names(&scan, Path::new(PROC_ROOT));
    add_other_namespaces(&mut lines, &told.named, Path::new(PROC_ROOT));
    if lines.is_empty() && told.followers_not_named == 0 {
        return Ok(None);
    }
    return Ok(Some(the_report_of_the_root_scan(
        &scan,
        lines.as_slice(),
        &told,
    )));
}

/// What:
///  The holders a verified unmount scan named,
///  or the reason it could not be verified.
/// Why:
///  A missing or mismatched scan is a missing answer and still stops the removal;
///  a valid scan naming only mount holders is told apart from it here.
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
    add_own_namespace_path_holders(&mut lines, &scan, Path::new(PROC_ROOT));
    return Ok(lines);
}

#[cfg(test)]
pub(crate) struct TheScanAfterASimulatedUnmount;

#[cfg(test)]
impl FreshHolderScan for TheScanAfterASimulatedUnmount {
    fn who_keeps_it_busy(
        &self,
        dataset: &str,
        worktree: &Path,
    ) -> WhoKeepsItBusy {
        return TheLiveHolderScan.who_keeps_it_busy(dataset, worktree);
    }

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

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "fresh_holder_scan_followers_tests.rs"]
mod followers_tests;
