//! What:
//! The process-table scan shared by every verification directory of one run-record pass.
//! Why:
//! A pass with nothing due looks at no process,
//! and one pass with something due scans the process table once,
//! at the first deletion that needs the proof.

/// The borrowed path type the scan roots are named by.
use std::path::Path;

/// The process table the scan reads.
use crate::lean_guard::GuardEnvironment;
/// The run's deadline.
use crate::lean_identity::Deadline;
/// The scan of the processes and the answer a scan the deadline stopped gives.
use crate::lean_proc_scan::{
    ScanReport,
    UnreadTable,
    scan_processes,
};

/// What:
/// `pub struct RecordScan` is the process table scan shared by every verification directory of one pass.
/// Why:
/// A pass with nothing due looks at no process,
/// and one pass with something due scans the process table once,
/// at the first deletion that needs the proof.
pub struct RecordScan<'a> {
    /// The verification directories whose records this scan proves unused.
    roots: Vec<&'a Path>,
    /// The process table to read.
    environment: &'a GuardEnvironment,
    /// The run's deadline.
    deadline: &'a Deadline,
    /// The answer once asked:
    /// nothing before the first due deletion.
    result: Option<Option<Result<ScanReport, UnreadTable>>>,
}

/// The scan shared by one pass over verification directories.
impl<'a> RecordScan<'a> {
    /// What:
    /// `pub fn new(roots, environment, deadline) -> RecordScan` makes a scan that has not looked at any process yet.
    /// Why:
    /// The records due decide whether any process is read.
    pub fn new(
        roots: Vec<&'a Path>,
        environment: &'a GuardEnvironment,
        deadline: &'a Deadline,
    ) -> RecordScan<'a> {
        return RecordScan {
            roots,
            environment,
            deadline,
            result: None,
        };
    }

    /// What:
    /// `pub fn looked(&self) -> bool` says whether any process has been looked at.
    /// Why:
    /// A control shows that a pass with nothing due looks at no process.
    pub fn looked(&self) -> bool {
        return self.result.is_some();
    }

    /// What:
    /// `pub fn proof(&mut self) -> &Option<Result<ScanReport, UnreadTable>>` scans once and answers that same reading on every later ask.
    /// Why:
    /// Every due record of the pass rests on one fresh scan done at the first deletion.
    pub fn proof(&mut self) -> &Option<Result<ScanReport, UnreadTable>> {
        if self.result.is_none() {
            self.result = Some(scan_processes(
                &self.environment.proc_root,
                &self.roots,
                &[],
                self.environment.own_pid,
                self.deadline,
            ));
        }
        return self.result.as_ref().expect("the scan was just asked");
    }
}
