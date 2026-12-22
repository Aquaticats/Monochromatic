//! One shared standard-output writer for step claims and lifecycle lines.

use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use std::cell::RefCell;
use std::io::Write;

/// A writer shared by immutable references for one run.
pub struct CheckGuestDoctorStdout<'writer, Writer: Write> {
    /// The caller's writer behind a run-time checked mutable borrow.
    inner: RefCell<&'writer mut Writer>,
}

impl<'writer, Writer: Write> CheckGuestDoctorStdout<'writer, Writer> {
    /// Wrap one mutable writer in the shared record.
    pub fn new(inner: &'writer mut Writer) -> CheckGuestDoctorStdout<'writer, Writer> {
        return CheckGuestDoctorStdout {
            inner: RefCell::new(inner),
        };
    }

    /// Write one complete text to the shared stream.
    pub fn write_text(&self, text: &str) -> Result<(), GuestScriptRefusal> {
        let mut borrowed = self.inner.borrow_mut();
        return borrowed
            .write_all(text.as_bytes())
            .map_err(|error| return GuestScriptRefusal::plain(error.to_string()));
    }
}
