//! What:
//!  Controls the gate waiting loop,
//!  notices,
//!  watch lifetime and fallback wake-up.
//! Why:
//!  A full gate must not spin,
//!  must name the holders and must wake when a slot or its holder ends.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const status = await runInSlot({ options, runCommand, watchDirectory, write, now });
//! ```

use monochromatic_empty_home as _;

#[path = "gate_slot_support/gate_slot_live_process.rs"]
mod gate_slot_live_process;
#[path = "gate_slot_support/gate_slot_pending_watch.rs"]
mod gate_slot_pending_watch;
#[path = "gate_slot_support/gate_slot_tree.rs"]
mod gate_slot_tree;

use crate::gate_slot_pending_watch::PendingWatch;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_arguments::GateSlotOptions;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_claim_files::list_generations;
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_directory_watch::{
    DirectoryWatch,
    watch_directory_changes,
};
use monochromatic_mutation_test_cli_cargo_mutants::gate_slot_run::{
    GateSlotEnvironment,
    run_in_slot,
    system_time_milliseconds,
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
use tokio::time::{
    Duration,
    sleep,
    timeout,
};

/// Builds options for one disposable slot directory.
fn options_for(
    root: &TempDir,
    slot_count: u64,
) -> GateSlotOptions {
    return GateSlotOptions {
        slot_count,
        lock_directory: root.path().to_string_lossy().into_owned(),
        poll_interval_ms: 600_000,
        notice_interval_ms: 600_000,
        command: vec![String::from("cmd")],
    };
}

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

/// A full wait writes one notice and wakes when a slot is released.
#[tokio::test]
async fn waits_for_full_slots_and_wakes_on_directory_change() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-wake-");
    let options = options_for(&temp, 2);
    let mut one = take_held(&options);
    let mut two = take_held(&options);
    let notices: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let notice_sink: Arc<Mutex<Vec<String>>> = Arc::clone(&notices);
    let started: Arc<Mutex<Vec<u64>>> = Arc::new(Mutex::new(Vec::new()));
    let started_sink: Arc<Mutex<Vec<u64>>> = Arc::clone(&started);
    let watch: &dyn Fn(&str) -> Box<dyn DirectoryWatch> = &watch_directory_changes;
    let write = move |text: &str| {
        notice_sink
            .lock()
            .expect("notices lock")
            .push(String::from(text));
    };
    let now: &dyn Fn() -> u64 = &system_time_milliseconds;
    let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
        watch_directory: watch,
        write: &write,
        now,
    };
    let waiting = run_in_slot(&options, &environment, move |slot, _command| {
        let started_moved = Arc::clone(&started_sink);
        return async move {
            started_moved.lock().expect("started lock").push(slot);
            return Ok(0);
        };
    });
    tokio::pin!(waiting);
    tokio::select! {
        _ = &mut waiting => panic!("slot run finished while every slot was held"),
        _ = sleep(Duration::from_millis(1_400)) => {}
    }
    assert!(started.lock().expect("started lock").is_empty());
    {
        let written = notices.lock().expect("notices lock");
        assert_eq!(written.len(), 1, "one first notice after the grace");
        assert!(written[0].contains("waiting for a free slot"));
        assert!(written[0].contains("slot 1"));
        assert!(written[0].contains("slot 2"));
        assert!(written[0].contains(format!("process {}", std::process::id()).as_str()));
    }
    release_held(&mut two);
    let status = timeout(Duration::from_secs(5), waiting)
        .await
        .expect("gate wakes promptly on release")
        .expect("slot run status");
    assert_eq!(status, 0);
    assert_eq!(started.lock().expect("started lock").as_slice(), &[2]);
    release_held(&mut one);
}

/// A long wait polls in a loop and takes the slot once the holder is gone.
#[tokio::test]
async fn stops_after_many_polls_in_one_loop() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-loop-");
    let options = GateSlotOptions {
        slot_count: 1,
        lock_directory: temp.path().to_string_lossy().into_owned(),
        poll_interval_ms: 1,
        notice_interval_ms: 600_000,
        command: vec![String::from("cmd")],
    };
    let held = take_held(&options);
    let held_cell: Arc<Mutex<Option<SlotTaken>>> = Arc::new(Mutex::new(Some(held)));
    let looks = Arc::new(AtomicUsize::new(0));
    let looks_clock: Arc<AtomicUsize> = Arc::clone(&looks);
    let held_clock: Arc<Mutex<Option<SlotTaken>>> = Arc::clone(&held_cell);
    let read_time = move || -> u64 {
        let count: usize = looks_clock.fetch_add(1, Ordering::SeqCst) + 1;
        if count == 10 {
            let released = held_clock.lock().expect("held lock").take();
            if let Some(mut taken) = released {
                release_held(&mut taken);
            }
        }
        return u64::try_from(count).unwrap_or(u64::MAX);
    };
    let watch = |_directory: &str| -> Box<dyn DirectoryWatch> {
        return Box::new(PendingWatch);
    };
    let write = |_text: &str| {};
    let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
        watch_directory: &watch,
        write: &write,
        now: &read_time,
    };
    let status = run_in_slot(&options, &environment, |_slot, _command| {
        return async move {
            return Ok(0);
        };
    })
    .await
    .expect("loop run status");
    assert_eq!(status, 0);
    assert!(
        looks.load(Ordering::SeqCst) >= 10,
        "the wait polled many times"
    );
}

