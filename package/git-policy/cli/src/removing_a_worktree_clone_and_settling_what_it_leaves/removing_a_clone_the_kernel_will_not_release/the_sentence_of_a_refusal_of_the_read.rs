//! What:
//!  The sentence each refusal of a removal's read-only preflight prints,
//!  and the word it carries:
//!  the design's own texts,
//!  built by the functions that already print them,
//!  and the one an ordinary removal prints,
//!  which names every holder the scan saw.
//! Why:
//!  A person reads the sentence rather than a word,
//!  so the design fixes each text whole and this file adds no wording of its own:
//!  the third text is for a holder the act could not end or a namespace its reach refused,
//!  and the fourth is for a locked holder the removal would not stop.
//!  The scan's own unfinished reads are the one list the design puts in the
//!  same field and this read refuses nothing for,
//!  and the line that keeps them out of the refusal stands here beside the sentences,
//!  because the same question decides both.
//!  The fifth is the ordinary removal's own,
//!  because no design text covers it:
//!  the owner answered on 2026-12-07 that root scans at every removal
//!  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`,
//!  "The owner's answer of 2026-12-07:
//!  root scans at every removal"),
//!  so a holder the scan names stops a removal that ends no holder,
//!  and the sentence names each holder and the two ways forward.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const refused = refusedByTheRemoval({ kind: 'blind', reads }, slot.path);
//! refused.step; refused.said;
//! ```

