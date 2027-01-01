//! What:
//!  A native in-memory command stand-in for the branch fixture tests.
//! Why:
//!  The corpus scripts Git,
//!  rented task,
//!  mvm listing and landing answers;
//!  this stand-in replays them without starting a shell or Node fixture program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const commands = { git: ..., rentedTask: ..., listPrefix: ..., landing: ... };
//! ```

/// Import path placeholder materialization.
use super::materialize_placeholders;
/// Import shared JSON object and string array builders.
use super::{
    object_of,
    value_of_strings,
};
/// Import the backend kind word.
use git_policy_cli_container_tests::guest_options_backend::kind_word;
/// Import the branch command seam,
/// outcome and request records.
use git_policy_cli_container_tests::remote_branch_commands::{
    BranchEnvironment,
    CommandOutcome,
    LandingCommandRequest,
    PrefixListingRequest,
    RemoteBranchCommands,
    RentedTaskRequest,
};
/// Import the branch refusal type.
use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
/// Import JSON values for recorded call shapes.
use serde_json::Value;
/// Import interior mutability for trait methods taking `&self`.
use std::cell::RefCell;
/// Import ordered answer queues.
use std::collections::VecDeque;
/// Import the temporary root path type.
use std::path::Path;

/// One scripted Git command answer.
#[derive(Clone, Debug)]
struct GitAnswer {
    args: Vec<String>,
    status: i32,
    stdout: String,
    stderr: String,
}

/// One scripted rented task answer.
#[derive(Clone, Debug)]
struct TaskAnswer {
    status: i32,
    stdout: String,
    stderr: String,
    thrown: Option<String>,
}

/// One scripted mvm listing answer.
#[derive(Clone, Debug)]
struct MvmAnswer {
    status: i32,
    stdout: String,
    stderr: String,
}

/// One scripted landing answer.
#[derive(Clone, Debug)]
struct LandingAnswer {
    status: i32,
    stdout: String,
    stderr: String,
}

/// A native stand-in answering every branch command from fixture data.
#[derive(Debug, Default)]
pub struct ScriptedCommands {
    git_answers: RefCell<Vec<GitAnswer>>,
    git_used: RefCell<Vec<bool>>,
    /// The Git argument arrays the code under test requested.
    pub git_calls: RefCell<Vec<Value>>,
    task_answers: RefCell<VecDeque<TaskAnswer>>,
    /// The rented task requests the code under test made.
    pub task_requests: RefCell<Vec<RentedTaskRequest>>,
    mvm_answers: RefCell<Vec<MvmAnswer>>,
    mvm_used: RefCell<usize>,
    /// The listed prefix calls in fake-mvm record shape.
    pub mvm_calls: RefCell<Vec<Value>>,
    landing_answers: RefCell<VecDeque<LandingAnswer>>,
    /// The landing requests the code under test made.
    pub landing_requests: RefCell<Vec<LandingCommandRequest>>,
}

/// Read one optional string field of a fixture answer.
fn answer_text(
    entry: &Value,
    key: &str,
) -> String {
    // What: `as_str` borrows the text field, defaulting to empty when absent.
    // Why:  scripted answers often omit empty streams.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // answer[key] ?? '';
    // ```
    return entry[key].as_str().unwrap_or("").to_owned();
}

/// Materialize scripted answers from one fixture array.
impl ScriptedCommands {
    /// What:
    ///  `new` builds a stand-in with no answers yet.
    /// Why:
    ///  each case adds only the answer families it uses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const commands = {};
    /// ```
    pub fn new() -> Self {
        return Self::default();
    }

