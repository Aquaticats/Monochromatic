//! What:
//!  The read the forced arm makes before an unmount turn's first mount call:
//!  root's holder scan of the clone's dataset,
//!  the scan file published beside the receipt,
//!  the read-only preflight over every holder namespace the scan named,
//!  and the refusal each unusable answer is.
//! Why:
//!  "No forced removal may end a process or change a mount before it knows it can
//!  finish with every holder namespace it will meet. The preflight is read-only
//!  and runs over every holder namespace before the first structural act, the
//!  first signal and the first unmount"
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
//!  A scan's own unfinished reads refuse nothing
//!  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//!  "One answer of 2026-12-01:
//!  no unfinished read of the holder scan stops a two-force removal"),
//!  and the count the scan answers is reported;
//!  a namespace this read cannot enter or read a table of is a blind spot and
//!  does refuse, before anything acts (the design,
//!  "A read the handler cannot make is a blind spot").
//!  The unmount folder asks this file through a seam of its own
//!  (`worktree_clone_unmount/unmount_turn_preflight.rs`),
//!  because the two folders sit in a loop the crate's `rust/folder-uses-links`
//!  rule lets lose a use and never gain one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const preflight = ThePreflightTheForcedArmMakes.live();
//! const refused = preflight.beforeTheFirstMountCall(slot);   // the turn's refusal, or nothing
//! ```

use super::forced_removal_words::RefusalWord;
use super::holder_preflight::{
    ALockedNamespaceTheActEnds,
    AHolderProvedEndable,
    ForcedRefusal,
    PreflightReads,
    plan_the_forced_removal,
};
use super::holder_scan_file::ScanFile;
use super::mount_namespace_child::{
    ActOutcome,
    ActReport,
    run_in,
};
use super::namespace_owner::open_a_namespace;
use super::receiver_closure::{
    MountRow,
    NamespaceTable,
};
use super::the_live_process_table::TheLiveProcessTable;
use super::the_namespace_listing::OUR_MOUNT_NAMESPACE;
use super::the_mount_table_the_act_reads::{
    row_of,
    rows_of,
    topmost_at,
};
use super::the_refusal_sentences::{
    TheHolder,
    WhatTheRemovalHasChanged,
    WhyNotStopped,
    a_holder_that_would_not_end,
    a_locked_holder,
    what_the_removal_has_changed,
};
use super::the_tasks_a_holder_namespace_has::AHolderNamespacesTasks;
use super::the_tasks_the_act_weighs::{
    AnEmptyNamespace,
    TheHoldersAReadWeighs,
    the_tasks_the_act_weighs,
};
use crate::clone_holder_scan::held_mounts::HeldMount;
use crate::clone_holder_scan::holder_scan::{
    HolderScan,
    HolderScanRequest,
    scan_holders,
};
use crate::clone_holder_scan::incomplete_reads::IncompleteRead;
use crate::clone_holder_scan::namespace_holder::NamespaceHolder;
use crate::foundation::iso_time::now_iso;
use crate::foundation::the_holders_a_forced_removal_hands_over::{
    AHeldMount,
    AHolderTheScanNamed,
};
use crate::plain_file::{
    MOUNT_TABLE_LIMIT,
    read_plain_text_at,
};
use crate::worktree_clone_unmount::unmount_turn::UnmountOutcome;
use crate::worktree_clone_unmount::unmount_turn_preflight::{
    ThePreflightBeforeTheBind,
    TheSlotTheBindIsAbout,
};
use std::path::{
    Path,
    PathBuf,
};

/// The file the kernel lists the mounts of the namespace a reader stands in.
/// Why:
///  The child that enters one holder namespace reads its own table there, and
///  the handler's own table is read from the same file, so the two spellings of
///  one path cannot drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MOUNTINFO = '/proc/self/mountinfo';
/// ```
const MOUNTINFO_PATH: &str = "/proc/self/mountinfo";

/// The tree the kernel's process records are read under when a caller names none.
/// Why:
///  A release reads `/proc` and a control reads a fixture tree,
///  so the root travels with the value rather than being a constant in each
///  read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PROC = '/proc';
/// ```
const PROC_ROOT: &str = "/proc";

