//! What:
//!  Scripted native formatter and check-command stand-ins.
//! Why:
//!  No captured case runs real `rustfmt` or `/bin/sh`;
//!  the stand-ins answer captured statuses and record the formatter call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scripted rustfmt and check runners
//! ```

/// Import the check runner contract.
use git_policy_cli_container_tests::source_move_apply_check::CheckRunner;
/// Import the formatter contract and request.
use git_policy_cli_container_tests::source_move_apply_format::{
    FormatRequest,
    RustFormatter,
};
/// Import the process failure record.
use git_policy_cli_container_tests::source_move_apply_process_error::ProcessFailure;
/// Import JSON values for captured answer scripts.
use serde_json::Value;
/// Import filesystem helpers for formatter rewrites.
use std::fs;
/// Import borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

use super::source_move_apply_recorded_calls::RecordedCall;

/// Rewrite `use  b;` into `use b;` in each selected file,
/// as the capture stand-in does.
fn rewrite_selected_files(request: &FormatRequest) {
    for relative in &request.files {
        let full: PathBuf = request.crate_root.join(relative.as_str());
        let before: String =
            fs::read_to_string(full.as_path()).expect("formatted file is readable");
        let after: String = before.replace("use  b;", "use b;");
        fs::write(full.as_path(), after).expect("formatted file is written");
    }
}

/// A scripted formatter stand-in built from one captured formatter answer.
pub struct ScriptedFormatter {
    /// The captured answer record.
    answer: Value,
    /// The recorded formatter calls.
    calls: std::cell::RefCell<Vec<RecordedCall>>,
}

impl ScriptedFormatter {
    /// Build the stand-in from the captured answer.
    pub fn from_answer(answer: &Value) -> Self {
        return Self {
            answer: answer.clone(),
            calls: std::cell::RefCell::new(Vec::new()),
        };
    }

    /// Borrow the recorded formatter calls after the case ran.
    pub fn recorded_calls(&self) -> Vec<RecordedCall> {
        return self.calls.borrow().clone();
    }
}

impl RustFormatter for ScriptedFormatter {
    /// Answer the formatter request and record its absolute argument array.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await execFileAsync('rustfmt', args, { cwd: crateRoot });
    /// ```
    fn format(
        &self,
        request: &FormatRequest,
    ) -> Result<(), ProcessFailure> {
        if self.answer["spawnMissing"].as_bool().unwrap_or(false) {
            return Err(ProcessFailure::default());
        }
        // What: The argument array recorded for fixture comparison.
        // Why: It names the edition, config and each absolute selected file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const args = ['--edition', edition, '--config', 'skip_children=true', ...files];
        // ```
        let mut words: Vec<String> = vec![
            "--edition".to_string(),
            request.edition.clone(),
            "--config".to_string(),
            "skip_children=true".to_string(),
        ];
        for file in &request.files {
            words.push(
                request
                    .crate_root
                    .join(file.as_str())
                    .to_string_lossy()
                    .into_owned(),
            );
        }
        self.calls.borrow_mut().push(RecordedCall {
            args: words,
            cwd: request.crate_root.clone(),
        });
        let status: i32 = match self.answer["status"].as_i64() {
            Some(number) => i32::try_from(number).expect("status fits i32"),
            None => 0,
        };
        if status != 0 {
            return Err(ProcessFailure {
                exit_code: Some(status),
                stdout: Some(self.answer["stdout"].as_str().unwrap_or("").to_string()),
                stderr: Some(self.answer["stderr"].as_str().unwrap_or("").to_string()),
            });
        }
        if self.answer["rewrite"].as_bool().unwrap_or(false) {
            rewrite_selected_files(request);
        }
        return Ok(());
    }
}

/// A scripted check runner answering from one captured check answer.
pub struct ScriptedCheck {
    /// The captured answer record.
    answer: Value,
}

impl ScriptedCheck {
    /// Build the check stand-in from the captured answer.
    pub fn from_answer(answer: &Value) -> Self {
        return Self {
            answer: answer.clone(),
        };
    }
}

impl CheckRunner for ScriptedCheck {
    /// Answer success for status zero and the captured failure otherwise.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await execFileAsync('/bin/sh', ['-c', command], { cwd: crateRoot });
    /// ```
    fn run(
        &self,
        _crate_root: &Path,
        _command: &str,
    ) -> Result<(), ProcessFailure> {
        let status: i32 = match self.answer["status"].as_i64() {
            Some(number) => i32::try_from(number).expect("status fits i32"),
            None => 0,
        };
        if status == 0 {
            return Ok(());
        }
        return Err(ProcessFailure {
            exit_code: Some(status),
            stdout: Some(self.answer["stdout"].as_str().unwrap_or("").to_string()),
            stderr: Some(self.answer["stderr"].as_str().unwrap_or("").to_string()),
        });
    }
}
