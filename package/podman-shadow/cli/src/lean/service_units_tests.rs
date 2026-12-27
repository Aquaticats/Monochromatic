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
    assert!(MEMORY_MAXIMUM_BYTES > 4 * MEASURED_PEAK_MEMORY_BYTES);
    assert!(TASKS_MAXIMUM > 4 * MEASURED_PEAK_TASKS);
    assert!(PROCESSOR_QUOTA_PERCENT >= 100);
}

#[test]
fn the_service_keeps_the_old_unit_s_limits_and_its_pause_process_on_a_stop() {
    assert_eq!(KILL_MODE, "process");
    assert_eq!(DISK_WEIGHT, 5);
    assert_eq!(NICE_LEVEL, 15);
}
