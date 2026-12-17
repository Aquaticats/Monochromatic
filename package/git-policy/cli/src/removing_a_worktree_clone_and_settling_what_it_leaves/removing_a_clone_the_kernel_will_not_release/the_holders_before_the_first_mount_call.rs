//! What:
//!  The read every removal makes before an unmount turn's first mount call:
//!  root's holder scan of the clone's dataset,
//!  the scan file published beside the receipt,
//!  and the answer the count this removal carried makes of what the scan named:
//!  the read-only preflight over every holder namespace for a forced removal,
//!  and a refusal for a surviving mount under any force count.
//! Why:
//!  "No forced removal may end a process or change a mount before it knows it can
//!  finish with every holder namespace it will meet.
//!  The preflight is read-only
//!  and runs over every holder namespace before the first structural act,
//!  the first signal and the first unmount"
//!  (`doc/planning/cli-git-zfs-forced-removal-holders-ended-and-caller-spared-design.md`,
//!  "The preflight",
//!  and its step list's third step).
//!  The handler's unmount turn was the first change a two-force removal made,
//!  so a person learned of a holder in another mount namespace only after the
//!  clone had left its slot and the entry had published the destruction plan,
//!  which no cancellation restores
//!  (`doc/troubleshooting/the-forced-removals-order-unmounts-before-the-scan-the-accepted-design-puts-first.md`).
//!  The order this file builds is the design's and nothing else of its step list:
//!  the account's own refusals still run in the entry before the unmount,
//!  the endings still run in the act after the plan,
//!  and this read carries neither the never-end set nor a plan.
//!  A holder only root can read is what it adds:
//!  another account's task or a system unit's,
//!  which no read of the account's own processes names.
//!  The owner answered on 2026-12-07 that root scans at every removal
//!  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`,
//!  "The owner's answer of 2026-12-07:
//!  root scans at every removal"),
//!  so an ordinary removal makes the same scan and files the same file,
//!  and the force word keeps only its other part:
//!  an ordinary removal ends no holder and alters no holder namespace,
//!  so a holder the scan named stops it before its first mount call.
//!  A successful forced preflight leaves mounts unchanged too.
//!  A surviving copy must stop the handler before a less privileged scan can miss it.
//!  A scan's own unfinished reads refuse nothing
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "One answer of 2026-12-01:
//!  no unfinished read of the holder scan stops a two-force removal"),
//!  and the count the scan answers is reported;
//!  a namespace this read cannot enter or read a table of is a blind spot and does refuse,
//!  before anything acts (the design,
//!  "A read the handler cannot make is a blind spot").
//!  The unmount folder asks this file through a seam of its own
//!  (`making_and_mounting_a_worktree_clone/unmounting_a_zfs_clone_folder/unmount_turn_preflight.rs`),
//!  because the two folders sit in a loop the crate's `rust/folder-uses-links`
//!  rule lets lose a use and never gain one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const preflight = ThePreflightTheUnmountTurnMakes.live();
//! const refused = preflight.beforeTheFirstMountCall(slot);   // the turn's refusal, or nothing
//! ```

