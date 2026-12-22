//! What:
//!  Builds the captured `runInSlot` outcomes in disposable slot trees.
//! Why:
//!  The test file compares the captured JSON while each case runs the real loop.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runInSlot({ options, runCommand, write, now });
//! ```

use crate::gate_slot_json_values::{
    array,
    number,
    object,
    text as string_value,
};
use crate::gate_slot_normalize;
use crate::gate_slot_pending_watch::PendingWatch;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_arguments::{
    GateSlotOptions,
    slot_claim_prefix,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_claims::live_owner_of;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_directory_watch::DirectoryWatch;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_errors::GateSlotError;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_run::{
    GateSlotEnvironment,
    run_in_slot,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_taking::{
    SlotAttempt,
    SlotTaken,
    take_any_slot,
};
use serde_json::Value;
use std::path::Path;
use std::process::Command;
use std::sync::{Arc, Mutex};

/// Builds options for one disposable slot directory.
fn options_for(
    root: &Path,
    slot_count: u64,
) -> GateSlotOptions {
    return GateSlotOptions {
        slot_count,
        lock_directory: root.to_string_lossy().into_owned(),
        poll_interval_ms: 600_000,
        notice_interval_ms: 600_000,
        command: vec![String::from("cmd")],
    };
}

/// Polls the legacy kernel lock on a slot file as an earlier-release gate does.
fn legacy_poll_status(path: &str) -> i32 {
    let status = Command::new("flock")
        .args([
            "--nonblock",
            "--exclusive",
            "--conflict-exit-code=200",
            path,
            "true",
        ])
        .status();
    return match status {
        Ok(found) => found.code().unwrap_or(-1),
        Err(_) => -1,
    };
}

/// Runs one captured `runInSlot` case in its disposable directory.
pub async fn run_case(
    id: &str,
    root: &Path,
) -> Value {
    let self_pid: u64 = u64::from(std::process::id());
    let root_text: String = root.to_string_lossy().into_owned();
    let root_str: &str = root_text.as_str();
    let raw: Value = match id {
        "runs command holding claim and gives it back" => {
            let options = options_for(root, 2);
            let watch = |_directory: &str| -> Box<dyn DirectoryWatch> {
                return Box::new(PendingWatch);
            };
            let write = |_text: &str| {};
            let now = || -> u64 { return 0; };
            let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
                watch_directory: &watch,
                write: &write,
                now: &now,
            };
            let seen: Arc<Mutex<Vec<(u64, u64, String)>>> =
                Arc::new(Mutex::new(Vec::new()));
            let notices: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let seen_inner: Arc<Mutex<Vec<(u64, u64, String)>>> = Arc::clone(&seen);
            let root_owned: String = root_text.clone();
            let status: i32 = run_in_slot(&options, &environment, move |slot, _command| {
                let seen_moved = Arc::clone(&seen_inner);
                let root_moved: String = root_owned.clone();
                return async move {
                    let prefix: String = slot_claim_prefix(slot);
                    let owner = live_owner_of(root_moved.as_str(), prefix.as_str())?;
                    if let Some(found) = owner {
                        seen_moved
                            .lock()
                            .expect("seen lock")
                            .push((slot, found.pid, found.path));
                    }
                    return Ok(7);
                };
            })
            .await
            .expect("slot run status");
            let seen_values: Vec<Value> = seen
                .lock()
                .expect("seen lock")
                .iter()
                .map(|(slot, pid, path)| {
                    return array(vec![
                        number(*slot),
                        object(vec![
                            ("pid", string_value(pid.to_string().as_str())),
                            ("path", string_value(path.as_str())),
                        ]),
                    ]);
                })
                .collect();
            let after = live_owner_of(root_str, "slot-1.owner").expect("after lookup");
            let after_text: &str = match after {
                Some(_) => "present",
                None => "none",
            };
            let notice_values: Vec<Value> = notices
                .lock()
                .expect("notices lock")
                .iter()
                .map(|entry| return string_value(entry.as_str()))
                .collect();
            object(vec![
                ("status", number(u64::try_from(status).unwrap_or(0))),
                ("seen", array(seen_values)),
                ("notices", array(notice_values)),
                ("after", string_value(after_text)),
            ])
        }
        "gives slot back when command fails" => {
            let options = options_for(root, 2);
            let watch = |_directory: &str| -> Box<dyn DirectoryWatch> {
                return Box::new(PendingWatch);
            };
            let write = |_text: &str| {};
            let now = || -> u64 { return 0; };
            let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
                watch_directory: &watch,
                write: &write,
                now: &now,
            };
            let failed = run_in_slot(&options, &environment, |_slot, _command| {
                return async move {
                    return Err(GateSlotError::tooling("the command could not start"));
                };
            })
            .await;
            let caught: String = match failed {
                Ok(_) => panic!("expected command failure"),
                Err(error) => String::from(error.message()),
            };
            let after = live_owner_of(root_str, "slot-1.owner").expect("after lookup");
            let after_text: &str = match after {
                Some(_) => "present",
                None => "none",
            };
            object(vec![
                ("caught", string_value(caught.as_str())),
                ("after", string_value(after_text)),
            ])
        }
        "writes one notice naming the holder then runs when freed" => {
            let options = GateSlotOptions {
                slot_count: 1,
                lock_directory: root_text.clone(),
                poll_interval_ms: 1,
                notice_interval_ms: 600_000,
                command: vec![String::from("cmd")],
            };
            let held = take_any_slot(&options).expect("held slot");
            let held_cell: Arc<Mutex<Option<SlotTaken>>> =
                Arc::new(Mutex::new(match held {
                    SlotAttempt::Taken {
                        taken,
                    } => Some(taken),
                    SlotAttempt::Full {
                        holders: _,
                    } => None,
                }));
            let notice_cell: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
            let write_notices: Arc<Mutex<Vec<String>>> = Arc::clone(&notice_cell);
            let write_held: Arc<Mutex<Option<SlotTaken>>> = Arc::clone(&held_cell);
            let write = move |text: &str| {
                write_notices
                    .lock()
                    .expect("notices lock")
                    .push(String::from(text));
                let released = write_held.lock().expect("held lock").take();
                if let Some(mut taken) = released {
                    taken.legacy_lock.release();
                    taken
                        .claim
                        .release()
                        .expect("claim released");
                }
            };
            let watch = |_directory: &str| -> Box<dyn DirectoryWatch> {
                return Box::new(PendingWatch);
            };
            let times: Arc<Mutex<Vec<u64>>> = Arc::new(Mutex::new(vec![0, 1_000]));
            let read_time = || -> u64 {
                let mut values = times.lock().expect("times lock");
                if values.is_empty() {
                    return 1_000;
                }
                return values.remove(0);
            };
            let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
                watch_directory: &watch,
                write: &write,
                now: &read_time,
            };
            let status: i32 = run_in_slot(&options, &environment, |_slot, _command| {
                return async move {
                    return Ok(0);
                };
            })
            .await
            .expect("notice run status");
            let notice_values: Vec<Value> = notice_cell
                .lock()
                .expect("notices lock")
                .iter()
                .map(|entry| return string_value(entry.as_str()))
                .collect();
            object(vec![
                ("status", number(u64::try_from(status).unwrap_or(0))),
                ("notices", array(notice_values)),
            ])
        }
        "holds kernel lock of slot while command runs" => {
            let options = options_for(root, 2);
            let watch = |_directory: &str| -> Box<dyn DirectoryWatch> {
                return Box::new(PendingWatch);
            };
            let write = |_text: &str| {};
            let now = || -> u64 { return 0; };
            let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
                watch_directory: &watch,
                write: &write,
                now: &now,
            };
            let lock_file = root.join("slot-1.lock");
            let lock_text: String = lock_file.to_string_lossy().into_owned();
            let seen: Arc<Mutex<Vec<i32>>> = Arc::new(Mutex::new(Vec::new()));
            let seen_inner: Arc<Mutex<Vec<i32>>> = Arc::clone(&seen);
            let path_moved: String = lock_text.clone();
            let _status: i32 = run_in_slot(&options, &environment, move |_slot, _command| {
                let seen_moved = Arc::clone(&seen_inner);
                let path_inner: String = path_moved.clone();
                return async move {
                    let polled: i32 = legacy_poll_status(path_inner.as_str());
                    seen_moved.lock().expect("seen lock").push(polled);
                    return Ok(0);
                };
            })
            .await
            .expect("legacy lock run status");
            let after: i32 = legacy_poll_status(lock_text.as_str());
            let seen_values: Vec<Value> = seen
                .lock()
                .expect("seen lock")
                .iter()
                .map(|value| return number(u64::try_from(*value).unwrap_or(0)))
                .collect();
            object(vec![
                ("seen", array(seen_values)),
                ("after", number(u64::try_from(after).unwrap_or(0))),
            ])
        }
        other => panic!("unknown run fixture case {other}"),
    };
    let pid_text: String = self_pid.to_string();
    return gate_slot_normalize::normalize(&raw, root_str, pid_text.as_str());
}
