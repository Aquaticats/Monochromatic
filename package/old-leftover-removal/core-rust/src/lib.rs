//! What a program that removes old leftovers needs,
//! shared by `cargo-shadow` and `podman-leftover-cleanup`.

/// The clock a pass judges ages by.
pub mod clock;
/// What the clock record's name answers.
pub mod clock_record;
/// The bound a pass ends on.
pub mod deadline;
/// The free room of a drive,
/// its bound,
/// and sizes.
pub mod free_room;
/// The process table and a process's status.
pub mod process_table;
/// Opening and reading a small record.
pub mod small_files;
/// Timestamps as text and as milliseconds.
pub mod time_stamps;
