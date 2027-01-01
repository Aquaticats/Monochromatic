//! What:
//!  The controls of one scan's answer as a report that names holders reads it:
//!  a holder's namespace and task,
//!  the reader's own mounts kept apart,
//!  and an incomplete read in the scan's own words.
//! Why:
//!  A live scan cannot be made on this machine's own pool by a control,
//!  so the mapping is proved on a value the control writes,
//!  and the live half is covered by the arm that runs in a guest.
//!  Never part of the release executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = holdersOf(scanWithOneHolder);
//! expect(answer.holders[0]).toEqual({ namespace: 'mnt:[4026532001]', task: 777, mountPoint: '/cache/staged-7' });
//! ```

use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::control_home;
/// The mapping,
/// the scan it reads,
/// and the scan's own cause of an incomplete read.
use super::{
    AProvenHolder,
    holders_of,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::NamespaceHolder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::held_mounts::HeldMount;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::scanning_for_holders_and_reading_the_answer_back::holder_scan::HolderScan;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_values_and_refusals_of_a_holder_answer_and_the_forced_removal_seam::incomplete_reads::IncompleteRead;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::RequestNonce;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use std::path::PathBuf;

/// The namespace the control's holder is in.
const A_HOLDERS_NAMESPACE: &str = "mnt:[4026532001]";

/// The task the control's holder names.
const A_HOLDERS_TASK: u32 = 777;

/// The namespace the reader's own task is in.
const THE_READERS_NAMESPACE: &str = "mnt:[4026531840]";

/// A scan of one dataset that found nothing.
fn a_clear_scan() -> HolderScan {
    return HolderScan {
        dataset: DatasetGuid::parse("7").expect("a canonical GUID"),
        source: String::from("tank/clones/one"),
        nonce: RequestNonce::parse("0123456789abcdef0123456789abcdef").expect("a nonce"),
        own_namespace: Some(String::from(THE_READERS_NAMESPACE)),
        namespaces_scanned: 1,
        own_mounts: Vec::new(),
        holders: Vec::new(),
        incomplete: Vec::new(),
        time: String::from("2026-11-27T00:00:00-05:00"),
    };
}

/// One mount the control's scan matched.
fn a_mount(mount_point: &str) -> HeldMount {
    return HeldMount {
        mount_id: 41,
        root: PathBuf::from("/"),
        mount_point: PathBuf::from(mount_point),
    };
}

/// What:
///  A holder is named by the namespace it is in and one live task there,
///  which is what the plan asks a report to print.
#[test]
fn a_holder_is_named_by_its_namespace_and_its_task() {
    let mut scan: HolderScan = a_clear_scan();
    scan.holders = Vec::from([NamespaceHolder {
        namespace: String::from(A_HOLDERS_NAMESPACE),
        task: PathBuf::from(format!("/proc/{A_HOLDERS_TASK}/task/{A_HOLDERS_TASK}")),
        mounts: Vec::from([a_mount(control_home("user", ".cache/cli-git/staged-7"))]),
    }]);
    let answer = holders_of(&scan);
    assert_eq!(
        answer.holders,
        Vec::from([AProvenHolder {
            namespace: String::from(A_HOLDERS_NAMESPACE),
            task: A_HOLDERS_TASK,
            mount_point: PathBuf::from(control_home("user", ".cache/cli-git/staged-7")),
        }])
    );
    assert!(answer.own_mounts.is_empty());
    assert!(answer.incomplete.is_empty());
}

/// What:
///  The reader's own mounts are kept apart from the namespaces a removal must ask to unmount,
///  and they are still named.
#[test]
fn the_readers_own_mounts_are_kept_apart() {
    let mut scan: HolderScan = a_clear_scan();
    scan.own_mounts = Vec::from([a_mount("/repo/.claude/worktrees/one")]);
    let answer = holders_of(&scan);
    assert!(answer.holders.is_empty());
    assert_eq!(
        answer.own_mounts,
        Vec::from([PathBuf::from("/repo/.claude/worktrees/one")])
    );
    assert_eq!(
        answer.own_namespace,
        Some(String::from(THE_READERS_NAMESPACE))
    );
}

/// What:
///  An incomplete read is printed in the scan's own words,
///  with the namespace and the task it belongs to.
/// Why:
///  A scan that could not read every table proves no absence,
///  and a person needs to know which read kept it from proving one.
#[test]
fn an_incomplete_read_names_its_cause_and_its_namespace() {
    let mut scan: HolderScan = a_clear_scan();
    scan.incomplete = Vec::from([IncompleteRead::TableUnreadable {
        namespace: String::from(A_HOLDERS_NAMESPACE),
        task: PathBuf::from(format!("/proc/{A_HOLDERS_TASK}/task/{A_HOLDERS_TASK}")),
        reason: String::from("Permission denied (os error 13)"),
    }]);
    let answer = holders_of(&scan);
    assert!(answer.holders.is_empty());
    assert_eq!(answer.incomplete.len(), 1);
    let said: &str = answer.incomplete[0].as_str();
    assert!(said.contains(A_HOLDERS_NAMESPACE), "{said}");
    assert!(said.contains(A_HOLDERS_TASK.to_string().as_str()), "{said}");
}

/// What:
///  A task name that is not a number names no task,
///  and the holder is still named by its namespace.
#[test]
fn a_task_name_that_is_not_a_number_names_no_task() {
    let mut scan: HolderScan = a_clear_scan();
    scan.holders = Vec::from([NamespaceHolder {
        namespace: String::from(A_HOLDERS_NAMESPACE),
        task: PathBuf::from("/proc/not-a-number/task/not-a-number"),
        mounts: Vec::from([a_mount("/cache/staged-7")]),
    }]);
    let answer = holders_of(&scan);
    assert_eq!(answer.holders.len(), 1);
    assert_eq!(answer.holders[0].task, 0);
    assert_eq!(answer.holders[0].namespace, A_HOLDERS_NAMESPACE);
}

/// A workstation report held 1,023 failed namespace links beside one different failure.
/// The task numbers and the count must survive even when the common path is printed once.
#[test]
fn repeated_unreadable_namespaces_keep_each_process_and_thread_in_order() {
    let mut scan = a_clear_scan();
    let failed_link = |path: &str| {
        return IncompleteRead::NamespaceLinkUnreadable {
            thread: PathBuf::from(path),
            reason: String::from("not readable"),
        };
    };
    scan.incomplete = vec![
        failed_link("/proc/14/task/14"),
        failed_link("/proc/14/task/15"),
        failed_link("/proc/28/task/28"),
        IncompleteRead::NoTaskAtTheNamespaceRoot {
            namespace: String::from(A_HOLDERS_NAMESPACE),
        },
        failed_link("/proc/31/task/32"),
        failed_link("/proc/invalid/task/33"),
        failed_link("/proc/41/task/42"),
        failed_link("/proc/51/task/52"),
    ];

    let answer = holders_of(&scan);
    assert_eq!(answer.incomplete.len(), scan.incomplete.len());
    let details = answer.incomplete.join("; ");
    assert_eq!(
        details.matches("namespace-link-unreadable").count(),
        4,
        "{details}"
    );
    assert_eq!(
        details.matches("/proc/PID/task/TID").count(),
        2,
        "{details}"
    );
    for expected in [
        "14; 14/15; 28",
        A_HOLDERS_NAMESPACE,
        "namespace-link-unreadable at /proc/31/task/32",
        "namespace-link-unreadable at /proc/invalid/task/33",
        "41/42; 51/52",
    ] {
        assert!(details.contains(expected), "{details}");
    }
}

/// The last record can account for more unreadable links than fit in the list.
/// Its position in the report says nothing about how many the scan encountered.
#[test]
fn an_unreadable_namespace_summary_gives_both_the_limit_and_the_total() {
    let mut scan = a_clear_scan();
    scan.incomplete
        .push(IncompleteRead::RefusedLinksPastTheBound {
            counted: 1_051,
            bound: 1_024,
        });
    let answer = holders_of(&scan);
    let [summary] = answer.incomplete.as_slice() else {
        panic!("the scan supplied one summary");
    };
    assert!(summary.contains(scan.incomplete[0].kind()), "{summary}");
    assert!(summary.contains("1024 of 1051"), "{summary}");
    assert!(summary.contains("27 omitted"), "{summary}");
}
