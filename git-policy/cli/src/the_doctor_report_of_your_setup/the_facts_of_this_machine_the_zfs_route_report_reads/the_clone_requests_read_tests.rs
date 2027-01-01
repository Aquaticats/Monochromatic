//! What:
//!  The controls of each clone's request and the receipt that answers it:
//!  a clone that asks under a nonce and a receipt of this boot that answers it,
//!  a clone that asks for nothing,
//!  a property the grammar refuses,
//!  and a receipt the folder's owner term refuses.
//! Why:
//!  A request with no receipt of this boot is the one work item a person can act on,
//!  while a property or a receipt nobody could read proves nothing,
//!  so the two arms must be shown apart from a fixture folder.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(theRequestFacts({ datasets, receipts, unread })[0]).toEqual({ clone, intentNonce, receiptNonce, receiptBoot });
//! ```

/// The read a control judges.
use super::the_request_facts;
/// The check a failed read answers.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckOutcome,
    CheckReport,
};
/// One clone's request and the receipt that answers it.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::handler_checks_unresolved_requests::{
    RequestFacts,
    check_unresolved_requests,
};
/// One dataset's facts,
/// with a control's own properties.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_datasets::DatasetBuilder;
/// The names the design's layout fixes.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::route_test_facts_names::{
    CLONE_DATASET,
    LIVE_BOOT,
};
/// One dataset's role and reading.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_dataset_roles::{
    DatasetFacts,
    DatasetRole,
};
/// What a dataset's read answered.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
/// One fixture folder of this call's own.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
/// The account this process runs as.
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_grants::this_account;
/// The property a clone asks through,
/// the nonce it asks under,
/// and the boot this report judges records against.
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    CloneMountReceipt,
    DESIRED_STATE_PROPERTY,
    DatasetGuid,
    MountOperation,
    ReceiptOutcome,
    ReceiptsFolder,
    RequestNonce,
};
/// The binding's name-value list,
/// which a dataset's properties are.
use monochromatic_zfs_request_to_openzfs_kernel_device::NvList;
/// The owned paths these controls use.
use std::path::PathBuf;

/// The nonce a control's clone asks under.
const A_NONCE: &str = "0123456789abcdef0123456789abcdef";

/// What:
///  A clone whose own property names a nonce answers that nonce,
///  and a clone whose property names none answers no request.
/// Why:
///  The unresolved-requests check compares a nonce with a receipt's,
///  so a request read from another clone's property would report work nobody asked for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(requests[0].intent?.nonce).toBe(A_NONCE);
/// expect(requests[1].intent).toBeUndefined();
/// ```
#[test]
fn a_clone_that_asks_answers_its_nonce_and_one_that_asks_nothing_answers_none() {
    let receipts: ReceiptsFolder = the_receipts("requests-asking");
    let mut unread: Vec<CheckReport> = Vec::new();
    let asking: Vec<DatasetFacts> = vec![a_clone(&format!("v1:{A_NONCE}:mount"))];
    let requests: Vec<RequestFacts> = the_request_facts(asking.as_slice(), &receipts, &mut unread);
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].clone, CLONE_DATASET);
    let intent = requests[0].intent.as_ref().expect("the local request");
    assert_eq!(intent.nonce.as_str(), A_NONCE);
    assert_eq!(intent.operation, MountOperation::Mount);
    assert_eq!(requests[0].receipt, None);
    assert!(unread.is_empty(), "{unread:?}");
    let quiet: Vec<DatasetFacts> = vec![a_clone_without_a_property()];
    let quiet_requests: Vec<RequestFacts> =
        the_request_facts(quiet.as_slice(), &receipts, &mut unread);
    assert_eq!(quiet_requests[0].intent, None);
    assert!(unread.is_empty(), "{unread:?}");
}

/// What:
///  A real unmount receipt answers the unmount alone,
///  even when a mount uses the same nonce.
/// Why:
///  The published doctor passed the mount in a guest while the wait would reject that receipt.
///  Publishing through the real store keeps both the receipt grammar and the reader under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// publish(unmounted);
/// expect(report('unmount')).toPass();
/// expect(report('mount')).toFind('request');
/// ```
#[test]
fn an_unmount_receipt_cannot_answer_a_mount_under_the_same_nonce() {
    let receipts: ReceiptsFolder = the_receipts("opposite-operation");
    let guid: DatasetGuid = DatasetGuid::parse(&DatasetBuilder::clone().build().guid.to_string())
        .expect("the fixture clone has a canonical GUID");
    let answer: CloneMountReceipt = CloneMountReceipt {
        dataset: guid,
        operation: MountOperation::Unmount,
        nonce: RequestNonce::parse(A_NONCE).expect("the fixture request has a nonce"),
        outcome: ReceiptOutcome::Done,
        mount: None,
        failed_step: None,
        errno: None,
        boot: String::from(LIVE_BOOT),
        time: String::from("2026-12-13T00:08:43.486Z"),
        said: None,
    };
    receipts.publish(&answer).expect("an unmount receipt");
    let report = |operation: MountOperation| {
        let mut unread: Vec<CheckReport> = Vec::new();
        let dataset: DatasetFacts = a_clone(&format!("v1:{A_NONCE}:{}", operation.word()));
        let requests: Vec<RequestFacts> = the_request_facts(&[dataset], &receipts, &mut unread);
        assert!(unread.is_empty(), "{unread:?}");
        return check_unresolved_requests(&requests, LIVE_BOOT);
    };
    assert!(matches!(
        report(MountOperation::Unmount),
        CheckOutcome::Pass { .. }
    ));
    let outcome: CheckOutcome = report(MountOperation::Mount);
    let CheckOutcome::Finding {
        detail,
        ..
    } = outcome
    else {
        panic!("the unmount receipt was counted as an answer to a mount: {outcome:?}");
    };
    assert!(detail.contains(CLONE_DATASET), "{detail}");
    assert!(detail.contains(A_NONCE), "{detail}");
    assert!(detail.contains("`mount`"), "{detail}");
    assert!(detail.contains("`unmount`"), "{detail}");
}

