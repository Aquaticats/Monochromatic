//! Recording console and machine report sinks shared with production closures.

use std::cell::RefCell;
use std::rc::Rc;

use git_policy_cli_container_tests::remote_verdict_console::RemoteGateConsole;

/// Captured standard output and error lines of one gate call.
#[derive(Default)]
pub struct RecordingConsole {
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
    pub clock: i64,
}

impl RecordingConsole {
    /// Build a console with a fixed clock and empty streams.
    pub fn new(clock: i64) -> Self {
        return Self {
            stdout: Vec::new(),
            stderr: Vec::new(),
            clock,
        };
    }
}

impl RemoteGateConsole for RecordingConsole {
    fn stdout_line(&mut self, line: &str) {
        self.stdout.push(line.to_owned());
    }

    fn stderr_line(&mut self, line: &str) {
        self.stderr.push(line.to_owned());
    }

    fn now_milliseconds(&mut self) -> i64 {
        return self.clock;
    }
}

/// Captured production machine report lines and stream text.
#[derive(Default)]
pub struct CapturedOutput {
    pub report: Rc<RefCell<String>>,
    pub write: Rc<RefCell<String>>,
}

impl CapturedOutput {
    /// Build two shared sinks.
    pub fn new() -> Self {
        return Self {
            report: Rc::new(RefCell::new(String::new())),
            write: Rc::new(RefCell::new(String::new())),
        };
    }

    /// Build the line callback production operations write their report to.
    pub fn report_closure(&self) -> Box<dyn FnMut(&str)> {
        let target = Rc::clone(&self.report);
        return Box::new(move |line: &str| {
            let mut text = target.borrow_mut();
            text.push_str(line);
            text.push('\n');
        });
    }

    /// Build the stream callback production operations write guest output to.
    pub fn write_closure(&self) -> Box<dyn FnMut(&str)> {
        let target = Rc::clone(&self.write);
        return Box::new(move |text: &str| {
            let mut output = target.borrow_mut();
            output.push_str(text);
        });
    }

    /// Read both captured texts.
    pub fn text(&self) -> (String, String) {
        return (
            self.write.borrow().clone(),
            self.report.borrow().clone(),
        );
    }
}