/// What:
///  Why one holder namespace could not be read from inside,
///  and which call answered.
/// Why:
///  A namespace this build may not enter and a table that could not be read are
///  two different things for a person to look at,
///  and the kernel's own errno is what tells a blind spot (`EACCES` or `EPERM`)
///  from a namespace whose reach refused (the design, "The preflight").
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ARefusedNamespaceRead = { at: string; errno?: number; said: string };
/// ```
pub(crate) struct ARefusedNamespaceRead {
    /// The file or the call the read was made of,
    /// which the refusal's sentence names.
    pub(crate) at: String,
    /// The kernel's errno,
    /// when the kernel answered one.
    pub(crate) errno: Option<i32>,
    /// What the call answered.
    pub(crate) said: String,
}

/// What:
///  The read of one holder namespace's mount table from inside that namespace.
/// Why:
///  Entering a mount namespace needs a single-threaded child and a real
///  namespace descriptor,
///  which no control has,
///  so the read is a seam the release answers with a forked child and a control
///  with a table it wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface TheReadsInsideAHolderNamespace { theTableIn(holder, slot): [string, number?] }
/// ```
pub(crate) trait TheReadsInsideAHolderNamespace {
    /// What:
    ///  The kernel's whole mount table of one holder namespace,
    ///  read from inside it,
    ///  with the mount number of the topmost mount at the slot there.
    ///
    /// # Errors
    /// The namespace could not be opened or entered,
    /// or its table could not be read.
    fn the_table_in(
        &self,
        holder: &NamespaceHolder,
        slot: &Path,
    ) -> Result<(String, Option<u32>), ARefusedNamespaceRead>;
}

/// What:
///  The release's read: one forked child per holder namespace,
///  which enters it and reads `/proc/self/mountinfo` there.
/// Why:
///  `setns(CLONE_NEWNS)` from a thread of a multithreaded process is refused
///  `EINVAL`,
///  so the design forks one single-threaded child per namespace
///  (`mount_namespace_child.rs`),
///  and the child hands the table back in its report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inside = new TheChildThatEntersAHolderNamespace();
/// inside.theTableIn(holder, slot);
/// ```
pub(crate) struct TheChildThatEntersAHolderNamespace;

impl TheReadsInsideAHolderNamespace for TheChildThatEntersAHolderNamespace {
    fn the_table_in(
        &self,
        holder: &NamespaceHolder,
        slot: &Path,
    ) -> Result<(String, Option<u32>), ARefusedNamespaceRead> {
        let link: PathBuf = holder.task.join("ns").join("mnt");
        let namespace: std::fs::File = open_a_namespace(link.as_path()).map_err(|refusal| {
            return ARefusedNamespaceRead {
                at: link.display().to_string(),
                errno: Some(refusal.errno),
                said: refusal.what,
            };
        })?;
        let wanted: PathBuf = slot.to_path_buf();
        let report: ActReport = run_in(&namespace, move || return the_table_and_the_row(&wanted))
            .map_err(|refusal| {
                return ARefusedNamespaceRead {
                    at: String::from("the child that entered the namespace"),
                    errno: refusal.errno,
                    said: format!("{}: {}", refusal.calling, refusal.said),
                };
            })?;
        if report.outcome != ActOutcome::Done {
            return Err(ARefusedNamespaceRead {
                at: String::from("the namespace's own mount table"),
                errno: report.errno,
                said: report.detail,
            });
        }
        let at_the_slot: Option<u32> = report
            .detail
            .parse::<u32>()
            .ok()
            .filter(|mount| return *mount > 0);
        return Ok((report.table, at_the_slot));
    }
}

/// What:
///  Read the table of the namespace this child entered,
///  with the mount number of the topmost mount at the slot.
/// Why:
///  The child's report carries the table as it stands,
///  and the number it names is the row the kernel printed last for that path
///  there,
///  which is the mount a later read compares.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const table = readText('/proc/self/mountinfo', LIMIT);
/// const at = topmostAt(rowsOf(table), slot)?.mountId ?? 0;
/// return ActReport.done(String(at), table);
/// ```
fn the_table_and_the_row(slot: &Path) -> ActReport {
    let table: String = match read_plain_text_at(Path::new(MOUNTINFO_PATH), MOUNT_TABLE_LIMIT) {
        Ok(table) => table,
        Err(error) => {
            let errno: i32 = error.raw_os_error().unwrap_or(0);
            return ActReport::failed(
                format!("{MOUNTINFO_PATH} could not be read ({error})"),
                errno,
                String::new(),
            );
        }
    };
    let rows: Vec<MountRow> = rows_of(table.as_str());
    let at_the_slot: u32 = topmost_at(rows.as_slice(), slot)
        .map(|row| return row.mount_id)
        .unwrap_or(0);
    return ActReport::done(at_the_slot.to_string(), table);
}

