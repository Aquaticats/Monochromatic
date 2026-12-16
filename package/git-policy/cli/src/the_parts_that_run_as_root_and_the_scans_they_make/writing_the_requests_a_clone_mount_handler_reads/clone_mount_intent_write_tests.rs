//! What:
//!  Controls of the wrapper's request payloads and its gate:
//!  the intent property's one key and exact value,
//!  the nudge's one key and the nonce alone,
//!  and a refused gate making no request and opening no device.
//! Why:
//!  A request supplies no path,
//!  dataset name or mount flag,
//!  and the wrapper may open `/dev/zfs` only after the gate passes
//!  (`doc/planning/cli-git-zfs-worktree-design-proposal.md`,
//!  "Requests,
//! results and ordering";
//!  `doc/decision/cli-git-zfs-runtime-layout-checker.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(intentProperty(intent).get(DESIRED_STATE_PROPERTY)).toBe('v1:...:mount');
//! ```

use super::{
    CloneIntentWriter,
    IntentWriteRefusal,
    intent_property,
    intent_property_with_values,
    nudge_property,
};
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_zfs_kernel_gate::gate_verdict::{
    BeforeRequests,
    Verdict,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_intent::{
    MountIntent,
    MountOperation,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::clone_mount_property_names::{
    DESIRED_STATE_PROPERTY,
    SWEEP_NONCE_PROPERTY,
};
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::request_nonce::RequestNonce;
use monochromatic_zfs_request_to_openzfs_kernel_device::{
    CompatibilityRefusal,
    CompatibilityStep,
    NvList,
};

/// The clone every payload names.
const CLONE: &str = "zpcachyos/nosnap/clones/one";

/// The clone property a control states beside the intent,
/// under a name no release writes.
const A_CALLERS_PROPERTY: &str = "a-controls-caller";
/// That property's value.
const A_CALLERS_VALUE: &str = "v1:a-controls-caller";
/// The second clone property a control states beside the intent,
/// under a name no release writes.
const A_FORCE_PROPERTY: &str = "a-controls-force";
/// That property's value.
const A_FORCE_VALUE: &str = "v1:a-controls-force";

/// The nonce the controls write.
fn nonce() -> RequestNonce {
    return RequestNonce::parse("0123456789abcdef0123456789abcdef")
        .expect("the control nonce is valid");
}

/// A gate that refuses at the device step without reading a device.
struct RefusingGate;

impl BeforeRequests for RefusingGate {
    fn verdict(&self) -> Verdict {
        return Verdict::Refused(CompatibilityRefusal {
            step: CompatibilityStep::Device,
            file: None,
            detail: String::from("the control's own refusal"),
        });
    }
}

/// The intent payload carries one key and exactly the designed value.
#[test]
fn the_intent_payload_is_one_property_with_the_designed_value() {
    for (operation, word) in [
        (MountOperation::Mount, "mount"),
        (MountOperation::Unmount, "unmount"),
    ] {
        let intent: MountIntent = MountIntent {
            operation,
            nonce: nonce(),
        };
        let payload = intent_property(&intent);
        assert_eq!(payload.iter().count(), 1);
        assert_eq!(
            payload.get_str(DESIRED_STATE_PROPERTY),
            Some(format!("v1:{}:{word}", nonce().as_str()).as_str())
        );
        assert_eq!(payload.get_str(SWEEP_NONCE_PROPERTY), None);
        assert!(
            !payload
                .get_str(DESIRED_STATE_PROPERTY)
                .unwrap_or_default()
                .contains('/')
        );
        assert!(
            !payload
                .get_str(DESIRED_STATE_PROPERTY)
                .unwrap_or_default()
                .contains("flag")
        );
    }
}

/// The values a removal adds travel in the intent's own list,
/// each one before the desired-state pair,
/// so one call lands the three under one nonce and no call lands the intent alone.
#[test]
fn the_values_a_removal_adds_come_before_the_one_intent_pair() {
    let intent: MountIntent = MountIntent {
        operation: MountOperation::Unmount,
        nonce: nonce(),
    };
    // What: the two pairs a control states, under names no release writes, so the control asserts the shape and no value.
    // Why:  the names and the values a real removal writes are that folder's own, and this control is about their place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const values = [{ name: 'a-controls-caller', value: 'v1:one' }, { name: 'a-controls-force', value: 'v1:two' }];
    // ```
    let mut values: NvList = NvList::new();
    values.add_str(A_CALLERS_PROPERTY, A_CALLERS_VALUE);
    values.add_str(A_FORCE_PROPERTY, A_FORCE_VALUE);
    let payload: NvList = intent_property_with_values(&intent, &values);
    let names: Vec<&str> = payload
        .iter()
        .map(|pair| return pair.name.as_str())
        .collect();
    assert_eq!(
        names,
        vec![A_CALLERS_PROPERTY, A_FORCE_PROPERTY, DESIRED_STATE_PROPERTY],
        "the values come first and the intent's own pair is last"
    );
    assert_eq!(payload.get_str(A_CALLERS_PROPERTY), Some(A_CALLERS_VALUE));
    assert_eq!(payload.get_str(A_FORCE_PROPERTY), Some(A_FORCE_VALUE));
    assert_eq!(
        payload.get_str(DESIRED_STATE_PROPERTY),
        intent_property(&intent).get_str(DESIRED_STATE_PROPERTY),
        "the intent's own pair is the one it is written as alone"
    );
}

/// The nudge payload carries one key and the nonce alone,
/// so it names no operation.
#[test]
fn the_nudge_payload_is_the_nonce_alone() {
    let payload = nudge_property(&nonce());
    assert_eq!(payload.iter().count(), 1);
    assert_eq!(
        payload.get_str(SWEEP_NONCE_PROPERTY),
        Some(nonce().as_str())
    );
    assert_eq!(payload.get_str(DESIRED_STATE_PROPERTY), None);
    let value: &str = payload.get_str(SWEEP_NONCE_PROPERTY).unwrap_or_default();
    assert!(!value.contains("mount"), "{value}");
    assert!(!value.contains(':'), "{value}");
}

/// A refused gate answers before any device is opened,
/// so a machine without `/dev/zfs` still runs this refusal.
#[test]
fn a_refused_gate_opens_no_device() {
    let refusal: IntentWriteRefusal = CloneIntentWriter::open(&RefusingGate, CLONE)
        .err()
        .expect("the gate refuses");
    match &refusal {
        IntentWriteRefusal::Gate {
            line,
        } => assert!(line.contains("device"), "{line}"),
        other => panic!("the refusal is the gate's: {other:?}"),
    }
    let message: String = refusal.message();
    assert!(message.contains("no request was made"), "{message}");
    assert!(message.contains(DESIRED_STATE_PROPERTY), "{message}");
}