/// Notices start with the waiting text and repeat with the elapsed seconds.
#[tokio::test]
async fn writes_first_and_repeated_notices() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-notices-");
    let options = GateSlotOptions {
        slot_count: 1,
        lock_directory: temp.path().to_string_lossy().into_owned(),
        poll_interval_ms: 1,
        notice_interval_ms: 100,
        command: vec![String::from("cmd")],
    };
    let held = take_held(&options);
    let held_cell: Arc<Mutex<Option<SlotTaken>>> = Arc::new(Mutex::new(Some(held)));
    let notices: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let notice_sink: Arc<Mutex<Vec<String>>> = Arc::clone(&notices);
    let notice_held: Arc<Mutex<Option<SlotTaken>>> = Arc::clone(&held_cell);
    let write = move |text: &str| {
        let mut written = notice_sink.lock().expect("notices lock");
        written.push(String::from(text));
        if written.len() == 2 {
            drop(written);
            let released = notice_held.lock().expect("held lock").take();
            if let Some(mut taken) = released {
                release_held(&mut taken);
            }
        }
    };
    let times: Arc<Mutex<Vec<u64>>> = Arc::new(Mutex::new(vec![0, 1_000, 1_100]));
    let read_time = move || -> u64 {
        let mut values = times.lock().expect("times lock");
        if values.is_empty() {
            return 1_100;
        }
        return values.remove(0);
    };
    let watch = |_directory: &str| -> Box<dyn DirectoryWatch> {
        return Box::new(PendingWatch);
    };
    let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
        watch_directory: &watch,
        write: &write,
        now: &read_time,
    };
    let status = run_in_slot(&options, &environment, |_slot, _command| {
        return async move {
            return Ok(0);
        };
    })
    .await
    .expect("notice run status");
    assert_eq!(status, 0);
    let written = notices.lock().expect("notices lock");
    assert_eq!(written.len(), 2);
    assert!(written[0].contains("waiting for a free slot"));
    assert!(written[1].contains("still waiting"));
    assert!(written[1].contains("after 1 seconds"));
}

/// A killed holder makes no event,
/// so the fallback poll frees its slot.
#[tokio::test]
async fn wakes_within_fallback_when_holder_killed() {
    let temp: TempDir = gate_slot_tree::disposable_tree("gate-slot-killed-wake-");
    let options = GateSlotOptions {
        slot_count: 1,
        lock_directory: temp.path().to_string_lossy().into_owned(),
        poll_interval_ms: 200,
        notice_interval_ms: 600_000,
        command: vec![String::from("cmd")],
    };
    let mut process = gate_slot_live_process::LiveProcess::start();
    gate_slot_live_process::plant_live_claim(temp.path(), "slot-1.owner", 1, process.pid);
    let started: Arc<Mutex<Vec<u64>>> = Arc::new(Mutex::new(Vec::new()));
    let started_sink: Arc<Mutex<Vec<u64>>> = Arc::clone(&started);
    let watch: &dyn Fn(&str) -> Box<dyn DirectoryWatch> = &watch_directory_changes;
    let write = |_text: &str| {};
    let now: &dyn Fn() -> u64 = &system_time_milliseconds;
    let environment: GateSlotEnvironment<'_> = GateSlotEnvironment {
        watch_directory: watch,
        write: &write,
        now,
    };
    let waiting = run_in_slot(&options, &environment, move |slot, _command| {
        let started_moved = Arc::clone(&started_sink);
        return async move {
            started_moved.lock().expect("started lock").push(slot);
            return Ok(0);
        };
    });
    tokio::pin!(waiting);
    tokio::select! {
        _ = &mut waiting => panic!("slot run finished while holder was alive"),
        _ = sleep(Duration::from_millis(100)) => {}
    }
    assert!(started.lock().expect("started lock").is_empty());
    process.kill();
    let status = timeout(Duration::from_secs(5), waiting)
        .await
        .expect("fallback poll wakes the gate")
        .expect("killed wake status");
    assert_eq!(status, 0);
    assert_eq!(started.lock().expect("started lock").as_slice(), &[1]);
    let generations: Vec<u64> = list_generations(options.lock_directory.as_str(), "slot-1.owner")
        .expect("generations listed");
    assert_eq!(generations, vec![2]);
}