    /// What:
    ///  `with_git_answers` loads scripted Git answers from a fixture array.
    /// Why:
    ///  every Git invocation matches its exact argument array.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const answer of answers) gitAnswers.push(answer);
    /// ```
    pub fn with_git_answers(
        self,
        answers: &Value,
        root: &Path,
    ) -> Self {
        // What: `root_text` is the temporary root substituted for `<root>`.
        // Why:  scripted args and stdout carry disposable paths.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rootText = root.toString();
        // ```
        let root_text: String = root.to_string_lossy().into_owned();
        // What: `entries` is the fixture answers array.
        // Why:  a missing field means no scripted answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = answers ?? [];
        // ```
        let Some(entries) = answers.as_array() else {
            return self;
        };
        for entry in entries {
            // What: `args` materializes every scripted argument word.
            // Why:  path placeholders match the temp root used by the test.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // entry.args.map((word) => materialize(word, root));
            // ```
            let args: Vec<String> = entry["args"]
                .as_array()
                .expect("scripted git args")
                .iter()
                .map(|word| {
                    return materialize_placeholders(
                        word.as_str().expect("word"),
                        root_text.as_str(),
                    );
                })
                .collect();
            let status: i32 = entry["status"].as_i64().unwrap_or(0) as i32;
            let stdout: String =
                materialize_placeholders(answer_text(entry, "stdout").as_str(), root_text.as_str());
            let stderr: String =
                materialize_placeholders(answer_text(entry, "stderr").as_str(), root_text.as_str());
            self.git_answers.borrow_mut().push(GitAnswer {
                args,
                status,
                stdout,
                stderr,
            });
            self.git_used.borrow_mut().push(false);
        }
        return self;
    }

    /// What:
    ///  `with_task_answers` loads scripted rented-task answers.
    /// Why:
    ///  a case may return green,
    ///  red or a thrown error from a step.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const answer of answers) taskAnswers.push(answer);
    /// ```
    pub fn with_task_answers(
        self,
        answers: &Value,
    ) -> Self {
        // What: `entries` is the fixture answers array.
        // Why:  a missing field leaves an empty queue with default successes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = answers ?? [];
        // ```
        let Some(entries) = answers.as_array() else {
            return self;
        };
        for entry in entries {
            self.task_answers.borrow_mut().push_back(TaskAnswer {
                status: entry["status"].as_i64().unwrap_or(0) as i32,
                stdout: answer_text(entry, "stdout"),
                stderr: answer_text(entry, "stderr"),
                thrown: entry["throw"].as_str().map(|text| return text.to_owned()),
            });
        }
        return self;
    }

    /// What:
    ///  `with_mvm_answers` loads scripted prefix-listing answers.
    /// Why:
    ///  cleanup lists both prefixes after the destroys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const answer of answers) mvmAnswers.push(answer);
    /// ```
    pub fn with_mvm_answers(
        self,
        answers: &Value,
    ) -> Self {
        // What: `entries` is the fixture answers array.
        // Why:  a missing field leaves an empty list answered with success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = answers ?? [];
        // ```
        let Some(entries) = answers.as_array() else {
            return self;
        };
        for entry in entries {
            self.mvm_answers.borrow_mut().push(MvmAnswer {
                status: entry["status"].as_i64().unwrap_or(0) as i32,
                stdout: answer_text(entry, "stdout"),
                stderr: answer_text(entry, "stderr"),
            });
        }
        return self;
    }

    /// What:
    ///  `with_landing_answers` loads scripted landing command answers.
    /// Why:
    ///  the landing handoff may exit zero or nonzero in a case.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// for (const answer of answers) landingAnswers.push(answer);
    /// ```
    pub fn with_landing_answers(
        self,
        answers: &Value,
    ) -> Self {
        // What: `entries` is the fixture answers array.
        // Why:  a missing field leaves default zero answers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = answers ?? [];
        // ```
        let Some(entries) = answers.as_array() else {
            return self;
        };
        for entry in entries {
            self.landing_answers.borrow_mut().push_back(LandingAnswer {
                status: entry["status"].as_i64().unwrap_or(0) as i32,
                stdout: answer_text(entry, "stdout"),
                stderr: answer_text(entry, "stderr"),
            });
        }
        return self;
    }
}

/// The scripted command seam implementation.
impl RemoteBranchCommands for ScriptedCommands {
    /// Answer one Git invocation by exact arguments.
    fn git(
        &self,
        root: &str,
        args: &[&str],
        _environment: &BranchEnvironment,
    ) -> CommandOutcome {
        // What: `words` is the argument array the code asked for.
        // Why:  matching uses the whole array in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const words = [...args];
        // ```
        let words: Vec<String> = args.iter().map(|word| return (*word).to_owned()).collect();
        // What: `recorded` stores this invocation for fixture comparison.
        // Why:  the expected `calls` arrays list every Git argument array.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls.push(words);
        // ```
        self.git_calls
            .borrow_mut()
            .push(value_of_strings(words.as_slice()));
        // What: `answers` and `used` borrow the scripted answer state.
        // Why:  one answer is consumed per invocation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answers = this.git_answers;
        // ```
        let answers = self.git_answers.borrow();
        let mut used = self.git_used.borrow_mut();
        for (index, answer) in answers.iter().enumerate() {
            if !used[index] && answer.args == words {
                used[index] = true;
                return CommandOutcome {
                    status: answer.status,
                    stdout: answer.stdout.clone(),
                    stderr: answer.stderr.clone(),
                    timed_out: false,
                    problem: None,
                };
            }
        }
        panic!("no scripted git answer for {words:?} in root {root}");
    }

