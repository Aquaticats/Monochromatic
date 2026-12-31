//! What:
//!  Controls that each waiting look closes its directory watch before the next.
//! Why:
//!  A long wait must keep one watch open at most and release every watch it opened.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(mostOpen).toBe(1); expect(open).toBe(0);
//! ```

use monochromatic_empty_home as _;

#[path = "gate_slot_support/gate_slot_counting_watch.rs"]
mod gate_slot_counting_watch;
#[path = "gate_slot_support/gate_slot_tree.rs"]
mod gate_slot_tree;

use crate::gate_slot_counting_watch::WatchState;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_arguments::GateSlotOptions;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_run::{
    GateSlotEnvironment,
    run_in_slot,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_taking::{
    SlotAttempt,
    SlotTaken,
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

/// Takes a slot and returns its held value.
fn take_held(options: &GateSlotOptions) -> SlotTaken {
    let attempt = take_any_slot(options).expect("slot attempt");
    return match attempt {
        SlotAttempt::Taken {
            taken,
        } => taken,
        SlotAttempt::Full {
            holders: _,
        } => panic!("expected a free slot"),
    };
}

/// Releases a held slot's lock and claim.
fn release_held(taken: &mut SlotTaken) {
    taken.legacy_lock.release();
    taken.claim.release().expect("claim released");
}

/// Each look closes its watch before the next,
/// keeping one watch open at most.
#[tokio::test]
async fn keeps_at_most_one_watch_open() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-watches-");
    let options = GateSlotOptions {
        slot_count: 1,
        lock_directory: temp.path().to_string_lossy().into_owned(),
        poll_interval_ms: 50,
        notice_interval_ms: 50,
        command: vec![String::from("cmd")],
    };
    let held = take_held(&options);
    let held_cell: Arc<Mutex<Option<SlotTaken>>> = Arc::new(Mutex::new(Some(held)));
    let state: Arc<Mutex<WatchState>> = Arc::new(Mutex::new(WatchState {
        open: 0,
        most_open: 0,
        looks: 0,
    }));
    let state_factory: Arc<Mutex<WatchState>> = Arc::clone(&state);
    let factory = gate_slot_counting_watch::counting_factory(state_factory);
    let notice_held: Arc<Mutex<Option<SlotTaken>>> = Arc::clone(&held_cell);
    let count: Arc<AtomicUsize> = Arc::new(AtomicUsize::new(0));
    let write_count: Arc<AtomicUsize> = Arc::clone(&count);
    let write = move |_text: &str| {
        let current: usize = write_count.fetch_add(1, Ordering::SeqCst) + 1;
        if current == 4 {
            let released = notice_held.lock().expect("held lock").take();
            if let Some(mut taken) = released {
                release_held(&mut taken);
            }
        }
    };
    let clock: Arc<Mutex<u64>> = Arc::new(Mutex::new(0));
    let clock_read: Arc<Mutex<u64>> = Arc::clone(&clock);
    let read_time = move || -> u64 {
        let mut value = clock_read.lock().expect("clock lock");
        let current: u64 = *value;
        *value = current.saturating_add(50);
        return current;
    };
    let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
        watch_directory: &factory,
        write: &write,
        now: &read_time,
    };
    let status = run_in_slot(&options, &environment, |_slot, _command| {
        return async move {
            return Ok(0);
        };
    })
    .await
    .expect("watch count run status");
    assert_eq!(status, 0);
    let watched = state.lock().expect("watch state lock");
    assert!(watched.looks > 3, "the wait looked again");
    assert_eq!(watched.most_open, 1, "only one watch is open at once");
    assert_eq!(watched.open, 0, "all watches were closed");
}
