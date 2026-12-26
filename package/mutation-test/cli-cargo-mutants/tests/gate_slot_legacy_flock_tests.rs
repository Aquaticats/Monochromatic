//! What:
//!  Replays the captured earlier-release lock compatibility cases.
//! Why:
//!  Probing and keeping the old kernel lock decides whether both releases share a slot safely.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(await probeLegacyLock({ path, retireWhenFree: true })).toBe(expected);
//! ```

#[path = "gate_slot_support/gate_slot_fixture_load.rs"]
mod gate_slot_fixture_load;
#[path = "gate_slot_support/gate_slot_legacy_asserts.rs"]
mod gate_slot_legacy_asserts;
#[path = "gate_slot_support/gate_slot_normalize.rs"]
mod gate_slot_normalize;
#[path = "gate_slot_support/gate_slot_old_holder.rs"]
mod gate_slot_old_holder;
#[path = "gate_slot_support/gate_slot_tree.rs"]
mod gate_slot_tree;

use crate::gate_slot_legacy_asserts::{
    assert_error_matches,
    assert_standing,
    expected_bool,
    file_exists,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_legacy_hold::{
    HoldLegacyLockInput,
    LegacyHold,
    hold_legacy_lock,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_legacy_probe::{
    ProbeLegacyLockInput,
    probe_legacy_lock,
    probe_legacy_lock_default,
};
use serde_json::Value;
use std::fs;
use std::os::unix::fs::{
    FileTypeExt,
    PermissionsExt,
};
use std::path::Path;
use tempfile::TempDir;

/// Replays one legacy lock fixture case in its disposable directory.
fn replay_row(
    row: &Value,
    root: &Path,
) {
    let id: &str = gate_slot_fixture_load::text(row, "id");
    let case: &Value = row.get("case").expect("legacy case object");
    let setup: &str = gate_slot_fixture_load::text(case, "setup");
    let expected: &Value = row.get("expected").expect("legacy expected");
    let value: &Value = &expected["value"];
    let root_text: String = root.to_string_lossy().into_owned();
    let slot_file: std::path::PathBuf = root.join("slot-1.lock");
    let slot_text: &str = slot_file.to_str().expect("UTF-8 fixture path");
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
        "held" => {
            let mut holder = gate_slot_old_holder::start_old_holder(slot_file.as_path());
            let standing = probe_legacy_lock_default(slot_text, true).expect("held probe");
            assert_standing(id, standing, value);
            assert_eq!(
                file_exists(slot_file.as_path()),
                expected_bool(value, "exists")
            );
            holder.kill();
        }
        "killed" => {
            let mut holder = gate_slot_old_holder::start_old_holder(slot_file.as_path());
            let before = probe_legacy_lock_default(slot_text, true).expect("before kill");
            holder.kill();
            let after = probe_legacy_lock_default(slot_text, true).expect("after kill");
            assert_eq!(
                before.as_str(),
                gate_slot_fixture_load::text(value, "before"),
                "{id}: before"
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
        "directory" => {
            if id.contains("probe directory") {
                let path = root.join("evidence");
                fs::create_dir(path.as_path()).expect("evidence directory");
                let mut holder = gate_slot_old_holder::start_old_holder(path.as_path());
                let held = probe_legacy_lock_default(path.to_str().expect("UTF-8 path"), false)
                    .expect("directory held probe");
                holder.kill();
                let free = probe_legacy_lock_default(path.to_str().expect("UTF-8 path"), false)
                    .expect("directory free probe");
                assert_eq!(
                    held.as_str(),
                    gate_slot_fixture_load::text(value, "held"),
                    "{id}: held"
                );
                assert_eq!(
                    free.as_str(),
                    gate_slot_fixture_load::text(value, "free"),
                    "{id}: free"
                );
                assert_eq!(
                    fs::symlink_metadata(path.as_path())
                        .map(|metadata| return metadata.is_dir())
                        .unwrap_or(false),
                    expected_bool(value, "isDirectory")
                );
            } else if id.contains("hold keeps directory") {
                let first = hold_legacy_lock(&HoldLegacyLockInput {
                    path: root_text.as_str(),
                    create: false,
                    program: None,
                    attempts_left: None,
                })
                .expect("directory hold");
                let LegacyHold::Kept {
                    mut lock,
                } = first
                else {
                    panic!("{id}: expected kept hold");
                };
                let second = hold_legacy_lock(&HoldLegacyLockInput {
                    path: root_text.as_str(),
                    create: false,
                    program: None,
                    attempts_left: None,
                })
                .expect("second directory hold");
                assert!(matches!(second, LegacyHold::Busy), "{id}: second busy");
                lock.release();
                let again = hold_legacy_lock(&HoldLegacyLockInput {
                    path: root_text.as_str(),
                    create: false,
                    program: None,
                    attempts_left: None,
                })
                .expect("again directory hold");
                assert!(matches!(again, LegacyHold::Kept { .. }), "{id}: again kept");
            } else {
                fs::create_dir(slot_file.as_path()).expect("slot path directory");
                let outcome = hold_legacy_lock(&HoldLegacyLockInput {
                    path: slot_text,
                    create: true,
                    program: None,
                    attempts_left: None,
                });
                assert_error_matches(
                    id,
                    &outcome.expect_err("directory refused"),
                    &value["outcome"],
                    root_text.as_str(),
                );
                assert_eq!(
                    fs::symlink_metadata(slot_file.as_path())
                        .map(|metadata| return metadata.is_dir())
                        .unwrap_or(false),
                    expected_bool(value, "stillDirectory")
                );
            }
        }
        "pipe" => {
            let made = rustix::fs::mkfifoat(
                rustix::fs::CWD,
                slot_text,
                rustix::fs::Mode::from_raw_mode(0o600),
            );
            if let Err(error) = made {
                panic!("{id}: mkfifo failed: {error}");
            }
            let outcome = hold_legacy_lock(&HoldLegacyLockInput {
                path: slot_text,
                create: true,
                program: None,
                attempts_left: None,
            });
            assert_error_matches(
                id,
                &outcome.expect_err("pipe refused"),
                &value["outcome"],
                root_text.as_str(),
            );
            let is_fifo: bool = fs::symlink_metadata(slot_file.as_path())
                .map(|metadata| return metadata.file_type().is_fifo())
                .unwrap_or(false);
            assert_eq!(is_fifo, expected_bool(value, "stillFifo"));
        }
        "symlink" => {
            let target = root.join("elsewhere");
            fs::write(target.as_path(), "").expect("symlink target");
            std::os::unix::fs::symlink(target.as_path(), slot_file.as_path())
                .expect("symlink lock file");
            let outcome = probe_legacy_lock_default(slot_text, true);
            assert_error_matches(
                id,
                &outcome.expect_err("symlink refused"),
                &value["outcome"],
                root_text.as_str(),
            );
            assert_eq!(
                fs::symlink_metadata(slot_file.as_path())
                    .map(|metadata| return metadata.file_type().is_symlink())
                    .unwrap_or(false),
                expected_bool(value, "link")
            );
            assert_eq!(
                fs::symlink_metadata(target.as_path())
                    .map(|metadata| return metadata.is_file())
                    .unwrap_or(false),
                expected_bool(value, "targetFile")
            );
        }
        "create-missing" => {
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
        "busy-and-missing" => {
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
            let missing_path: std::path::PathBuf = root.join("missing");
            let missing = hold_legacy_lock(&HoldLegacyLockInput {
                path: missing_path.to_str().expect("UTF-8 path"),
                create: false,
                program: None,
                attempts_left: None,
            })
            .expect("missing hold");
            assert!(matches!(missing, LegacyHold::Absent), "{id}: absent");
        }
        other => {
            if other.starts_with("fake-flock") {
                fs::write(slot_file.as_path(), "").expect("empty lock file");
                let program: std::path::PathBuf = match other {
                    "fake-flock-missing" => root.join("no-such-flock"),
                    _ => root.join("flock"),
                };
                if other == "fake-flock-exit" {
                    let script = "#!/bin/sh\nprintf 'boom\\n' >&2\nexit 3\n";
                    fs::write(program.as_path(), script).expect("fake flock script");
                    let mut permissions = fs::metadata(program.as_path())
                        .expect("script metadata")
                        .permissions();
                    permissions.set_mode(0o755);
                    fs::set_permissions(program.as_path(), permissions).expect("script mode");
                }
                if other == "fake-flock-killed" {
                    fs::create_dir(program.as_path()).expect("unspawnable flock directory");
                }
                let found = probe_legacy_lock(&ProbeLegacyLockInput {
                    path: slot_text,
                    retire_when_free: true,
                    program: Some(program.to_str().expect("UTF-8 program")),
                    after_locking: None,
                    attempts_left: None,
                });
                assert_error_matches(
                    id,
                    &found.expect_err("probe failed closed"),
                    &value["outcome"],
                    root_text.as_str(),
                );
                assert_eq!(
                    file_exists(slot_file.as_path()),
                    expected_bool(value, "exists")
                );
            }
        }
    }
}

/// Every captured legacy-lock fixture case matches.
#[test]
fn captured_legacy_lock_cases_match() {
    let fixture: Value = gate_slot_fixture_load::load_fixture("legacy-flock.json");
    assert_eq!(
        gate_slot_fixture_load::text(&fixture, "sourceCommit"),
        "392d0f685a746ea3fcd5407dd1d0f78d623cc1c1"
    );
    let cases: &Vec<Value> = fixture
        .get("cases")
        .and_then(Value::as_array)
        .expect("legacy cases");
    for row in cases {
        let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-legacy-");
        replay_row(row, temp.path());
    }
}