    /// Answer one rented task from the queued scripted answers.
    fn rented_task(
        &self,
        request: &RentedTaskRequest,
    ) -> Result<CommandOutcome, RemoteBranchError> {
        // What: `recorded` holds the whole typed request for later shaping.
        // Why:  step and main cases compare different request fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // tasks.push(request);
        // ```
        self.task_requests.borrow_mut().push(request.clone());
        // What: `answer` is the next queued answer or a default success.
        // Why:  a scripted throw becomes a plain Error refusal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = answers.shift() ?? { status: 0 };
        // ```
        let answer: TaskAnswer = self
            .task_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or(TaskAnswer {
                status: 0,
                stdout: String::new(),
                stderr: String::new(),
                thrown: None,
            });
        if let Some(message) = answer.thrown {
            return Err(RemoteBranchError::plain(message));
        }
        return Ok(CommandOutcome {
            status: answer.status,
            stdout: answer.stdout,
            stderr: answer.stderr,
            timed_out: false,
            problem: None,
        });
    }

    /// Answer one prefix listing and record its fake-mvm call shape.
    fn list_prefix(
        &self,
        request: &PrefixListingRequest,
    ) -> CommandOutcome {
        // What: `args` is the backend words followed by list and prefix.
        // Why:  the fixture calls record these exact words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [...backend.mvmArgumentWords, 'list', '--prefix', prefix];
        // ```
        let mut args: Vec<String> = request.backend.mvm_argument_words.clone();
        args.push(String::from("list"));
        args.push(String::from("--prefix"));
        args.push(request.prefix.clone());
        // What: `record` stores args and the backend variable the child sees.
        // Why:  fake mvm recorded both in the capture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls.push({ args, MVM_BACKEND: backend.kind });
        // ```
        self.mvm_calls.borrow_mut().push(object_of(vec![
            ("args", value_of_strings(args.as_slice())),
            (
                "MVM_BACKEND",
                Value::String(kind_word(request.backend.kind).to_owned()),
            ),
        ]));
        // What: `answers` borrows the scripted listing answers.
        // Why:  the last answer repeats after the list is spent, as fake mvm did.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = Math.min(consumed, answers.length - 1);
        // ```
        let answers = self.mvm_answers.borrow();
        if answers.is_empty() {
            return CommandOutcome {
                status: 0,
                stdout: String::new(),
                stderr: String::new(),
                timed_out: false,
                problem: None,
            };
        }
        let mut used = self.mvm_used.borrow_mut();
        let index: usize = std::cmp::min(*used, answers.len() - 1);
        *used += 1;
        return CommandOutcome {
            status: answers[index].status,
            stdout: answers[index].stdout.clone(),
            stderr: answers[index].stderr.clone(),
            timed_out: false,
            problem: None,
        };
    }

    /// Answer one landing command from the queued scripted answers.
    fn landing(
        &self,
        request: &LandingCommandRequest,
    ) -> Result<CommandOutcome, RemoteBranchError> {
        // What: `recorded` stores the full landing request.
        // Why:  the fixture compares program, arguments and working folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // started.push(request);
        // ```
        self.landing_requests.borrow_mut().push(request.clone());
        // What: `answer` is the next queued answer or a default success.
        // Why:  a missing answer acts like a zero-exit empty command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = answers.shift() ?? { status: 0 };
        // ```
        let answer: LandingAnswer =
            self.landing_answers
                .borrow_mut()
                .pop_front()
                .unwrap_or(LandingAnswer {
                    status: 0,
                    stdout: String::new(),
                    stderr: String::new(),
                });
        return Ok(CommandOutcome {
            status: answer.status,
            stdout: answer.stdout,
            stderr: answer.stderr,
            timed_out: false,
            problem: None,
        });
    }
}