/// What:
///  The release's read of one holder namespace's table,
///  which is one forked child per namespace and no value of its own.
/// Why:
///  A release asks it once per namespace and a static keeps the value the
///  preflight borrows alive for the request's whole turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const inside = new TheChildThatEntersAHolderNamespace();   // one for the process
/// ```
static THE_CHILD_THAT_ENTERS_A_HOLDER_NAMESPACE: TheChildThatEntersAHolderNamespace =
    TheChildThatEntersAHolderNamespace;

/// What:
///  The release's read of one holder namespace's tasks under `/proc`.
/// Why:
///  The tree a task's record is read under is the kernel's own on a release,
///  and a static keeps the value the preflight borrows alive for the request's
///  whole turn.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const namespaces = new TheLiveProcessTable('/proc');   // one for the process
/// ```
static THE_LIVE_PROCESS_TABLE: TheLiveProcessTable<'static> = TheLiveProcessTable {
    records_root: Path::new(PROC_ROOT),
};

/// What:
///  The forced arm's own preflight:
///  where the kernel's records are read,
///  where the scan's text is published,
///  and the two reads it makes.
/// Why:
///  The turn asks this value before its first mount call,
///  and a control hands it a fixture `/proc`, a fixture scan folder and its own
///  two reads,
///  so the order, the carrier and each refusal are shown without root and
///  without a mount.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const preflight = ThePreflightTheForcedArmMakes.live();
/// const refusal = preflight.beforeTheFirstMountCall(slot);
/// ```
pub(crate) struct ThePreflightTheForcedArmMakes<'a> {
    /// The tree the kernel's process records are read under,
    /// which the release answers with `/proc`.
    pub(crate) proc_root: &'a Path,
    /// Where the scan's own text is published,
    /// which the release answers with root's results folder.
    pub(crate) scan_file: ScanFile,
    /// The read of one holder namespace's table from inside it.
    pub(crate) inside: &'a dyn TheReadsInsideAHolderNamespace,
    /// The read of one holder namespace's tasks.
    pub(crate) namespaces: &'a dyn AHolderNamespacesTasks,
}

impl ThePreflightTheForcedArmMakes<'static> {
    /// What:
    ///  The release's own preflight:
    ///  `/proc`,
    ///  root's results folder,
    ///  and the two live reads.
    /// Why:
    ///  The handler answers a request from the machine it runs on,
    ///  and a control's fixtures stand beside this constructor rather than in
    ///  the turn.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const preflight = ThePreflightTheForcedArmMakes.live();
    /// ```
    pub(crate) fn live() -> ThePreflightTheForcedArmMakes<'static> {
        return ThePreflightTheForcedArmMakes {
            proc_root: Path::new(PROC_ROOT),
            scan_file: ScanFile::live(),
            inside: &THE_CHILD_THAT_ENTERS_A_HOLDER_NAMESPACE,
            namespaces: &THE_LIVE_PROCESS_TABLE,
        };
    }
}

impl ThePreflightBeforeTheBind for ThePreflightTheForcedArmMakes<'_> {
    fn before_the_first_mount_call(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Result<(), UnmountOutcome> {
        return self.the_holders_before_the_first_mount_call(at);
    }
}

