//! What:
//! Test-only counters of the reads and starts one run of the toolchain code makes.
//! Why:
//! A control of an idle install counts what it read and started instead of timing it,
//! and the counts belong to the test thread that armed them so tests in one binary never see each other's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-calls-a-run-makes.ts
//! type ReadCounts = { processTables: number; folderEntries: number; managerRecords: number; locks: number }
//! export function resetReadCounts(): void
//! export function readCounts(): ReadCounts
//! ```

/// What:
/// One run's counts of the reads a control measures.
/// Why:
/// An idle install's known need is one folder record read,
/// one manager record read,
/// one lock read and no process table read,
/// and a growth control compares the counts as more folders and processes stand.
#[cfg(test)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub(in crate::toolchain) struct ReadCounts {
    /// Whole process-table scans read.
    pub(in crate::toolchain) process_tables: usize,
    /// Folder record entry files read.
    pub(in crate::toolchain) folder_entries: usize,
    /// Manager install record files read.
    pub(in crate::toolchain) manager_records: usize,
    /// Known lock files read.
    pub(in crate::toolchain) locks: usize,
}

#[cfg(test)]
std::thread_local! {
    /// The counts this test thread made since its last reset.
    static THE_COUNTS: std::cell::RefCell<ReadCounts> =
        const { std::cell::RefCell::new(ReadCounts {
            process_tables: 0,
            folder_entries: 0,
            manager_records: 0,
            locks: 0,
        }) };
}

/// What:
/// Puts this test thread's counts back to zero.
/// Why:
/// A control counts only the run it is about to make.
#[cfg(test)]
pub(in crate::toolchain) fn reset_read_counts() {
    THE_COUNTS.with(|counts| {
        *counts.borrow_mut() = ReadCounts::default();
    });
}

/// What:
/// This test thread's counts now.
/// Why:
/// A control asserts the counts after one run.
#[cfg(test)]
pub(in crate::toolchain) fn read_counts() -> ReadCounts {
    return THE_COUNTS.with(|counts| return *counts.borrow());
}

/// What:
/// Adds one whole process-table scan to this test thread's counts.
/// Why:
/// A control proves an idle install reads no process table.
#[cfg(test)]
pub(in crate::toolchain) fn one_process_table_read() {
    THE_COUNTS.with(|counts| {
        counts.borrow_mut().process_tables += 1;
    });
}

/// What:
/// Adds one folder record entry file read to this test thread's counts.
/// Why:
/// A control proves the folder record is read once,
/// not once per question.
#[cfg(test)]
pub(in crate::toolchain) fn one_folder_entry_read() {
    THE_COUNTS.with(|counts| {
        counts.borrow_mut().folder_entries += 1;
    });
}

/// What:
/// Adds one manager install record read to this test thread's counts.
/// Why:
/// A control proves a manager install record is read once,
/// not twice.
#[cfg(test)]
pub(in crate::toolchain) fn one_manager_record_read() {
    THE_COUNTS.with(|counts| {
        counts.borrow_mut().manager_records += 1;
    });
}

/// What:
/// Adds one known lock read to this test thread's counts.
/// Why:
/// A control proves each other folder's lock is read once.
#[cfg(test)]
pub(in crate::toolchain) fn one_lock_read() {
    THE_COUNTS.with(|counts| {
        counts.borrow_mut().locks += 1;
    });
}