use super::forced_removal_words::RefusalWord;
use super::holder_preflight::ForcedRefusal;
use super::receiver_closure::MountRow;
use super::the_acts_journal_lines::quoted;
use super::the_reads_inside_a_holder_namespace::ARefusedNamespaceRead;
use super::the_podman_idle_pause::{
    the_only_podman_idle_pause,
    the_podman_pause_refusal_words,
};
use super::the_refusal_sentences::{
    TheHolder,
    WhatTheRemovalHasChanged,
    WhyNotStopped,
    a_holder_that_would_not_end,
    a_locked_holder,
    the_line_to_run_again,
    what_the_removal_has_changed,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holder_words_a_report_prints::{
    PROC_ROOT,
    the_process_words_for_a_scan_task,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::incomplete_reads::IncompleteRead;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_answers::UnmountOutcome;
use crate::making_and_mounting_a_worktree_clone::unmounting_a_zfs_clone_folder::unmount_turn_preflight::TheSlotTheBindIsAbout;
use std::path::Path;

/// What:
///  The reads the decision refuses for:
///  the namespaces this preflight could not read,
///  and nothing of the scan's own unfinished reads.
/// Why:
///  The design's field takes "every namespace the scan could not read",
///  and the owner's answer of 2026-12-01 keeps the scan's own gaps out of the refusal:
///  the removal ends the holders the scan saw,
///  goes on,
///  and the report prints how many reads were unfinished.
///  A run that let them refuse would stop a removal the owner decided must not stop,
///  and no scan is ever certain.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blind = theBlindSpots(scan, entering);   // the scan's own unfinished reads leave on the line below
/// ```
pub(super) fn the_blind_spots(
    scan: &HolderScan,
    entering: Vec<String>,
) -> Vec<String> {
    let mut blind: Vec<String> =
        the_sentences_of_the_scans_unfinished_reads(scan.incomplete.as_slice());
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
///  The design puts both the scan's own gaps and this read's blind spots in one field,
///  and the report a person reads is the scan file beside the receipt,
///  so the sentences stand beside the one line that keeps them out of the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentences = scan.incomplete.map((read) => `${read.kind}: ${read.where} ${read.reason}`);
/// ```
fn the_sentences_of_the_scans_unfinished_reads(reads: &[IncompleteRead]) -> Vec<String> {
    let mut sentences: Vec<String> = Vec::with_capacity(reads.len());
    for read in reads {
        sentences.push(format!("{read:?}"));
    }
    return sentences;
}

/// What:
///  The sentence one namespace whose read was refused contributes.
/// Why:
///  A read the kernel refused with `EACCES` or `EPERM` is the design's blind spot,
///  and a namespace this build may not enter is the same next act for a person:
///  the removal cannot prove it will not meet a holder it could not see.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `mount namespace ${holder.namespace} could not be read from inside it at ${refused.at}`
/// ```
pub(super) fn the_sentence_of_a_refused_namespace(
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
///  The row the slot states for the clone when the handler's own table does not list that mount,
///  which is the state a removal meets after its own unmount or before a mount.
/// Why:
///  The decision needs a copy to seed its receiver closure from,
///  and such a removal has none:
///  a row with no parent and no group seeds nothing,
///  so way 8 is not taken and no route is decided here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = { mountId: slot.mountId, parentId: 0, mountPoint: slot.path, root: '/', filesystem: 'zfs', source: slot.datasetName, shared: [], master: undefined };
/// ```
pub(super) fn the_copy_the_slot_states(at: &TheSlotTheBindIsAbout<'_>) -> MountRow {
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
///  with the design's word as the step and the design's sentence as what it says.
/// Why:
///  A refusal before the bind makes no mount call and keeps the mount,
///  and a person reads the word in the receipt and the sentence in the answer,
///  so the two come from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return { kind: 'refused', step: refusal.word.word, said: theSentence(refusal, slot) };
/// ```
pub(crate) fn refused(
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
///  and a person learns which namespace,
///  which mount point and which mount the kernel locked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const copy = theScan.namespace(namespace).mounts[0];
/// return aLockedHolder(slot, { noun: 'process', named: holder }, namespace, copy.mountPoint, copy.mountId, { kind: 'no-task-the-act-may-end' });
/// ```
pub(super) fn refused_by_a_locked_holder(
    namespace: &str,
    holder: &str,
    scan: &HolderScan,
    at: &TheSlotTheBindIsAbout<'_>,
) -> UnmountOutcome {
    let named: String = at.slot_path.display().to_string();
    let mut found_holder = None;
    for one in scan.holders.iter() {
        if one.namespace() == namespace {
            found_holder = Some(one);
            break;
        }
    }
    let copy: Option<HeldMount> = match found_holder {
        Some(one) => match one.mounts.first() {
            Some(mount) => Some(mount.clone()),
            None => None,
        },
        None => None,
    };
    let mount_point: String = match &copy {
        Some(mount) => mount.mount_point.display().to_string(),
        None => String::from("the slot"),
    };
    let mount_id: u64 = match copy {
        Some(mount) => mount.mount_id,
        None => 0,
    };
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
///  Refuse the mounts that remain at the root handler's unmount turn.
/// Why:
///  Reading and weighing a private copy does not release it.
///  The other account may not be able to see the namespace when it checks again before a delete.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = theMountsThePreflightStillSees(scan, slot);
/// ```
pub(super) fn the_mounts_the_preflight_still_sees(
    scan: &HolderScan,
    at: &TheSlotTheBindIsAbout<'_>,
    records_root: &Path,
) -> Option<UnmountOutcome> {
    if scan.holders.is_empty() {
        return None;
    }
    let named: String = at.slot_path.display().to_string();
    return Some(UnmountOutcome::Refused {
        step: String::from(RefusalWord::HolderHeld.word()),
        errno: 0,
        said: describe_remaining_mounts(named.as_str(), scan, at.forced, records_root),
        mount: None,
    });
}

/// What:
///  Name each mount that kept the clone in use and how to release it.
/// Why:
///  A caller that already asked for two forces needs to hear what is still mounted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const message = describeRemainingMounts({ slot, scan, forced });
/// ```
fn describe_remaining_mounts(
    slot: &str,
    scan: &HolderScan,
    forced: bool,
    records_root: &Path,
) -> String {
    // What: one holder namespace whose only process is Podman's idle pause process, which this removal never signals.
    // Why:  the kernel locked that process's copy, so no unmount from outside frees it, and the person types the one
    //  command that replaces Podman's pause process; a scan with another holder or a second process keeps the words
    //  every holder had before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!forced && scan.holders.length === 1) {
    //   const pid = theOnlyPodmanIdlePause(holder.task, holder.namespace, recordsRoot);
    //   if (pid !== undefined) return podmanRefusal(slot, holder, pid);
    // }
    // ```
    if !forced
        && let [holder] = scan.holders.as_slice()
        && let Some(pid) = the_only_podman_idle_pause(
            holder.task.as_path(),
            holder.namespace.as_str(),
            records_root,
        )
    {
        let mut mounts: Vec<(u64, String)> = Vec::with_capacity(holder.mounts.len());
        for mount in &holder.mounts {
            mounts.push((mount.mount_id, mount.mount_point.display().to_string()));
        }
        return format!(
            "the removal of {} stopped before it changed anything: {}\n{}\n",
            quoted(slot),
            the_podman_pause_refusal_words(holder.namespace.as_str(), mounts.as_slice(), pid),
            what_the_removal_has_changed(slot, WhatTheRemovalHasChanged::NothingYet)
        );
    }
    let mut held: String = String::new();
    for holder in &scan.holders {
        for mount in &holder.mounts {
            // What: the program, process number and start time of the task the scan read this namespace through.
            // Why:  a namespace and a task path alone leave a person without the program to close or wait for,
            //  and the process's start time tells a reused number apart.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const processWords = theProcessWordsForAScanTask(holder.task, '/proc');
            // ```
            let process_words: String =
                the_process_words_for_a_scan_task(holder.task.as_path(), Path::new(PROC_ROOT));
            held.push_str(
                format!(
                    "mount namespace {namespace} keeps a copy at `{point}` (mount {mount_id}), and the task `{task}` is the live task the scan read it through: {process_words}.\n",
                    namespace = holder.namespace,
                    point = mount.mount_point.display(),
                    mount_id = mount.mount_id,
                    task = holder.task.display(),
                )
                .as_str(),
            );
        }
    }
    // What: how many reads the scan could not finish, which refuses nothing and is the scan's own report.
    // Why:  a person reads the scan file beside the receipt for the details, and a sentence that hid the count would say
    //       the scan proved a whole set it did not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unfinished = scan.incompleteReads() > 0 ? ` ${scan.incompleteReads()} read(s) of the scan could not be completed, and the scan's own file beside the receipt names them.\n` : '';
    // ```
    let unfinished: usize = scan.incomplete_reads();
    let incomplete: String = if unfinished == 0 {
        String::new()
    } else {
        format!(
            " {unfinished} read(s) of the scan could not be completed, and the scan's own file beside the receipt names them.\n"
        )
    };
    if forced {
        return format!(
            "A private copy of {} is still mounted after the checks for two forces. The handler stopped before changing a mount.\n\
             {held}{incomplete}\
             Check which job keeps the mount, let it finish or stop it after saving its work, then retry the removal.\n",
            quoted(slot),
        );
    }
    return format!(
        "the removal of {} stopped before it changed anything: a mount namespace keeps a copy of the clone, and this removal ends no holder, because fewer than two forces were given.\n\
         {held}{incomplete}\
         {changed}\n\
         Ways forward: end the process or unit named above, or leave it, and run the removal again; or run `{}` so a forced removal ends the holders a fresh all-namespace scan names in another mount namespace, apart from the processes no force count ends: this removal's own command, this account's user manager and the control groups above the command's own unit, and the machine's first process.\n",
        quoted(slot),
        the_line_to_run_again(slot),
        changed = what_the_removal_has_changed(slot, WhatTheRemovalHasChanged::NothingYet)
    );
}

/// What:
///  The design's own sentence for one refusal,
///  built by the function that already prints it.
/// Why:
///  The design fixes each text whole and a person acts on it,
///  and the third text is the one for a holder the act could not end or a namespace its reach refused.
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