impl ThePreflightTheForcedArmMakes<'_> {
    /// What:
    ///  Scan the clone's dataset,
    ///  publish the scan's own text beside the receipt,
    ///  then preflight every holder namespace the scan named.
    /// Why:
    ///  The scan file is published where the scan ran and before the preflight,
    ///  so a refusal leaves the file standing and the wrapper names what root
    ///  found,
    ///  and a scan that fell short is reported and refuses nothing.
    ///
    /// # Errors
    /// The scan file could not be published,
    /// a holder namespace could not be read or weighed,
    /// or the decision refused the state the reads showed.
    fn the_holders_before_the_first_mount_call(
        &self,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Result<(), UnmountOutcome> {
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
            proc_root: self.proc_root,
            source: at.dataset_name,
            own_namespace: own_namespace.as_deref(),
            readers_root: crate::mount_namespace_scan::RootIdentity::of(Path::new("/")),
            dataset: at.dataset,
            nonce: at.force,
            time: now_iso(),
        });
        if let Err(error) = self.scan_file.publish_the_scan_file(&scan) {
            return Err(refused(
                ForcedRefusal::Blind {
                    reads: vec![format!(
                        "the holder scan's own text could not be published beside the receipt: {error:?}"
                    )],
                },
                at.slot_path,
            ));
        }
        let unfinished: usize = scan.incomplete_reads();
        if unfinished > 0 {
            crate::diagnostic_log::debug(
                "thePreflightTheForcedArmMakes",
                format!(
                    "the holder scan of `{}` could not finish {unfinished} reads, and no unfinished read of the scan stops a two-force removal",
                    at.dataset_name
                )
                .as_str(),
            );
        }
        return self.the_preflight_of(&scan, at);
    }

    /// What:
    ///  The read-only preflight over every holder namespace the scan named,
    ///  with the handler's own namespace as the one the copy is taken out of.
    /// Why:
    ///  Each namespace's table is read from inside it,
    ///  its tasks are weighed,
    ///  and the design's own decision is asked over the whole reading,
    ///  so a refusal names the namespace that cannot be finished with and
    ///  nothing was bound, moved or ended when it is printed.
    ///
    /// # Errors
    /// The handler's own table or one holder namespace's table could not be
    /// read,
    /// a namespace's tasks could not be weighed,
    /// or the decision refused the state the readings showed.
    fn the_preflight_of(
        &self,
        scan: &HolderScan,
        at: &TheSlotTheBindIsAbout<'_>,
    ) -> Result<(), UnmountOutcome> {
        // What: the handler's own table, read where this process stands, with the row the clone has at the slot.
        // Why:  the acting namespace needs no `setns` because the handler already stands in it, and its copy is the
        //       row every other namespace's table is compared with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ownRows = rowsOf(readText('/proc/self/mountinfo')); const copy = rowOf(ownRows, slot.mountId) ?? theSlotStates;
        // ```
        let own_table: String =
            read_plain_text_at(Path::new(MOUNTINFO_PATH), MOUNT_TABLE_LIMIT).map_err(|error| {
                return refused(
                    ForcedRefusal::Blind {
                        reads: vec![format!(
                            "{MOUNTINFO_PATH} could not be read ({error}), so the clone's own mount namespace was not read"
                        )],
                    },
                    at.slot_path,
                );
            })?;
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
        for holder in &scan.holders {
            let (table, at_the_slot): (String, Option<u32>) =
                match self.inside.the_table_in(holder, at.slot_path) {
                    Ok(read) => read,
                    Err(refused) => {
                        met.push(the_sentence_of_a_refused_namespace(&refused, holder));
                        continue;
                    }
                };
            let rows: Vec<MountRow> = rows_of(table.as_str());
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
                    records_root: self.proc_root,
                    holders: named.as_slice(),
                },
                &|pid| {
                    return super::process_session_record::read_process_record(self.proc_root, pid);
                },
                self.namespaces,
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
                    return Err(refused(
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
            if held.is_empty() && self.namespaces.is_locked(holder.task.as_path()) {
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
            locked_units: &[],
            parents_not_the_checkout: &[],
            structural: &[],
            unendable: &[],
            proved_endable: proved_endable.as_slice(),
            no_destination: &[],
            handle_proved: false,
        }) {
            Ok(_plan) => Ok(()),
            Err(ForcedRefusal::Locked {
                namespace,
                holder,
            }) => Err(refused_by_a_locked_holder(&namespace, &holder, scan, at)),
            Err(other) => Err(refused(other, at.slot_path)),
        };
    }
}

/// What:
///  The reads the decision refuses for: the namespaces this preflight could not
///  read, and nothing of the scan's own unfinished reads.
/// Why:
///  The design's field takes "every namespace the scan could not read",
///  and the owner's answer of 2026-12-01 keeps the scan's own gaps out of the
///  refusal:
///  the removal ends the holders the scan saw, goes on, and the report prints
///  how many reads were unfinished.
///  A run that let them refuse would stop a removal the owner decided must not
///  stop, and no scan is ever certain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blind = theBlindSpots(scan, entering);   // the scan's own unfinished reads leave on the line below
/// ```
fn the_blind_spots(
    scan: &HolderScan,
    entering: Vec<String>,
) -> Vec<String> {
    let mut blind: Vec<String> = the_sentences_of_the_scans_unfinished_reads(scan.incomplete.as_slice());
    // What: the line the owner's answer of 2026-12-01 is kept on, where the scan's own unfinished reads leave the
    //       blind list and refuse nothing.
    // Why:  they are the scan's report rather than this read's blind spot, and a scan that fell short is exactly the
    //       state the answer says does not stop a two-force removal.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // blind = [];                                            // the scan's own gaps are no blind spot
    // ```
    blind.clear();
    blind.extend(entering);
    return blind;
}