use super::holder_preflight::{
    AHolderProvedEndable,
    ALockedNamespaceTheActEnds,
    ForcedRefusal,
    PreflightReads,
    plan_the_forced_removal,
};
use super::holder_scan_file::ScanFile;
use super::holders_that_use_the_clone::holder_uses_the_clone;
use super::receiver_closure::{
    MountRow,
    NamespaceTable,
};
use super::the_live_process_table::TheLiveProcessTable;
use super::the_mount_table_the_act_reads::{
    row_of,
    rows_of,
};
use super::the_reads_inside_a_holder_namespace::{
    MOUNTINFO_PATH,
    TheChildThatEntersAHolderNamespace,
    TheReadsInsideAHolderNamespace,
    the_holder_the_scan_named,
    the_readers_own_namespace,
};
use super::the_sentence_of_a_refusal_of_the_read::{
    refused,
    refused_by_a_locked_holder,
    the_blind_spots,
    the_copy_the_slot_states,
    the_mounts_the_preflight_still_sees,
    the_sentence_of_a_refused_namespace,
};
use super::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks;
use super::the_tasks_the_act_weighs::{
    AnEmptyNamespace,
    TheHoldersAReadWeighs,
    the_tasks_the_act_weighs,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::{
    HolderScan,
    HolderScanRequest,
    scan_holders,
    the_machines_own_root,
};
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::{
    MOUNT_TABLE_LIMIT,
    read_plain_text_at,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::the_holders_a_forced_removal_hands_over::AHolderTheScanNamed;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::UnmountOutcome;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::{
    ThePreflightBeforeTheBind,
    TheSlotTheBindIsAbout,
};
use std::path::{
    Path,
    PathBuf,
};

/// The tree the kernel's process records are read under when a caller names none.
/// Why:
///  A release reads `/proc` and a control reads a fixture tree,
///  so the root travels with the value rather than being a constant in each read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROC = '/proc';
/// ```
pub(crate) const PROC_ROOT: &str = "/proc";

/// What:
///  The unmount turn's own preflight:
///  where the kernel's records are read,
///  where the scan's text is published,
///  and the two reads it makes.
/// Why:
///  The turn asks this value before its first mount call,
///  and a control hands it a fixture `/proc`,
///  a fixture scan folder and its own two reads,
///  so the order,
///  the carrier and each refusal are shown without root and without a mount.
///  Every removal asks it,
///  and the count a removal carried decides only which answer the holders the scan named get.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const preflight = ThePreflightTheUnmountTurnMakes.live();
/// const refusal = preflight.beforeTheFirstMountCall(slot);
/// ```
pub(crate) struct ThePreflightTheUnmountTurnMakes<'a> {
    /// The tree the kernel's process records are read under,
    /// which the release answers with `/proc`.
    pub(crate) proc_root: PathBuf,
    /// Where the scan's own text is published,
    /// which the release answers with root's results folder.
    pub(crate) scan_file: ScanFile,
    /// The read of one holder namespace's table from inside it,
    /// or nothing for the release's own child.
    pub(crate) inside: Option<&'a dyn TheReadsInsideAHolderNamespace>,
    /// The read of one holder namespace's tasks,
    /// or nothing for the kernel's own process table.
    pub(crate) namespaces: Option<&'a dyn AHolderNamespacesTasks>,
}

impl ThePreflightTheUnmountTurnMakes<'static> {
    /// What:
    ///  The release's own preflight:
    ///  `/proc`,
    ///  root's results folder,
    ///  and the two live reads.
    /// Why:
    ///  The handler answers a request from the machine it runs on,
    ///  and a control's fixtures stand beside this constructor rather than in the turn.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const preflight = ThePreflightTheUnmountTurnMakes.live();
    /// ```
    pub(crate) fn live() -> ThePreflightTheUnmountTurnMakes<'static> {
        return ThePreflightTheUnmountTurnMakes {
            proc_root: PathBuf::from(PROC_ROOT),
            scan_file: ScanFile::live(),
            inside: None,
            namespaces: None,
        };
    }
}

impl ThePreflightBeforeTheBind for ThePreflightTheUnmountTurnMakes<'_> {
    fn before_the_first_mount_call(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Option<UnmountOutcome> {
        return self.the_holders_before_the_first_mount_call(at);
    }
}

/// Whether every mount one holder namespace holds of the clone follows the host's unmount.
/// Why:
///  A mount under a shared parent carries `shared:` or `master:`,
///  and the trial showed the host's unmount at the slot takes such a copy away,
///  so the namespace is not a holder the removal must stop for.
fn every_copy_follows(
    rows: &[MountRow],
    holder: &crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder,
) -> bool {
    let mut mounted: usize = 0;
    for mount in &holder.mounts {
        let Some(row) = rows
            .iter()
            .find(|row| return u64::from(row.mount_id) == mount.mount_id)
        else {
            return false;
        };
        mounted += 1;
        if row.shared.is_empty() && row.master.is_none() {
            return false;
        }
    }
    return mounted > 0;
}

