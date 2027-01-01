//! What:
//! Tests of the measured limits the automatic service carries,
//! beside the values the old installed unit had.
//! Why:
//! A pass must stay within the memory,
//! tasks and processor room the measurements chose,
//! and the unit must keep the pause process alive when it is stopped.

/// Import the limits under test.
use crate::lean::service_units::{
    DISK_WEIGHT,
    KILL_MODE,
    MEASURED_PEAK_MEMORY_BYTES,
    MEASURED_PEAK_TASKS,
    MEMORY_MAXIMUM_BYTES,
    NICE_LEVEL,
    PROCESSOR_QUOTA_PERCENT,
    TASKS_MAXIMUM,
};

#[test]
fn every_limit_leaves_room_above_the_measured_peak() {
    let memory: u64 = std::hint::black_box(MEMORY_MAXIMUM_BYTES);
    let peak_memory: u64 = std::hint::black_box(MEASURED_PEAK_MEMORY_BYTES);
    let tasks: u64 = std::hint::black_box(TASKS_MAXIMUM);
    let peak_tasks: u64 = std::hint::black_box(MEASURED_PEAK_TASKS);
    let quota: u64 = std::hint::black_box(PROCESSOR_QUOTA_PERCENT);
    assert!(memory > 4 * peak_memory);
    assert!(tasks > 4 * peak_tasks);
    assert!(quota >= 100);
}

#[test]
fn the_service_keeps_the_old_unit_s_limits_and_its_pause_process_on_a_stop() {
    assert_eq!(std::hint::black_box(KILL_MODE), "process");
    assert_eq!(std::hint::black_box(DISK_WEIGHT), 5);
    assert_eq!(std::hint::black_box(NICE_LEVEL), 15);
}
