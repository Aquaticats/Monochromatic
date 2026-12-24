//! What:
//!  A shared standard-output writer that step methods and the lifecycle reporter can both write through.
//! Why:
//!  The arm step prints its success line during work,
//!  while the shared whole-run reporter prints the keep line beside the same stream,
//!  and Rust allows only one mutable borrow of a writer at a time.
//!  Interior mutability keeps one ordered stream while the shared lifecycle holds both references.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.stdout.write('...');
//! ```

/// Import `RefCell` for the one mutable borrow shared across calls.
/// What:
///     `RefCell` checks the borrow at run time and gives interior mutability;
///     the sibling `Cell` cannot hold a `&mut` writer.
/// Why:
///     Both the steps and the reporter hold a shared reference to the writer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stdout = process.stdout;
/// ```
use std::cell::RefCell;

/// Import the standard `Write` trait and `write_all` method.
/// What:
///     `Write::write_all` writes every byte of a line;
///     the sibling `print!` always targets the process's own stdout and has no error return.
/// Why:
///     The writer must be injectable for tests and report write failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stdout.write(text);
/// ```
use std::io::Write;

/// Import the shared refusal type used by every step.
/// What:
///     `GuestScriptRefusal::plain` carries a plain error sentence;
///     the sibling `guest_driver` carries the GuestDriverError class name.
/// Why:
///     A failed stream write is reported as a plain error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(error.message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///  One standard-output writer shared by immutable references.
///  `inner` holds the single mutable borrow of the caller's writer;
///  the lifetime ties the share to the writer passed to the run.
/// Why:
///  Steps and the reporter need the same ordered stream in one run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let stdout = process.stdout;
/// ```
pub struct CheckGuestSnapshotScheduleStdout<'writer, Writer: Write> {
    /// The caller's writer behind a run-time checked mutable borrow.
    inner: RefCell<&'writer mut Writer>,
}

/// What:
///  This `impl` block attaches the constructor and the one write method to `CheckGuestSnapshotScheduleStdout`,
///  the type that lets steps and the reporter share one stdout.
/// Why:
///  The struct on its own only holds the cell;
///  these two methods are how a run builds it and how every later line reaches the stream.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckGuestSnapshotScheduleStdout {
///   constructor(inner: RefCell<Writer>) { ... }
///   writeText(text: string): void { ... }
/// }
/// ```
impl<'writer, Writer: Write> CheckGuestSnapshotScheduleStdout<'writer, Writer> {
    /// What:
    ///  Wrap one mutable writer in the shared standard-output record.
    ///  `writer` is borrowed mutably for the record's lifetime.
    /// Why:
    ///  The run function owns one stdout and hands it to steps and reporter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const shared = { writer };
    /// ```
    pub fn new(inner: &'writer mut Writer) -> CheckGuestSnapshotScheduleStdout<'writer, Writer> {
        // What: Store the mutable borrow in the interior mutability cell.
        // Why: Each later write borrows it for that call alone.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { inner };
        // ```
        return CheckGuestSnapshotScheduleStdout {
            inner: RefCell::new(inner),
        };
    }

    /// What:
    ///  Write one complete text to standard output.
    ///  `text` is borrowed for the call and the result reports a write failure.
    /// Why:
    ///  The guard that prints a claim or keep line must not hide a broken stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.stdout.write(text);
    /// ```
    pub fn write_text(
        &self,
        text: &str,
    ) -> Result<(), GuestScriptRefusal> {
        // What: Borrow the writer mutably for this write and write every byte.
        // Why: A partial write would corrupt the driver's single-line messages.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // writer.write(Buffer.from(text, 'utf8'));
        // ```
        let mut borrowed = self.inner.borrow_mut();
        return borrowed
            .write_all(text.as_bytes())
            .map_err(|error| return GuestScriptRefusal::plain(error.to_string()));
    }
}
