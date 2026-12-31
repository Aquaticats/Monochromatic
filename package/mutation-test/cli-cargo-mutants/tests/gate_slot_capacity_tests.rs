//! What:
//!  Controls the slot cap under concurrent gates and holder naming for a live peer.
//! Why:
//!  The limiter must run every command and never exceed its slot count,
//!  and a peer holding both claim and legacy lock must be named as that process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const statuses = await Promise.all([1, 2, 3, 4, 5].map((index) => runInSlot({ options, runCommand })));
//! ```

use monochromatic_empty_home as _;

#[path = "gate_slot_support/gate_slot_old_holder.rs"]
mod gate_slot_old_holder;
#[path = "gate_slot_support/gate_slot_pending_watch.rs"]
mod gate_slot_pending_watch;
#[path = "gate_slot_support/gate_slot_tree.rs"]
mod gate_slot_tree;

use crate::gate_slot_pending_watch::PendingWatch;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_arguments::GateSlotOptions;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_claims::{
    ClaimOutcome,
    take_claim,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_directory_watch::DirectoryWatch;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_errors::GateSlotError;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_run::{
    GateSlotEnvironment,
    run_in_slot,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_taking::{
    SlotAttempt,
    SlotHolder,
    take_any_slot,
};
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};
use std::sync::{
    Arc,
    Mutex,
};
use tempfile::TempDir;
use tokio::time::{
    Duration,
    sleep,
};

/// Runs one gate index and records its concurrency.
async fn run_one(
    index: i32,
    options: &GateSlotOptions,
    environment: &GateSlotEnvironment<'_>,
    running: Arc<AtomicUsize>,
    peak: Arc<AtomicUsize>,
    finished: Arc<Mutex<Vec<i32>>>,
) -> Result<i32, GateSlotError> {
    return run_in_slot(options, environment, move |_slot, _command| {
        let running_moved = Arc::clone(&running);
        let peak_moved = Arc::clone(&peak);
        let finished_moved = Arc::clone(&finished);
        return async move {
            let current: usize = running_moved.fetch_add(1, Ordering::SeqCst) + 1;
            peak_moved.fetch_max(current, Ordering::SeqCst);
            sleep(Duration::from_millis(150)).await;
            running_moved.fetch_sub(1, Ordering::SeqCst);
            finished_moved.lock().expect("finished lock").push(index);
            return Ok(index);
        };
    })
    .await;
}

/// Five concurrent gates share two slots and all complete.
#[tokio::test]
async fn never_runs_more_commands_than_slots() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-cap-");
    let options = GateSlotOptions {
        slot_count: 2,
        lock_directory: temp.path().to_string_lossy().into_owned(),
        poll_interval_ms: 100,
        notice_interval_ms: 600_000,
        command: vec![String::from("cmd")],
    };
    let watch = |_directory: &str| -> Box<dyn DirectoryWatch> {
        return Box::new(PendingWatch);
    };
    let write = |_text: &str| {};
    let now = || -> u64 {
        return 0;
    };
    let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
        watch_directory: &watch,
        write: &write,
        now: &now,
    };
    let running: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let peak: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let finished: Arc<Mutex<Vec<i32>>> = Arc::new(Mutex::new(Vec::new()));
    let results = tokio::join!(
        run_one(
            1,
            &options,
            &environment,
            Arc::clone(&running),
            Arc::clone(&peak),
            Arc::clone(&finished)
        ),
        run_one(
            2,
            &options,
            &environment,
            Arc::clone(&running),
            Arc::clone(&peak),
            Arc::clone(&finished)
        ),
        run_one(
            3,
            &options,
            &environment,
            Arc::clone(&running),
            Arc::clone(&peak),
            Arc::clone(&finished)
        ),
        run_one(
            4,
            &options,
            &environment,
            Arc::clone(&running),
            Arc::clone(&peak),
            Arc::clone(&finished)
        ),
        run_one(
            5,
            &options,
            &environment,
            Arc::clone(&running),
            Arc::clone(&peak),
            Arc::clone(&finished)
        )
    );
    let mut statuses: Vec<i32> = Vec::new();
    for result in [results.0, results.1, results.2, results.3, results.4] {
        statuses.push(result.expect("concurrent gate status"));
    }
    statuses.sort_unstable();
    assert_eq!(statuses, vec![1, 2, 3, 4, 5]);
    assert!(
        peak.load(Ordering::SeqCst) <= 2,
        "peak stays within the slot count"
    );
    assert_eq!(finished.lock().expect("finished lock").len(), 5);
}

/// A peer holding a claim and the slot's legacy lock is named as its process.
#[test]
fn names_peer_holding_claim_and_legacy_lock() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-peer-");
    let root_text: String = temp.path().to_string_lossy().into_owned();
    let options = GateSlotOptions {
        slot_count: 1,
        lock_directory: root_text.clone(),
        poll_interval_ms: 600_000,
        notice_interval_ms: 600_000,
        command: vec![String::from("cmd")],
    };
    let held = take_claim(root_text.as_str(), "slot-1.owner").expect("claim taken");
    let claim = match held {
        ClaimOutcome::Held {
            claim,
        } => claim,
        ClaimOutcome::Busy {
            owner: _,
        } => panic!("expected this process to hold the claim"),
    };
    let lock_path = temp.path().join("slot-1.lock");
    let holder = gate_slot_old_holder::start_old_holder(lock_path.as_path());
    let attempt = take_any_slot(&options).expect("slot attempt");
    match attempt {
        SlotAttempt::Full {
            holders,
        } => {
            assert_eq!(holders.len(), 1);
            match holders[0] {
                SlotHolder::Process {
                    holder: process,
                } => {
                    assert_eq!(process.slot, 1);
                    assert_eq!(process.pid, u64::from(std::process::id()));
                }
                SlotHolder::EarlierRelease {
                    holder: _,
                } => panic!("peer claim must be named as its process"),
            }
        }
        SlotAttempt::Taken {
            taken: _,
        } => panic!("expected full slot"),
    }
    claim.release().expect("claim released");
    drop(holder);
}
