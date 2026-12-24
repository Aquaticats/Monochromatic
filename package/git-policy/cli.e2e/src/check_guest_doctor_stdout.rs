//! One shared standard-output writer for step claims and lifecycle lines.

/// Import the typed refusal a failed write is reported as.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `write_text` wraps an operating-system write error in this type as a plain error,
///     so a closed stream refuses the same way the other driver calls do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error('write failed: Broken pipe (os error 32)');
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
/// Import the run-time checked mutable cell the writer sits in.
/// What:
///     `RefCell` lets a value be borrowed mutably through a shared reference,
///     checking the borrow at run time instead of compile time (its sync sibling is `Mutex`).
/// Why:
///     Several `&self` callers (the reporter and the arm and destroy steps) write to one stream,
///     so the stream must be borrowable mutably through a shared reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let inner: Writer;
/// ```
use std::cell::RefCell;
/// Import the shared output trait the wrapped writer is bound by.
/// What:
///     `Write` is the standard library trait a byte sink implements (`write_all`,
/// `flush`);
///     `stdout` and `stderr` are its usual implementations,
///     and `Vec<u8>` in tests is another.
/// Why:
///     The shared stdout record is generic over its writer so tests read back what a run would print.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Write { writeAll(bytes: Uint8Array): void }
/// ```
use std::io::Write;

/// A writer shared by immutable references for one run.
pub struct CheckGuestDoctorStdout<'writer, Writer: Write> {
    /// The caller's writer behind a run-time checked mutable borrow.
    inner: RefCell<&'writer mut Writer>,
}

/// What:
///     `impl<'writer, Writer: Write> CheckGuestDoctorStdout<'writer, Writer>` gives the shared stdout record its two
///     methods:
///     `new` wraps one mutable writer and `write_text` writes one whole text to it and answers a plain refusal
///     when the write fails.
/// Why:
///     Both methods take a shared reference so one writer can be held by several parts of the run at once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class CheckGuestDoctorStdout { constructor(inner: Writer) {} writeText(text: string): void {} }
/// ```
impl<'writer, Writer: Write> CheckGuestDoctorStdout<'writer, Writer> {
    /// Wrap one mutable writer in the shared record.
    pub fn new(inner: &'writer mut Writer) -> CheckGuestDoctorStdout<'writer, Writer> {
        return CheckGuestDoctorStdout {
            inner: RefCell::new(inner),
        };
    }

    /// Write one complete text to the shared stream.
    pub fn write_text(
        &self,
        text: &str,
    ) -> Result<(), GuestScriptRefusal> {
        let mut borrowed = self.inner.borrow_mut();
        return borrowed
            .write_all(text.as_bytes())
            .map_err(|error| return GuestScriptRefusal::plain(error.to_string()));
    }
}