/// The holders the removal still stops for:
/// every namespace whose clone mounts do not all follow the host's unmount,
/// and every namespace whose table could not be read,
/// because a read the handler cannot make is a blind spot and refuses.
fn holders_that_stop_the_unmount(
    scan: &HolderScan,
    at: &TheSlotTheBindIsAbout<'_>,
    inside: &dyn TheReadsInsideAHolderNamespace,
) -> HolderScan {
    let mut kept: Vec<crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder> = Vec::new();
    for holder in &scan.holders {
        match inside.the_table_in(holder, at.slot_path) {
            Ok((table, _at)) => {
                let rows: Vec<MountRow> = rows_of(table.as_str());
                if !every_copy_follows(rows.as_slice(), holder) {
                    kept.push(holder.clone());
                }
            }
            Err(_) => kept.push(holder.clone()),
        }
    }
    return HolderScan {
        holders: kept,
        ..scan.clone()
    };
}

impl ThePreflightTheUnmountTurnMakes<'_> {
    /// What:
    ///  Scan the clone's dataset,
    ///  publish the scan's own text beside the receipt,
    ///  then answer what the count this removal carried makes of the holders the scan named.
    /// Why:
    ///  The scan file is published where the scan ran and before the read,
    ///  so a refusal leaves the file standing and the wrapper names what root found,
    ///  and a scan that fell short is reported and refuses nothing.
    ///
    /// Answers the turn's refusal where the scan file could not be published,
    /// a holder namespace could not be read or weighed,
    /// the decision refused the state the reads showed,
    /// or a holder the scan named meets a removal that ends none,
    /// and nothing where the removal may go on.
    fn the_holders_before_the_first_mount_call(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Option<UnmountOutcome> {
        let scan: HolderScan = match self.file_the_scan_for_the_request(at) {
            Ok(scan) => scan,
            Err(said) => {
                return Some(refused(
                    ForcedRefusal::Blind {
                        reads: vec![said],
                    },
                    at.slot_path,
                ));
            }
        };
        let unfinished: usize = scan.incomplete_reads();
        if unfinished > 0 {
            crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug(
                "thePreflightTheUnmountTurnMakes",
                format!(
                    "the holder scan of `{}` could not finish {unfinished} reads, and no unfinished read of the scan stops a removal",
                    at.dataset_name
                )
                .as_str(),
            );
        }
        let the_child: TheChildThatEntersAHolderNamespace = TheChildThatEntersAHolderNamespace;
        let inside: &dyn TheReadsInsideAHolderNamespace = self.inside.unwrap_or(&the_child);
        let remaining: HolderScan = holders_that_stop_the_unmount(&scan, at, inside);
        if remaining.holders.len() != scan.holders.len()
            && let Err(error) = self.scan_file.publish_the_scan_file(&remaining)
        {
            return Some(refused(
                ForcedRefusal::Blind {
                    reads: vec![format!(
                        "the holder scan's own text could not be published beside the receipt: {error:?}"
                    )],
                },
                at.slot_path,
            ));
        }
        // Read every forced refusal before the generic holder report. The plan is read-only.
        // Even a task with no open path can keep a private mount after a successful preflight.
        if at.forced {
            if let Some(refusal) = self.the_preflight_of(&remaining, at) {
                return Some(refusal);
            }
            return the_mounts_the_preflight_still_sees(&remaining, at, self.proc_root.as_path());
        }
        let live: TheLiveProcessTable<'_> = TheLiveProcessTable {
            records_root: self.proc_root.as_path(),
        };
        let namespaces: &dyn AHolderNamespacesTasks = self.namespaces.unwrap_or(&live);
        let using: Vec<NamespaceHolder> = remaining
            .holders
            .iter()
            .filter(|holder| return holder_uses_the_clone(holder, namespaces))
            .cloned()
            .collect();
        if using.is_empty() {
            return None;
        }
        let stopped: HolderScan = HolderScan {
            holders: using,
            ..remaining
        };
        return the_mounts_the_preflight_still_sees(&stopped, at, self.proc_root.as_path());
    }

    /// What:
    ///  Scan the clone's dataset under this request and publish the scan's own text beside the receipt,
    ///  answering the scan and no refusal.
    /// Why:
    ///  The wrapper checks the root scan filed under a request's nonce before every delete,
    ///  so a finished staged unmount that answers done files its scan too;
    ///  the scan can fail to publish without turning that answer into a refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const scan = fileTheScanForTheRequest({ dataset, nonce, source });
    /// ```
    pub(crate) fn file_the_scan_for_the_request(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Result<HolderScan, String> {
        // What: this process's own mount namespace, which tells the scan's own mounts from another namespace's.
        // Why:  the request borrows the text for the length of the scan, so the value is named here rather than built
        //       inside the request.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const own = readersOwnNamespace();
        // ```
        let own_namespace: Option<String> = the_readers_own_namespace();
        let scan: HolderScan = scan_holders(&HolderScanRequest {
            proc_root: self.proc_root.as_path(),
            source: at.dataset_name,
            own_namespace: own_namespace.as_deref(),
            readers_root: the_machines_own_root(),
            dataset: at.dataset,
            nonce: at.nonce,
            time: now_iso(),
        });
        if let Err(error) = self.scan_file.publish_the_scan_file(&scan) {
            return Err(format!(
                "the holder scan's own text could not be published beside the receipt: {error:?}"
            ));
        }
        return Ok(scan);
    }

    /// What:
    ///  The read-only preflight over every holder namespace the scan named,
    ///  with the handler's own namespace as the one the copy is taken out of.
    /// Why:
    ///  Each namespace's table is read from inside it,
    ///  its tasks are weighed,
    ///  and the design's own decision is asked over the whole reading,
    ///  so a refusal names the namespace that cannot be finished with and nothing was bound,
    ///  moved or ended when it is printed.
    ///
    /// Answers the turn's refusal where the handler's own table or one holder namespace's table could not be read,
    /// a namespace's tasks could not be weighed,
    /// or the decision refused the state the readings showed,
    /// and nothing where the removal may go on.
    fn the_preflight_of(
        &self,
        scan: &HolderScan,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Option<UnmountOutcome> {
        // What: the handler's own table, read where this process stands, with the row the clone has at the slot.
        // Why:  the acting namespace needs no `setns` because the handler already stands in it, and its copy is the
        //       row every other namespace's table is compared with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ownRows = rowsOf(readText('/proc/self/mountinfo')); const copy = rowOf(ownRows, slot.mountId) ?? theSlotStates;
        // ```
        let own_table: String = match read_plain_text_at(
            Path::new(MOUNTINFO_PATH),
            MOUNT_TABLE_LIMIT,
        ) {
            Ok(table) => table,
            Err(error) => {
                return Some(refused(
                    ForcedRefusal::Blind {
                        reads: vec![format!(
                            "{MOUNTINFO_PATH} could not be read ({error}), so the clone's own mount namespace was not read"
                        )],
                    },
                    at.slot_path,
                ));
            }
        };
        let own_rows: Vec<MountRow> = rows_of(own_table.as_str());
        let copy: MountRow = row_of(own_rows.as_slice(), at.mount_id)
            .unwrap_or_else(|| return the_copy_the_slot_states(at));
        let own_namespace: String = the_readers_own_namespace().unwrap_or_default();
        let mut tables: Vec<NamespaceTable> = vec![NamespaceTable {
            namespace: own_namespace.clone(),
            rows: own_rows,
            at_the_slot: Some(copy.clone()),
        }];
        let mut handled: Vec<String> = vec![own_namespace.clone()];
        let mut locked: Vec<ALockedNamespaceTheActEnds> = Vec::new();
        let mut proved_endable: Vec<AHolderProvedEndable> = Vec::new();
        let mut met: Vec<String> = Vec::new();
        // What: the read of one namespace's table, which is the release's own child where a caller stated none.
        // Why:  a control has no namespace descriptor to enter, so the seam is optional and the release's read stands
        //       behind it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const inside = this.inside ?? new TheChildThatEntersAHolderNamespace();
        // ```
        let the_child: TheChildThatEntersAHolderNamespace = TheChildThatEntersAHolderNamespace;
        let inside: &dyn TheReadsInsideAHolderNamespace = self.inside.unwrap_or(&the_child);
        // What: the read of one namespace's tasks, which is the kernel's own table where a caller stated none.
        // Why:  the tree the records are read under is this arm's own, so the live table borrows it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const live = new TheLiveProcessTable(this.procRoot);
        // const namespaces = this.namespaces ?? live;
        // ```
        let live: TheLiveProcessTable<'_> = TheLiveProcessTable {
            records_root: self.proc_root.as_path(),
        };
        let namespaces: &dyn AHolderNamespacesTasks = self.namespaces.unwrap_or(&live);
        for holder in &scan.holders {
            let (table, at_the_slot): (String, Option<u32>) =
                match inside.the_table_in(holder, at.slot_path) {
                    Ok(read) => read,
                    Err(refused) => {
                        met.push(the_sentence_of_a_refused_namespace(&refused, holder));
                        continue;
                    }
                };
            let rows: Vec<MountRow> = rows_of(table.as_str());
            if every_copy_follows(rows.as_slice(), holder) {
                continue;
            }
            // What: one entry per holder namespace, which is what the weighing asks about, kept alive for the call
            //       that borrows it.
            // Why:  a slice of a temporary borrows a value the call would outlive, and the namespace is one entry.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const named = [theHolderTheScanNamed(holder)];
            // ```
            let named: Vec<AHolderTheScanNamed> = vec![the_holder_the_scan_named(holder)];
            let weighed = match the_tasks_the_act_weighs(
                &TheHoldersAReadWeighs {
                    records_root: self.proc_root.as_path(),
                    holders: named.as_slice(),
                },
                &|pid| {
                    return super::process_session_record::read_process_record(
                        self.proc_root.as_path(),
                        pid,
                    );
                },
                namespaces,
                AnEmptyNamespace::IsNoRefusalYet,
            ) {
                Ok(weighed) => weighed,
                Err(cannot_end) => {
                    // What: the weighing refuses a namespace rather than one process, so the number the design's
                    //       third sentence never prints is zero, and its own sentence is the whole reason.
                    // Why:  a number no process holds would be a fact about nothing, and a person reads the reason.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return refused({ kind: 'unendable', because: cannotEnd.said }, slot.path);
                    // ```
                    return Some(refused(
                        ForcedRefusal::Unendable {
                            holder: 0,
                            because: cannot_end.said,
                        },
                        at.slot_path,
                    ));
                }
            };
            let mut held: Vec<AHolderProvedEndable> = Vec::with_capacity(weighed.weighed.len());
            for task in &weighed.weighed {
                held.push(task.holder.proved);
            }
            if held.is_empty() && namespaces.is_locked(holder.task.as_path()) {
                // What: a locked namespace whose tasks this read proved none of, which is the locked holder the design
                //       refuses at the preflight rather than stopping through the account's own manager.
                // Why:  the kernel locked every mount such a namespace received, so its tasks are the one thing that
                //       frees the copy, and a namespace with none of them has no way out.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // locked.push({ namespace: holder.namespace, holder: String(holder.task), tasks: [] });
                // ```
                locked.push(ALockedNamespaceTheActEnds {
                    namespace: holder.namespace.clone(),
                    holder: holder.task.display().to_string(),
                    tasks: Vec::new(),
                });
            }
            proved_endable.extend(held);
            handled.push(holder.namespace.clone());
            tables.push(NamespaceTable {
                namespace: holder.namespace.clone(),
                at_the_slot: at_the_slot.and_then(|mount| {
                    return row_of(rows.as_slice(), u64::from(mount));
                }),
                rows,
            });
        }
        let blind: Vec<String> = the_blind_spots(scan, met);
        return match plan_the_forced_removal(&PreflightReads {
            dataset: at.dataset_name,
            tables: tables.as_slice(),
            acting: own_namespace.as_str(),
            copy: &copy,
            handled: handled.as_slice(),
            protected: None,
            detached: false,
            blind: blind.as_slice(),
            unenterable: &[],
            locked: locked.as_slice(),
            parents_not_the_checkout: &[],
            structural: &[],
            unendable: &[],
            proved_endable: proved_endable.as_slice(),
            no_destination: &[],
            handle_proved: false,
        }) {
            Ok(_plan) => None,
            Err(ForcedRefusal::Locked {
                namespace,
                holder,
            }) => Some(refused_by_a_locked_holder(&namespace, &holder, scan, at)),
            Err(other) => Some(refused(other, at.slot_path)),
        };
    }
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_holders_before_the_first_mount_call_tests.rs"]
mod tests;
