//! What:
//!  One OpenZFS reply,
//!  a real receipt folder and every kind of event name the cost rule can receive.
//! Why:
//!  Only a request on the exact immediate child can override the idle budget.
//!  An older request or an answer about another operation must not block it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(unanswered('pool/clones/slot@snapshot')).toBe(true);
//! ```

use super::{DatasetReader, EventIdentity, ReceiptsFolder, event_names_unanswered_request, named_clone};
use super::super::sweep_dataset_reader::{ListedChild,ReadFailure};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::{
    CloneMountReceipt, DatasetGuid, MountOperation, ReceiptOutcome, RequestNonce,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::{
    DESIRED_STATE_PROPERTY, NONCE_HEX_DIGITS,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use crate::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::utc_time_stamps_like_javascript::now_iso;
use monochromatic_zfs_request_to_openzfs_kernel_device::{DatasetIdentity,DmuObjsetStats,NvList};
use std::cell::Cell;

/// The configured parent and its one child.
const PARENT: &str = "pool/clones";
const CLONE: &str = "pool/clones/slot";
/// The fixture's one assigned identifier and the boot in which the command is waiting.
const GUID: u64 = 431;
const BOOT: &str = "0f3a5c7e-1b2d-4f60-8a9b-0c1d2e3f4a5b";
/// Another valid fixture boot with a different last digit.
const OTHER_BOOT: &str = "0f3a5c7e-1b2d-4f60-8a9b-0c1d2e3f4a5c";

/// A reader that cannot list siblings or read another dataset.
struct OneClone {
    /// The property the kernel returns and its source.
    properties: NvList,
    /// A failed identity read for a vanished or an unreadable child.
    failure: Option<i32>,
    /// Every lookup by the cost rule.
    calls: Cell<usize>,
}

impl OneClone {
    fn with_intent(
        value: &str,
        source: &str,
    ) -> Self {
        let mut property = NvList::new();
        property.add_str("value", value);
        property.add_str("source", source);
        let mut properties = NvList::new();
        properties.add_nvlist(DESIRED_STATE_PROPERTY, property);
        return Self {
            properties,
            failure: None,
            calls: Cell::new(0),
        };
    }
}

impl DatasetReader for OneClone {
    fn identity(
        &self,
        name: &str,
    ) -> Result<DatasetIdentity, ReadFailure> {
        assert_eq!(name, CLONE);
        self.calls.set(self.calls.get() + 1);
        if let Some(errno) = self.failure {
            return Err(ReadFailure {
                errno: Some(errno),
                said: String::from("fixture identity read"),
            });
        }
        return Ok(DatasetIdentity {
            stats: DmuObjsetStats {
                dds_guid: GUID,
                dds_num_clones: 0,
                dds_creation_txg: 0,
                dds_type: 0,
                dds_is_snapshot: 0,
                dds_inconsistent: 0,
                dds_redacted: 0,
                dds_origin: [0; 256],
                dds_flags: 0,
            },
            properties: self.properties.clone(),
        });
    }

    fn next_child(
        &self,
        _parent: &str,
        _cursor: u64,
    ) -> Result<Option<ListedChild>, String> {
        panic!("an admission decision must not enumerate the pool");
    }
}

/// An empty real store,
/// with the test account in the role of the service.
fn store(name: &str) -> ReceiptsFolder {
    let receipts = ReceiptsFolder::at(
        fixture(name).join("receipts"),
        rustix::process::geteuid().as_raw(),
    );
    receipts.prepare().expect("prepare the fixture store");
    return receipts;
}

fn origin_store(name: &str) -> ReceiptsFolder {
    let receipts = ReceiptsFolder::at(
        fixture(format!("{name}-origin").as_str()).join("receipts"),
        rustix::process::geteuid().as_raw(),
    );
    receipts
        .prepare()
        .expect("prepare the fixture origin store");
    return receipts;
}

#[test]
fn a_parent_a_nested_child_and_an_unrelated_dataset_read_no_clone() {
    let pool = OneClone::with_intent("malformed", CLONE);
    let receipts = store("budget-event-scope");
    for name in [
        None,
        Some(PARENT),
        Some("pool/clones@save"),
        Some("pool/clones/"),
        Some("pool/clones/slot/child"),
        Some("pool/clones-other/slot"),
    ] {
        let event = EventIdentity::of(Some("pool"), name);
        assert_eq!(
            event_names_unanswered_request(
                &event,
                PARENT,
                &pool,
                &receipts,
                &origin_store("budget-event-scope"),
                BOOT
            ),
            Ok(false)
        );
    }
    assert_eq!(pool.calls.get(), 0);
    let event = EventIdentity::of(Some("pool"), Some("pool/clones/slot@save"));
    assert_eq!(named_clone(&event, PARENT), Some(CLONE));
}

#[test]
fn a_local_request_runs_until_an_answer_matches_including_a_refusal() {
    let receipts = store("budget-answers");
    let nonce = "0".repeat(NONCE_HEX_DIGITS);
    let local = OneClone::with_intent(&format!("v1:{nonce}:mount"), CLONE);
    let event = EventIdentity::of(Some("pool"), Some("pool/clones/slot@save"));
    let pending = || {
        return event_names_unanswered_request(
            &event,
            PARENT,
            &local,
            &receipts,
            &origin_store("budget-answers"),
            BOOT,
        );
    };
    assert_eq!(pending(), Ok(true));
    assert_eq!(local.calls.get(), 1);
    let mut answer = CloneMountReceipt {
        dataset: DatasetGuid::parse(&GUID.to_string()).expect("valid fixture GUID"),
        operation: MountOperation::Unmount,
        nonce: RequestNonce::parse(&nonce).expect("valid fixture nonce"),
        outcome: ReceiptOutcome::Refused,
        mount: None,
        failed_step: Some(String::from("read-intent")),
        errno: None,
        boot: String::from(BOOT),
        time: now_iso(),
        said: None,
    };
    receipts
        .publish(&answer)
        .expect("answer the opposite operation");
    assert_eq!(pending(), Ok(true));
    answer.operation = MountOperation::Mount;
    answer.boot = String::from(OTHER_BOOT);
    receipts.publish(&answer).expect("answer in another boot");
    assert_eq!(pending(), Ok(true));
    answer.boot = String::from(BOOT);
    receipts.publish(&answer).expect("file a current refusal");
    assert_eq!(pending(), Ok(false));
    let other = OneClone::with_intent(&format!("v1:{}:mount", "1".repeat(NONCE_HEX_DIGITS)), CLONE);
    assert_eq!(
        event_names_unanswered_request(
            &event,
            PARENT,
            &other,
            &receipts,
            &origin_store("budget-answers"),
            BOOT
        ),
        Ok(true)
    );
    std::fs::write(
        receipts.directory().join(answer.dataset.file_name()),
        "partial",
    )
    .expect("damage this receipt");
    assert!(
        pending()
            .expect_err("a broken receipt must be named")
            .contains(CLONE)
    );
}

#[test]
fn an_inherited_or_vanished_request_is_idle_and_an_unreadable_one_reports_why() {
    let event = EventIdentity::of(None, Some(CLONE));
    let receipts = store("budget-inherited");
    let mut pool = OneClone::with_intent("inherited", PARENT);
    let pending = |reader: &OneClone| {
        return event_names_unanswered_request(
            &event,
            PARENT,
            reader,
            &receipts,
            &origin_store("budget-inherited"),
            BOOT,
        );
    };
    assert_eq!(pending(&pool), Ok(false));
    pool.properties = NvList::new();
    assert_eq!(pending(&pool), Ok(false));
    pool.failure = Some(libc::ENOENT);
    assert_eq!(pending(&pool), Ok(false));
    pool.failure = Some(libc::EIO);
    assert!(
        pending(&pool)
            .expect_err("read failure")
            .contains("fixture identity read")
    );
    let malformed = OneClone::with_intent("wrong", CLONE);
    assert!(
        pending(&malformed)
            .expect_err("unknown request")
            .contains(CLONE)
    );
}

/// The origin snapshot request property is unanswered until its own receipt answers it.
#[test]
fn an_origin_snapshot_request_without_a_matching_receipt_runs() {
    let event = EventIdentity::of(Some("pool"), Some("pool/clones/slot@save"));
    let receipts = store("budget-origin-mount");
    let origin_receipts = origin_store("budget-origin-mount");
    let nonce = "2".repeat(NONCE_HEX_DIGITS);
    let request_text: String = format!("v1|{nonce}|mount|{GUID}|99|7|1000|1|linux:1");
    let mut property = NvList::new();
    property.add_str("value", request_text.as_str());
    property.add_str("source", CLONE);
    let mut properties = NvList::new();
    properties.add_nvlist(crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::ORIGIN_SNAPSHOT_MOUNT_PROPERTY, property);
    let reader = OneClone {
        properties,
        failure: None,
        calls: Cell::new(0),
    };
    let pending = || {
        return event_names_unanswered_request(
            &event,
            PARENT,
            &reader,
            &receipts,
            &origin_receipts,
            BOOT,
        );
    };
    assert_eq!(
        pending(),
        Ok(true),
        "the snapshot request has no receipt yet, so it is a waiting request"
    );
    let answer = CloneMountReceipt {
        dataset: DatasetGuid::parse(&GUID.to_string()).expect("guid"),
        operation: MountOperation::Mount,
        nonce: RequestNonce::parse(&nonce).expect("nonce"),
        outcome: ReceiptOutcome::Done,
        mount: None,
        failed_step: None,
        errno: None,
        said: None,
        boot: String::from(BOOT),
        time: now_iso(),
    };
    origin_receipts
        .publish(&answer)
        .expect("answer the snapshot request");
    assert_eq!(pending(), Ok(false), "its own snapshot receipt answers it");
}

/// An origin snapshot results folder that does not exist yet is no reading error,
/// and a refusal filed in the clone mount results folder answers the request.
#[test]
fn an_absent_origin_results_folder_is_no_reading_error_and_the_fallback_answers() {
    let event = EventIdentity::of(Some("pool"), Some("pool/clones/slot@save"));
    let receipts = store("budget-origin-fallback");
    let missing_origin = ReceiptsFolder::at(
        fixture("budget-origin-fallback-never-made").join("receipts"),
        rustix::process::geteuid().as_raw(),
    );
    let nonce = "3".repeat(NONCE_HEX_DIGITS);
    let request_text: String = format!("v1|{nonce}|mount|{GUID}|99|7|1000|1|linux:1");
    let mut property = NvList::new();
    property.add_str("value", request_text.as_str());
    property.add_str("source", CLONE);
    let mut properties = NvList::new();
    properties.add_nvlist(crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::origin_snapshot_mount_request::ORIGIN_SNAPSHOT_MOUNT_PROPERTY, property);
    let reader = OneClone {
        properties,
        failure: None,
        calls: Cell::new(0),
    };
    let pending = || {
        return event_names_unanswered_request(
            &event,
            PARENT,
            &reader,
            &receipts,
            &missing_origin,
            BOOT,
        );
    };
    assert_eq!(
        pending(),
        Ok(true),
        "an absent origin results folder is the ordinary state before the first answer, not a reading error"
    );
    let refusal = CloneMountReceipt {
        dataset: DatasetGuid::parse(&GUID.to_string()).expect("guid"),
        operation: MountOperation::Mount,
        nonce: RequestNonce::parse(&nonce).expect("nonce"),
        outcome: ReceiptOutcome::Refused,
        mount: None,
        failed_step: Some(String::from("places")),
        errno: None,
        said: Some(String::from(
            "the folder could not be made: Permission denied",
        )),
        boot: String::from(BOOT),
        time: now_iso(),
    };
    receipts
        .publish_origin_snapshot_answer(&refusal)
        .expect("the fallback refusal is filed");
    assert_eq!(
        pending(),
        Ok(false),
        "the refusal in the clone mount results folder answers the origin snapshot request"
    );
}
