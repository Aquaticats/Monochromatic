//! What:
//!  A scripted native Git backend for the captured fixture cases.
//! Why:
//!  No test runs real Git or `git commit`;
//!  the stand-in answers the captured commands and records every call.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // class ScriptedGit { run(request) { return scriptedAnswer(request); } }
//! ```

/// Import the Git backend contract and request record.
use git_policy_cli_container_tests::source_move_apply_git_command::{
    GitBackend,
    GitRequest,
};
/// Import the process failure record.
use git_policy_cli_container_tests::source_move_apply_process_error::ProcessFailure;
/// Import JSON values for captured answer scripts.
use serde_json::Value;

use super::source_move_apply_recorded_calls::{
    RecordedCall,
    matching_answer,
};

/// A scripted Git backend that answers from captured answer records.
pub struct ScriptedGit {
    /// The captured answers matched by exact words or prefix.
    answers: Vec<Value>,
    /// Whether every start fails before any call is recorded.
    missing: bool,
    /// The recorded calls in order.
    calls: std::cell::RefCell<Vec<RecordedCall>>,
}

impl ScriptedGit {
    /// Build a scripted Git backend from one captured case input.
    pub fn from_input(
        input: &Value,
        missing: bool,
    ) -> Self {
        let answers: Vec<Value> = match input["gitAnswers"].as_array() {
            Some(found) => found.clone(),
            None => Vec::new(),
        };
        return Self {
            answers,
            missing,
            calls: std::cell::RefCell::new(Vec::new()),
        };
    }

    /// Borrow the recorded calls after the case ran.
    pub fn recorded_calls(&self) -> Vec<RecordedCall> {
        return self.calls.borrow().clone();
    }
}

impl GitBackend for ScriptedGit {
    /// Answer one Git request from the scripted records and log the call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// run(request): Promise<string>
    /// ```
    fn run(
        &self,
        request: &GitRequest,
    ) -> Result<String, ProcessFailure> {
        if self.missing {
            return Err(ProcessFailure::default());
        }
        // What: The recorded call appended to the call list.
        // Why: Fixture outcomes compare every command's words and working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls.push({ args: request.args, cwd: request.repository_root });
        // ```
        let call: RecordedCall = RecordedCall {
            args: request.args.clone(),
            cwd: request.repository_root.clone(),
        };
        self.calls.borrow_mut().push(call);
        let found: Option<&Value> =
            matching_answer(self.answers.as_slice(), request.args.as_slice());
        let answer: &Value = match found {
            Some(value) => value,
            None => {
                return Err(ProcessFailure {
                    exit_code: Some(127),
                    stdout: Some(String::new()),
                    stderr: Some(format!(
                        "no scripted answer for {}",
                        serde_json::to_string(&request.args).expect("args serialize")
                    )),
                });
            }
        };
        let status: i32 = match answer["status"].as_i64() {
            Some(number) => i32::try_from(number).expect("status fits i32"),
            None => 0,
        };
        let stdout: String = answer["stdout"].as_str().unwrap_or("").to_string();
        let stderr: String = answer["stderr"].as_str().unwrap_or("").to_string();
        if status == 0 {
            return Ok(stdout);
        }
        return Err(ProcessFailure {
            exit_code: Some(status),
            stdout: Some(stdout),
            stderr: Some(stderr),
        });
    }
}
