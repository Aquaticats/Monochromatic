//! What:
//!  The controls of the fresh scan's own lines and of its answer as a seam.
//! Why:
//!  A refusal and a report print the same holders,
//!  so one function spells them for both,
//!  and the scan's own namespace is reported apart from the other namespaces' holders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theHolderLines(scan)).toHaveLength(2);
//! ```

use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::incomplete_reads::IncompleteRead;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::namespace_holder::NamespaceHolder;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::fresh_holder_scan::the_holder_lines;
use std::path::PathBuf;

/// One scan with one mount in the reader's own namespace and one holder elsewhere.
fn a_scan() -> HolderScan {
    return HolderScan {
        dataset: DatasetGuid::parse("7828944690444299989").expect("a GUID"),
        source: String::from("tank/wt/fix-flaky-test"),
        nonce: RequestNonce::parse("00112233445566778899aabbccddeeff").expect("a nonce"),
        own_namespace: Some(String::from("mnt:[4026532000]")),
        namespaces_scanned: 3,
        own_mounts: vec![HeldMount {
            mount_id: 40,
            root: PathBuf::from("/"),
            mount_point: PathBuf::from("/home/user/Mono/.claude/worktrees/fix-flaky-test"),
        }],
        holders: vec![NamespaceHolder {
            namespace: String::from("mnt:[4026532001]"),
            task: PathBuf::from("/proc/1234"),
            mounts: vec![HeldMount {
                mount_id: 41,
                root: PathBuf::from("/"),
                mount_point: PathBuf::from("/srv/holder"),
            }],
        }],
        incomplete: vec![IncompleteRead::NamespaceLinkUnreadable {
            thread: PathBuf::from("/proc/999/task/999"),
            reason: String::from("permission denied"),
        }],
        time: String::from("2026-11-25T09:12:44-05:00"),
    };
}

#[test]
fn the_scan_names_its_own_mount_and_every_holders_mount() {
    let lines: Vec<String> = the_holder_lines(&a_scan());
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("this process's own namespace"));
    assert!(lines[1].contains("namespace mnt:[4026532001]"));
    assert!(lines[1].contains("/srv/holder"));
    let scan = a_scan();
    let holder = &scan.holders[0];
    assert!(lines[1].contains(holder.task.to_string_lossy().as_ref()), "{lines:?}");
    assert!(lines[1].contains(&format!("mount {}", holder.mounts[0].mount_id)), "{lines:?}");
}

#[test]
fn a_clear_scan_prints_nothing() {
    let mut scan: HolderScan = a_scan();
    scan.own_mounts.clear();
    scan.holders.clear();
    assert!(the_holder_lines(&scan).is_empty());
}
