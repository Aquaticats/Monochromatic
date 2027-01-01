//! What:
//!  Extra controls for replaced legacy lock files and refusal paths.
//! Why:
//!  A replaced path must not be removed and a directory at a slot file must refuse.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await probeLegacyLock({ path, retireWhenFree: true, afterLocking })).toBe('held');
//! ```

use monochromatic_empty_home as _;

#[path = "gate_slot_support/gate_slot_old_holder.rs"]
mod gate_slot_old_holder;
#[path = "gate_slot_support/gate_slot_tree.rs"]
mod gate_slot_tree;

use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_errors::GateSlotError;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_legacy_hold::{
    HoldLegacyLockInput,
    hold_legacy_lock,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_legacy_probe::{
    ProbeLegacyLockInput,
    probe_legacy_lock,
};
use std::cell::RefCell;
use std::fs;
use tempfile::TempDir;

/// Checks whether a path exists as a plain file.
fn file_exists(path: &std::path::Path) -> bool {
    return fs::symlink_metadata(path)
        .map(|metadata| return metadata.is_file())
        .unwrap_or(false);
}

/// A replaced file is not removed and the new old-style holder is respected.
#[test]
fn probe_respects_holder_that_replaces_the_locked_file() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-swapped-");
    let path = temp.path().join("slot-1.lock");
    fs::write(path.as_path(), "").expect("initial lock file");
    let replacement: RefCell<Option<gate_slot_old_holder::OldHolder>> = RefCell::new(None);
    let callback = || -> Result<(), GateSlotError> {
        fs::remove_file(path.as_path()).expect("remove original file");
        let holder = gate_slot_old_holder::start_old_holder(path.as_path());
        *replacement.borrow_mut() = Some(holder);
        return Ok(());
    };
    let found = probe_legacy_lock(&ProbeLegacyLockInput {
        path: path.to_str().expect("UTF-8 path"),
        retire_when_free: true,
        program: None,
        after_locking: Some(&callback),
        attempts_left: None,
    });
    assert_eq!(found.expect("swapped probe").as_str(), "held");
    assert!(file_exists(path.as_path()));
    let mut borrowed = replacement.borrow_mut();
    if let Some(holder) = borrowed.as_mut() {
        holder.kill();
    }
}

/// Holding a directory or pipe at a slot file refuses and names the path.
#[test]
fn refusing_paths_keeps_the_claim_and_directory() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-hold-refusal-");
    let path = temp.path().join("slot-1.lock");
    fs::create_dir(path.as_path()).expect("slot directory");
    let kept = hold_legacy_lock(&HoldLegacyLockInput {
        path: path.to_str().expect("UTF-8 path"),
        create: true,
        program: None,
        attempts_left: None,
    });
    let error = kept.expect_err("directory refused");
    assert!(error.message().contains(path.to_str().expect("UTF-8 path")));
    assert!(
        fs::symlink_metadata(path.as_path())
            .map(|metadata| return metadata.is_dir())
            .unwrap_or(false)
    );
}