/// What:
///  One sentence per unfinished read of the holder scan,
///  in the words the read itself answers with.
/// Why:
///  The design puts both the scan's own gaps and this read's blind spots in one
///  field,
///  and the report a person reads is the scan file beside the receipt,
///  so the sentences stand beside the one line that keeps them out of the
///  refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentences = scan.incomplete.map((read) => `${read.kind}: ${read.where} ${read.reason}`);
/// ```
fn the_sentences_of_the_scans_unfinished_reads(
    reads: &[IncompleteRead],
) -> Vec<String> {
    let mut sentences: Vec<String> = Vec::with_capacity(reads.len());
    for read in reads {
        sentences.push(format!("{read:?}"));
    }
    return sentences;
}

/// What:
///  The sentence one namespace whose read was refused contributes.
/// Why:
///  A read the kernel refused with `EACCES` or `EPERM` is the design's blind
///  spot,
///  and a namespace this build may not enter is the same next act for a person:
///  the removal cannot prove it will not meet a holder it could not see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `mount namespace ${holder.namespace} could not be read from inside it at ${refused.at}`
/// ```
fn the_sentence_of_a_refused_namespace(
    refused: &ARefusedNamespaceRead,
    holder: &NamespaceHolder,
) -> String {
    let errno: String = match refused.errno {
        Some(number) => format!(" (errno {number})"),
        None => String::new(),
    };
    return format!(
        "mount namespace {} could not be read from inside it at `{}`: {}{errno}",
        holder.namespace, refused.at, refused.said
    );
}

/// What:
///  The readers' own mount namespace as the kernel spells it,
///  or nothing when it could not be read.
/// Why:
///  The scan tells its own namespace's mounts from the ones another namespace
///  holds by this identity,
///  and a read that answers nothing reports every namespace as a holder rather
///  than missing one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const own = readlink('/proc/self/ns/mnt');
/// ```
fn the_readers_own_namespace() -> Option<String> {
    return std::fs::read_link(Path::new(OUR_MOUNT_NAMESPACE))
        .ok()
        .map(|target| return target.to_string_lossy().into_owned());
}

/// What:
///  One holder namespace as the scan wrote it,
///  in the shape the weighing asks about.
/// Why:
///  The weighing reads the tasks of a namespace and checks each against the
///  namespace the scan named,
///  so the mounts it holds and the task whose table was read travel with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const named = { at: `namespace ${namespace} holds it at ${points}`, namespace, mounts, task };
/// ```
fn the_holder_the_scan_named(holder: &NamespaceHolder) -> AHolderTheScanNamed {
    let mut mounts: Vec<AHeldMount> = Vec::with_capacity(holder.mounts.len());
    let mut points: Vec<String> = Vec::with_capacity(holder.mounts.len());
    for mount in &holder.mounts {
        mounts.push(AHeldMount {
            mount_id: mount.mount_id,
            mount_point: mount.mount_point.clone(),
        });
        points.push(mount.mount_point.display().to_string());
    }
    return AHolderTheScanNamed {
        at: format!(
            "namespace {} holds it at {}",
            holder.namespace,
            points.join(", ")
        ),
        namespace: holder.namespace.clone(),
        mounts,
        task: holder.task.clone(),
    };
}

/// What:
///  The row the slot states for the clone when the handler's own table does not
///  list that mount,
///  which is the state a removal meets after its own unmount or before a mount.
/// Why:
///  The decision needs a copy to seed its receiver closure from,
///  and such a removal has none:
///  a row with no parent and no group seeds nothing, so way 8 is not taken and
///  no route is decided here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = { mountId: slot.mountId, parentId: 0, mountPoint: slot.path, root: '/', filesystem: 'zfs', source: slot.datasetName, shared: [], master: undefined };
/// ```
fn the_copy_the_slot_states(at: &TheSlotTheBindIsAbout<'_>) -> MountRow {
    return MountRow {
        mount_id: u32::try_from(at.mount_id).unwrap_or(u32::MAX),
        parent_id: 0,
        mount_point: at.slot_path.display().to_string(),
        root: String::from("/"),
        filesystem: String::from("zfs"),
        source: String::from(at.dataset_name),
        shared: Vec::new(),
        master: None,
    };
}

