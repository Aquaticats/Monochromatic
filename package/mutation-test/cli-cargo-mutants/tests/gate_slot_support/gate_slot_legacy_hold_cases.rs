//! What:
//!  Replaying the legacy lock hold cases that create a missing slot or meet an old holder.
//! Why:
//!  The created slot and the live old holder check the lock's standing after the hold ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(holdLegacyLock({ path, create: true })).toBe('kept');
//! ```

use crate::gate_slot_fixture_load;
use crate::gate_slot_legacy_asserts::{
    assert_standing,
    expected_bool,
    file_exists,
};
use crate::gate_slot_old_holder;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_legacy_hold::{
    HoldLegacyLockInput,
    LegacyHold,
    hold_legacy_lock,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_legacy_probe::probe_legacy_lock_default;
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

/// Replays the `absent`,
/// `free-file` and `free-probe-only` cases against the slot directory.
pub(super) fn replay_absent_or_free_slot(
    id: &str,
    setup: &str,
    slot_file: &Path,
    slot_text: &str,
    value: &Value,
) {
    match setup {
        "absent" => {
            let standing = probe_legacy_lock_default(slot_text, true).expect("absent probe");
            assert_standing(id, standing, value);
            assert_eq!(
                file_exists(slot_file.as_path()),
                expected_bool(value, "exists")
            );
        }
        "free-file" => {
            fs::write(slot_file.as_path(), "").expect("empty lock file");
            let standing = probe_legacy_lock_default(slot_text, true).expect("retire free file");
            assert_standing(id, standing, value);
            assert_eq!(
                file_exists(slot_file.as_path()),
                expected_bool(value, "exists")
            );
        }
        "free-probe-only" => {
            fs::write(slot_file.as_path(), "").expect("empty lock file");
            let standing = probe_legacy_lock_default(slot_text, false).expect("probe only");
            assert_standing(id, standing, value);
            assert_eq!(
                file_exists(slot_file.as_path()),
                expected_bool(value, "exists")
            );
        }
        other => panic!("unexpected slot setup {other}"),
    }
}

/// Replays the `create-missing` case against the slot directory.
pub(super) fn replay_create_missing(
    id: &str,
    slot_file: &Path,
    slot_text: &str,
    value: &Value,
) {
    let first = hold_legacy_lock(&HoldLegacyLockInput {
        path: slot_text,
        create: true,
        program: None,
        attempts_left: None,
    })
    .expect("create missing hold");
    let LegacyHold::Kept {
        mut lock,
    } = first
    else {
        panic!("{id}: expected kept");
    };
    let during = probe_legacy_lock_default(slot_text, false).expect("during");
    lock.release();
    let after = probe_legacy_lock_default(slot_text, false).expect("after");
    assert_eq!(
        during.as_str(),
        gate_slot_fixture_load::text(value, "during"),
        "{id}: during"
    );
    assert_eq!(
        after.as_str(),
        gate_slot_fixture_load::text(value, "after"),
        "{id}: after"
    );
    assert_eq!(
        file_exists(slot_file.as_path()),
        expected_bool(value, "exists")
    );
}

/// Replays the `busy-and-missing` case against the slot directory.
pub(super) fn replay_busy_and_missing(
    id: &str,
    root: &Path,
    slot_file: &Path,
    slot_text: &str,
) {
    let mut holder = gate_slot_old_holder::start_old_holder(slot_file.as_path());
    let busy = hold_legacy_lock(&HoldLegacyLockInput {
        path: slot_text,
        create: true,
        program: None,
        attempts_left: None,
    })
    .expect("busy hold");
    assert!(matches!(busy, LegacyHold::Busy), "{id}: busy");
    holder.kill();
    let missing_path: PathBuf = root.join("missing");
    let missing = hold_legacy_lock(&HoldLegacyLockInput {
        path: missing_path.to_str().expect("UTF-8 path"),
        create: false,
        program: None,
        attempts_left: None,
    })
    .expect("missing hold");
    assert!(matches!(missing, LegacyHold::Absent), "{id}: absent");
}
