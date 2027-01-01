//! What:
//!  The processes that keep an add's copy,
//!  each in the words every report names a process with.
//! Why:
//!  The line that says the copy stays names who holds it.
//!  A process that uses the copy is found by the search a refused destroy of a removal makes.
//!  Where that search finds none,
//!  a mount namespace that keeps a mount of its own is named as a removal names it,
//!  which leaves out the namespaces whose copy goes with the host's unmount:
//!  those hold nothing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const holders = theHoldersOfTheCopy(slot, clone, guid); // ['process 41 (sleep), …']
//! ```

/// What:
///  Bring in the number a dataset is known by in the pool.
/// Why:
///  The scan of the namespaces asks for it beside the name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { DatasetGuid } from './datasetGuid';
/// ```
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// What:
///  Bring in what one search for who keeps a dataset busy found.
/// Why:
///  Its processes that use the copy are named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AWayOfKeeping, Found } from './whoKeepsARefusedDestroyBusy';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::finding_who_keeps_a_refused_destroy_busy::who_keeps_a_refused_destroy_busy::{
    AWayOfKeeping,
    WhoKeepsItBusy,
};
/// What:
///  Bring in the two questions a removal asks about holders,
///  and the value that answers them from this machine.
///  A `trait` is a TypeScript interface,
///  and naming it makes its methods callable.
/// Why:
///  The add asks the same questions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FreshHolderScan, theLiveHolderScan } from './freshHolderScan';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::{
    FreshHolderScan,
    TheLiveHolderScan,
};
/// What:
///  Bring in the number of the process a scan read a mount table through,
///  and the words a report names a process number with.
/// Why:
///  Every report of a holder names a process alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theProcessNumberOfAScanTask, theProcessWords } from './holderWords';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holder_words_a_report_prints::{
    the_process_number_of_a_scan_task,
    the_process_words_for_a_process_number,
};
/// What:
///  Bring in the rule for which namespaces of a scan a refusal names.
/// Why:
///  A namespace whose copy follows the host and uses nothing holds nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theHoldersARefusalNames } from './theHoldersARefusalNames';
/// ```
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holders_a_refusal_names::the_holders_a_refusal_names;
/// What:
///  Bring in the answer of one scan of every mount namespace.
/// Why:
///  The namespaces to name are taken from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HolderScan } from './holderScan';
/// ```
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
/// What:
///  A borrowed path.
/// Why:
///  The slot and the folder of the processes are paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;

/// The folder that lists this machine's processes.
const THE_PROCESSES: &str = "/proc";

/// What:
///  The processes that use the copy:
///  a working folder,
///  a root,
///  a program,
///  an open file,
///  a mapping or a socket in it,
///  or an overlay with a layer in it.
///  A mount alone is not a use,
///  and this command itself is left out.
///  `Vec<String>` is `string[]`.
/// Why:
///  These are the holders a person can act on by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return whoKeepsItBusy(clone, slot).keepers.filter(usesIt).map((keeper) => keeper.words);
/// ```
fn the_processes_that_use_the_copy(
    slot_path: &Path,
    clone_dataset: &str,
) -> Vec<String> {
    let found: WhoKeepsItBusy = TheLiveHolderScan.who_keeps_it_busy(clone_dataset, slot_path);
    let mut holders: Vec<String> = Vec::new();
    for keeper in &found.keepers {
        if keeper.pid == std::process::id() {
            continue;
        }
        // What: a `for` loop that stops at the first way that is no mount; `matches!` tests the variant.
        // Why:  a process that only has the mount in its namespace uses nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (keeper.ways.some((way) => way.kind !== 'mount')) holders.push(keeper.words);
        // ```
        for way in &keeper.ways {
            if !matches!(way, AWayOfKeeping::AMount { .. }) {
                holders.push(keeper.words.clone());
                break;
            }
        }
    }
    return holders;
}

/// What:
///  The processes through which a namespace with a mount of its own was read.
///  `Ok(scan)` is the scan's success,
///  and a scan that could not be made names nobody.
/// Why:
///  Such a namespace keeps the copy although none of its processes uses it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return theHoldersARefusalNames(holdersOf(clone, guid), '/proc').map(words);
/// ```
fn the_namespaces_that_keep_a_mount(
    clone_dataset: &str,
    clone_guid: DatasetGuid,
) -> Vec<String> {
    let Ok(every): Result<HolderScan, _> = TheLiveHolderScan.holders_of(clone_dataset, clone_guid)
    else {
        return Vec::new();
    };
    let scan: HolderScan = the_holders_a_refusal_names(&every, Path::new(THE_PROCESSES)).named;
    let mut holders: Vec<String> = Vec::new();
    for holder in &scan.holders {
        if scan.own_namespace.as_deref() == Some(holder.namespace()) {
            continue;
        }
        let Some(pid): Option<u32> = the_process_number_of_a_scan_task(holder.task.as_path())
        else {
            continue;
        };
        holders.push(the_process_words_for_a_process_number(
            pid,
            Path::new(THE_PROCESSES),
        ));
    }
    return holders;
}

/// What:
///  Who keeps the copy:
///  the processes that use it,
///  and where none does,
///  those of the namespaces that keep a mount of their own.
/// Why:
///  The line that says the copy stays names them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const users = theProcessesThatUseTheCopy(slot, clone);
/// return users.length > 0 ? users : theNamespacesThatKeepAMount(clone, guid);
/// ```
pub(super) fn the_holders_of_the_copy(
    slot_path: &Path,
    clone_dataset: &str,
    clone_guid: Option<DatasetGuid>,
) -> Vec<String> {
    let users: Vec<String> = the_processes_that_use_the_copy(slot_path, clone_dataset);
    if !users.is_empty() {
        return users;
    }
    let Some(guid) = clone_guid else {
        return users;
    };
    return the_namespaces_that_keep_a_mount(clone_dataset, guid);
}