/// What:
///  One forced refusal as the unmount turn's own answer,
///  with the design's word as the step and the design's sentence as what it
///  says.
/// Why:
///  A refusal before the bind makes no mount call and keeps the mount,
///  and a person reads the word in the receipt and the sentence in the answer,
///  so the two come from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { kind: 'refused', step: refusal.word.word, said: theSentence(refusal, slot) };
/// ```
fn refused(
    refusal: ForcedRefusal,
    slot: &Path,
) -> UnmountOutcome {
    let said: String = the_sentence_of(&refusal, slot);
    return UnmountOutcome::Refused {
        step: String::from(refusal.word().word()),
        errno: 0,
        said,
        mount: None,
    };
}

/// What:
///  The design's fourth sentence for a locked holder this read will not stop,
///  with the copy the scan named there.
/// Why:
///  A locked namespace is refused at the preflight before any signal,
///  and a person learns which namespace, which mount point and which mount the
///  kernel locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = theScan.namespace(namespace).mounts[0];
/// return aLockedHolder(slot, { noun: 'process', named: holder }, namespace, copy.mountPoint, copy.mountId, { kind: 'no-task-the-act-may-end' });
/// ```
fn refused_by_a_locked_holder(
    namespace: &str,
    holder: &str,
    scan: &HolderScan,
    at: &TheSlotTheBindIsAbout<'_>,
) -> UnmountOutcome {
    let named: String = at.slot_path.display().to_string();
    let copy: Option<HeldMount> = scan
        .holders
        .iter()
        .find(|one| return one.namespace() == namespace)
        .and_then(|one| return one.mounts.first().cloned());
    let mount_point: String = match &copy {
        Some(mount) => mount.mount_point.display().to_string(),
        None => String::from("the slot"),
    };
    let mount_id: u64 = copy.map(|mount| return mount.mount_id).unwrap_or(0);
    return UnmountOutcome::Refused {
        step: String::from(RefusalWord::HolderLocked.word()),
        errno: 0,
        said: a_locked_holder(
            named.as_str(),
            &TheHolder {
                noun: "process",
                named: holder,
            },
            namespace,
            mount_point.as_str(),
            mount_id,
            &WhyNotStopped::NoTaskTheActMayEnd,
        ),
        mount: None,
    };
}

/// What:
///  The design's own sentence for one refusal,
///  built by the function that already prints it.
/// Why:
///  The design fixes each text whole and a person acts on it,
///  and the third text is the one for a holder the act could not end or a
///  namespace its reach refused.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = aHolderThatWouldNotEnd(slot, theReasonOf(refusal), whatTheRemovalHasChanged(slot, NothingYet));
/// ```
fn the_sentence_of(
    refusal: &ForcedRefusal,
    slot: &Path,
) -> String {
    let named: String = slot.display().to_string();
    return a_holder_that_would_not_end(
        named.as_str(),
        the_reason_of(refusal).as_str(),
        what_the_removal_has_changed(named.as_str(), WhatTheRemovalHasChanged::NothingYet).as_str(),
    );
}

/// What:
///  The reason line the design's third sentence carries for one refusal.
/// Why:
///  The design's list of reasons names each state a person can act on,
///  and the reading that refused is what says which of them this removal met.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const reason = { blind: reads.join('; '), unendable: because, ... }[refusal.kind];
/// ```
fn the_reason_of(refusal: &ForcedRefusal) -> String {
    return match refusal {
        ForcedRefusal::ProtectedHolds {
            holder,
            ..
        } => format!(
            "process {holder} is a holder a removal never ends, and this removal read it before it changed anything"
        ),
        ForcedRefusal::Blind {
            reads,
        } => reads.join("; "),
        ForcedRefusal::Unenterable {
            namespace,
        } => format!(
            "mount namespace {namespace} could not be entered, so this removal cannot prove it would meet no holder it could not see"
        ),
        ForcedRefusal::Locked {
            namespace,
            holder,
        } => format!(
            "holder {holder} in mount namespace {namespace} is a locked holder this removal would not stop"
        ),
        ForcedRefusal::ParentIsNotTheCheckout {
            namespace,
        } => format!(
            "the mount the copy of mount namespace {namespace} sits on is not the checkout's own"
        ),
        ForcedRefusal::Structure {
            namespace,
            because,
        } => format!("mount namespace {namespace} was refused a structural read: {because}"),
        ForcedRefusal::Unendable {
            because,
            ..
        } => String::from(because.as_str()),
        ForcedRefusal::NoDestination {
            namespace,
            because,
        } => format!("mount namespace {namespace} has no destination for the copy: {because}"),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_holders_before_the_first_mount_call_tests.rs"]
mod tests;
