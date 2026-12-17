//! What:
//!  The namespaces that hold one clone,
//!  as one clone's fact set carries them:
//!  every namespace other than the reader's own that holds it,
//!  the mounts of the reader's own namespace,
//!  and every read the scan could not complete.
//! Why:
//!  A removal is blocked by every namespace that holds the clone and by the caller's own mount,
//!  and the caller's own is the one a reader must see,
//!  so the scan's two halves travel into one fact
//!  (`doc/decision/cli-git-zfs-holder-scan-names-every-holder-it-can-read.md`;
//!  plan step 18,
//!  "the holders of a clone by namespace ID and representative PID").
//!  A task number nobody can read still names the namespace that holds the clone,
//!  because a holder whose task is unreadable still stops a removal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const holders = holdersOf(reads, clone, cloneGuid, callerTask); // HolderFacts
//! ```

/// Every read one clone's facts come from.
use super::clone_facts_reads::CloneFactsReads;
/// The namespaces that hold a clone.
use super::holder_checks::{
    HolderFacts,
    NamespaceHold,
};
/// The pool's own GUID for one dataset.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
/// The holders one all-namespace scan found,
/// as the removal folder reports them.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::holder_report::{
    TheHoldersOfOneClone,
    the_holders_the_root_scan_filed,
};
/// How root's scan reaches the account's wrapper through its file beside the receipt.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::holder_scan_file::ScanFile;
/// The words a scan file that did not answer is said in.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_words_of_a_scan_file_refusal::the_words_of_a_scan_file_refusal;
/// The program,
/// process number and start time words for a holder's process.
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::removing_a_clone_the_kernel_will_not_release::the_holder_words_a_report_prints::{
    PROC_ROOT,
    the_process_words_for_a_process_number,
};
/// The request nonce a standing removal carries,
/// when one stands.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use std::path::Path;

/// The words a namespace is named by when the reader's own could not be read.
pub(crate) const THE_READERS_OWN_NAMESPACE: &str =
    "the reader's own namespace, which could not be read";

/// What:
///  The namespaces that hold one clone,
///  from one all-namespace scan,
///  the reader's own namespace's mounts among them.
/// Why:
///  A removal is blocked by every namespace that holds the clone and by the caller's own mount,
///  and the caller's own is the one a reader must see,
///  so the scan's two halves travel into one fact.
pub(crate) fn holders_of(
    reads: &dyn CloneFactsReads,
    clone: &str,
    clone_guid: Option<DatasetGuid>,
    caller_task: u32,
    last_request: Option<&RequestNonce>,
) -> HolderFacts {
    let Some(guid) = clone_guid else {
        return HolderFacts {
            clone: String::from(clone),
            holders: Vec::new(),
            incomplete: Vec::from([format!(
                "the record filed under this slot names no clone GUID, so no all-namespace scan could be made for `{clone}`"
            )]),
        };
    };
    let scan: TheHoldersOfOneClone = match reads.holder_scan(clone, guid, last_request) {
        Ok(found) => found,
        Err(reason) => {
            return HolderFacts {
                clone: String::from(clone),
                holders: Vec::new(),
                incomplete: Vec::from([reason]),
            };
        }
    };
    let mut holders: Vec<NamespaceHold> = Vec::new();
    for held in scan.holders {
        // What: the words naming the process behind this holder's task.
        // Why:  the holder line names the program, process number and start time a person acts on.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const processWords = theProcessWordsForAProcessNumber(held.task, '/proc');
        // ```
        let process_words: String =
            the_process_words_for_a_process_number(held.task, Path::new(PROC_ROOT));
        holders.push(NamespaceHold {
            namespace: held.namespace,
            representative_pid: held.task,
            source: String::from(clone),
            mount_point: held.mount_point,
            process_words,
        });
    }
    if !scan.own_mounts.is_empty() {
        let own: &str = scan
            .own_namespace
            .as_deref()
            .unwrap_or(THE_READERS_OWN_NAMESPACE);
        let own_process: String =
            the_process_words_for_a_process_number(caller_task, Path::new(PROC_ROOT));
        for mount_point in scan.own_mounts {
            holders.push(NamespaceHold {
                namespace: String::from(own),
                representative_pid: caller_task,
                source: String::from(clone),
                mount_point,
                process_words: own_process.clone(),
            });
        }
    }
    return HolderFacts {
        clone: String::from(clone),
        holders,
        incomplete: scan.incomplete,
    };
}

/// What:
///  The holders `doctor` names from root's scan file for one clone.
/// Why:
///  Root's scan runs at every removal and files what it found beside the receipt,
///  so the report reads that file rather than a scan this account cannot make across every namespace.
///  A file that is absent,
///  unreadable or older answers with those words and never with an empty holder list.
///
/// # Errors
/// The file is absent,
/// unreadable,
/// older than the clone's standing request,
/// or not a holder scan result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = theHoldersTheRootScanFileAnswers(ScanFile.live(), clone, guid, lastRequest);
/// ```
pub(crate) fn the_holders_the_root_scan_file_answers(
    scan_file: &ScanFile,
    clone: &str,
    clone_guid: DatasetGuid,
    last_request: Option<&RequestNonce>,
) -> Result<TheHoldersOfOneClone, String> {
    let scan = scan_file
        .read_the_scan_file_for_last_request(clone_guid, last_request)
        .map_err(|refusal| {
            return format!(
                "the holders of `{clone}` are unknown because {}",
                the_words_of_a_scan_file_refusal(&refusal)
            );
        })?;
    return Ok(the_holders_the_root_scan_filed(&scan));
}

/// What:
///  The holders one scan names,
///  in words a person can act on.
/// Why:
///  An owed destruction's line names each holder's namespace,
///  mount and process,
///  and an incomplete read says the list may be short.
pub(crate) fn holder_scan_words(
    scan: &TheHoldersOfOneClone,
) -> String {
    if scan.holders.is_empty() {
        if scan.incomplete.is_empty() {
            return String::from("no namespace the scan read holds it now");
        }
        return format!(
            "no namespace the scan read holds it now ({} read(s) could not be completed: {})",
            scan.incomplete.len(),
            scan.incomplete.join("; ")
        );
    }
    let named: String = scan
        .holders
        .iter()
        .map(|holder| {
            let words = the_process_words_for_a_process_number(
                holder.task,
                Path::new(PROC_ROOT),
            );
            return format!(
                "{} at {} ({words})",
                holder.namespace,
                holder.mount_point.display()
            );
        })
        .collect::<Vec<String>>()
        .join("; ");
    if scan.incomplete.is_empty() {
        return named;
    }
    return format!(
        "{named}; {} namespace read(s) were incomplete",
        scan.incomplete.len()
    );
}