/// What:
///  A property the grammar refuses answers the requests' check an unknown naming the clone,
///  and the clone keeps no nonce.
/// Why:
///  Words this route refuses prove nothing about the request,
///  so reporting the clone as unresolved would accuse it of asking for work nobody can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(unread.map((r) => r.check)).toEqual(['unresolved-requests']);
/// ```
#[test]
fn a_property_the_grammar_refuses_answers_an_unknown() {
    let receipts: ReceiptsFolder = the_receipts("requests-refused");
    let mut unread: Vec<CheckReport> = Vec::new();
    let refused: Vec<DatasetFacts> = vec![a_clone("words this grammar refuses")];
    let requests: Vec<RequestFacts> = the_request_facts(refused.as_slice(), &receipts, &mut unread);
    assert_eq!(requests[0].intent, None);
    assert_eq!(
        unread
            .iter()
            .map(|report| return report.check)
            .collect::<Vec<Check>>(),
        vec![Check::UnresolvedRequests]
    );
    assert!(
        unread[0].line().contains(CLONE_DATASET),
        "{}",
        unread[0].line()
    );
}

/// What:
///  A receipt filed by another account answers the requests' check an unknown,
///  because a receipt another account could write decides nothing.
/// Why:
///  The folder's owner term is what makes a receipt an answer the handler filed,
///  and a control's folder belongs to the account running it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(unread.map((r) => r.check)).toEqual(['unresolved-requests']);
/// ```
#[test]
fn a_receipt_another_account_could_have_written_answers_an_unknown() {
    let installed: ReceiptsFolder = the_receipts("requests-receipt-owner");
    let receipts: ReceiptsFolder = ReceiptsFolder::at(
        installed.directory().to_path_buf(),
        this_account().wrapping_add(1),
    );
    let mut unread: Vec<CheckReport> = Vec::new();
    let asking: Vec<DatasetFacts> = vec![a_clone(&format!("v1:{A_NONCE}:mount"))];
    let requests: Vec<RequestFacts> = the_request_facts(asking.as_slice(), &receipts, &mut unread);
    assert_eq!(requests.len(), 1);
    assert_eq!(
        unread
            .iter()
            .map(|report| return report.check)
            .collect::<Vec<Check>>(),
        vec![Check::UnresolvedRequests]
    );
}

/// One receipts folder at a fixture of this call's own,
/// owned by the account running the control.
fn the_receipts(name: &str) -> ReceiptsFolder {
    let root: PathBuf = fixture(name);
    let results: PathBuf = root.join("run/git-worktree-clone-mount-results");
    let receipts: ReceiptsFolder = ReceiptsFolder::at(results, this_account());
    // The writer fixes the mode even when the build folder passes its setgid bit to new folders.
    receipts
        .prepare()
        .expect("the handler's own results folder");
    return receipts;
}

/// One clone whose property names the intent the control chose.
fn a_clone(intent: &str) -> DatasetFacts {
    let facts = DatasetBuilder::clone().build();
    let mut properties: NvList = facts.properties.clone();
    let mut pair: NvList = NvList::new();
    pair.add_str("value", intent);
    pair.add_str("source", facts.name.as_str());
    properties.add_nvlist(DESIRED_STATE_PROPERTY, pair);
    return a_dataset_with(
        crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::CloneObjectFacts {
            properties,
            ..facts
        },
    );
}

/// One clone that asks for nothing.
fn a_clone_without_a_property() -> DatasetFacts {
    return a_dataset_with(DatasetBuilder::clone().build());
}

/// One dataset whose reading holds the facts the control built.
fn a_dataset_with(
    facts: crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_facts::CloneObjectFacts
) -> DatasetFacts {
    return DatasetFacts {
        role: DatasetRole::Clone,
        name: facts.name.clone(),
        reading: Reading::Read(facts),
    };
}
