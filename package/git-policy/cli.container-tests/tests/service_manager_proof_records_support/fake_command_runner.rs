//! What:
//!  A Rust stand-in command runner that replays the fake `podman` command
//!  answers captured from the TypeScript before the port.
//! Why:
//!  The proof tests need no real container,
//!  service manager,
//!  bus or installation;
//!  this runner records every command word and returns scripted outcomes from the captured scenario's state.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class FakePodman { run(program, args, deadline) { record(args); return answerFromScenario(args); } }
//! ```

use crate::fake_script_answers::{
    FakeState,
    answer_script,
    failed_output,
    ok_output,
};
use git_policy_cli_container_tests::service_manager_proof_command_runner::{
    CommandOutcome,
    ProofCommandRunner,
};
use git_policy_cli_container_tests::service_manager_proof_error::ServiceManagerProofError;
use std::cell::RefCell;
use std::rc::Rc;

/// What:
///  `FakeCommandRunner` records every command and answers from one scenario.
/// Why:
///  Tests replay the captured scenarios against the Rust proof code without starting any external program.
pub struct FakeCommandRunner {
    /// The captured scenario name.
    scenario: String,
    /// Mutable container and manager state for this run.
    state: FakeState,
    /// Every full command word array,
    /// including the `podman` program word.
    calls: Rc<RefCell<Vec<Vec<String>>>>,
}

impl FakeCommandRunner {
    /// What:
    ///  `new` builds a runner for one scenario and returns their shared call log.
    /// Why:
    ///  The proof context owns the boxed runner while the test reads the log.
    pub fn new(scenario: &str) -> (Self, Rc<RefCell<Vec<Vec<String>>>>) {
        let calls: Rc<RefCell<Vec<Vec<String>>>> = Rc::new(RefCell::new(Vec::new()));
        return (
            Self {
                scenario: scenario.to_owned(),
                state: FakeState::default(),
                calls: Rc::clone(&calls),
            },
            calls,
        );
    }
}

impl ProofCommandRunner for FakeCommandRunner {
    /// Record the command words and answer from the captured fake podman rules.
    fn run_program(
        &mut self,
        program: &str,
        args: &[String],
        _deadline_milliseconds: u64,
    ) -> Result<CommandOutcome, ServiceManagerProofError> {
        let mut words: Vec<String> = vec![program.to_owned()];
        words.extend(args.iter().cloned());
        self.calls.borrow_mut().push(words);
        if program != "podman" {
            return Err(ServiceManagerProofError::new(format!(
                "unexpected program {program}"
            )));
        }
        let action: &str = args.first().map(String::as_str).unwrap_or("");
        if action == "run" {
            self.state = FakeState::default();
            return Ok(ok_output(""));
        }
        if action == "rm" {
            if self.scenario == "rm-fail" {
                return Ok(failed_output(1, "container removal refused\n"));
            }
            return Ok(ok_output(""));
        }
        if action == "cp" {
            return Ok(ok_output(""));
        }
        if action == "exec" {
            let script: &str = args.last().map(String::as_str).unwrap_or("");
            return Ok(answer_script(
                &mut self.state,
                self.scenario.as_str(),
                script,
            ));
        }
        return Ok(failed_output(1, "fake podman: unknown action\n"));
    }
}
