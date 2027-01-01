//! What:
//!  Disposable Git repository setup and a mixed real-Git / stand-in command seam
//!  for the captured main cases.
//! Why:
//!  the TypeScript main cases ran against a throwaway local Git repository
//!  while the rented backend and landing command stayed native stand-ins.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const repo = await createRepository({ scratch, branch });
//! const status = await main({ argv, root: repo.mainPath, runRentedTask, runLandingCommand, ... });
//! ```

/// Import shared JSON builders.
use super::{
    object_of,
    value_of_strings,
};
/// Import the backend kind word.
use git_policy_cli_container_tests::guest_options_backend::kind_word;
/// Import the branch command seam and records.
use git_policy_cli_container_tests::remote_branch_commands::{
    BranchEnvironment,
    CommandOutcome,
    LandingCommandRequest,
    PlainRemoteBranchCommands,
    PrefixListingRequest,
    RemoteBranchCommands,
    RentedTaskRequest,
};
/// Import the branch refusal type.
use git_policy_cli_container_tests::remote_branch_error::RemoteBranchError;
/// Import JSON values.
use serde_json::Value;
/// Import interior mutability.
use std::cell::RefCell;
/// Import ordered answer queues.
use std::collections::VecDeque;
/// Import filesystem helpers.
use std::fs;
/// Import paths.
use std::path::Path;
use std::path::PathBuf;

/// Build the isolated environment a main fixture's Git and options use.
pub fn isolated_environment(root: &Path) -> BranchEnvironment {
    // What: `folders` are the home and XDG folders under the scratch root.
    // Why:  no Git command may read this account's real settings or runtime.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const env = { HOME, XDG_RUNTIME_DIR, GIT_CONFIG_GLOBAL: FIXTURE_GLOBAL_CONFIG, ... };
    // ```
    let folders: [&str; 8] = [
        "home", "runtime", "tmp", "cache", "config", "data", "state", "repo",
    ];
    for folder in folders {
        fs::create_dir_all(root.join(folder)).expect("isolated folder");
    }
    let mut env: BranchEnvironment = BranchEnvironment::empty();
    env.insert("HOME", root.join("home").to_string_lossy().into_owned());
    env.insert(
        "XDG_RUNTIME_DIR",
        root.join("runtime").to_string_lossy().into_owned(),
    );
    env.insert(
        "XDG_CACHE_HOME",
        root.join("cache").to_string_lossy().into_owned(),
    );
    env.insert(
        "XDG_CONFIG_HOME",
        root.join("config").to_string_lossy().into_owned(),
    );
    env.insert(
        "XDG_DATA_HOME",
        root.join("data").to_string_lossy().into_owned(),
    );
    env.insert(
        "XDG_STATE_HOME",
        root.join("state").to_string_lossy().into_owned(),
    );
    env.insert("TMPDIR", root.join("tmp").to_string_lossy().into_owned());
    env.insert("TMP", root.join("tmp").to_string_lossy().into_owned());
    env.insert(
        "GIT_CONFIG_GLOBAL",
        git_policy_cli_container_tests::fixture_global_git_configuration::FIXTURE_GLOBAL_CONFIG,
    );
    env.insert("GIT_CONFIG_NOSYSTEM", "1");
    env.insert("GIT_AUTHOR_EMAIL", "fixture@example.invalid");
    env.insert("GIT_AUTHOR_NAME", "Fixture");
    env.insert("GIT_COMMITTER_EMAIL", "fixture@example.invalid");
    env.insert("GIT_COMMITTER_NAME", "Fixture");
    env.insert("PATH", "/usr/bin:/bin");
    env.insert("MVM_BACKEND", "ovh");
    return env;
}

/// Run one real Git command and assert it exited zero.
pub fn git_run(
    cwd: &Path,
    args: &[&str],
    env: &BranchEnvironment,
) {
    // What: `plain` is the production command seam's Git runner.
    // Why:  fixture setup and the code under test use the same plain Git path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await gitIn({ cwd, args });
    // ```
    let plain: PlainRemoteBranchCommands = PlainRemoteBranchCommands::new();
    let root: String = cwd.to_string_lossy().into_owned();
    let outcome = plain.git(root.as_str(), args, env);
    assert_eq!(
        outcome.status, 0,
        "git {args:?} in {root} exited {}: {}",
        outcome.status, outcome.stderr
    );
}

/// Create one bare origin and main checkout with a base commit and branch.
pub fn create_repository(
    folder: &Path,
    branch: &str,
    env: &BranchEnvironment,
) {
    // What: `main_path` and `origin_path` are the two disposable repositories.
    // Why:  branch push goes to the local bare origin with no network.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const mainPath = join(folder, 'main');
    // const originPath = join(folder, 'origin.git');
    // ```
    let main_path: PathBuf = folder.join("main");
    let origin_path: PathBuf = folder.join("origin.git");
    let main_text: String = main_path.to_string_lossy().into_owned();
    let origin_text: String = origin_path.to_string_lossy().into_owned();
    git_run(
        folder,
        &["init", "--initial-branch=main", main_text.as_str()],
        env,
    );
    git_run(
        folder,
        &[
            "init",
            "--bare",
            "--initial-branch=main",
            origin_text.as_str(),
        ],
        env,
    );
    git_run(
        main_path.as_path(),
        &["commit", "--allow-empty", "-m", "base"],
        env,
    );
    git_run(main_path.as_path(), &["branch", branch], env);
    git_run(
        main_path.as_path(),
        &["remote", "add", "origin", origin_text.as_str()],
        env,
    );
}

/// The main cases' command seam:
/// real Git with scripted backend and landing.
pub struct MainCommands {
    plain: PlainRemoteBranchCommands,
    task_answers: RefCell<VecDeque<Value>>,
    mvm_answers: RefCell<Vec<Value>>,
    mvm_used: RefCell<usize>,
    landing_answers: RefCell<VecDeque<Value>>,
    /// The scripted task calls in fixture shape.
    pub calls: RefCell<Vec<Value>>,
    /// The scripted mvm listings in fixture shape.
    pub mvm_calls: RefCell<Vec<Value>>,
    /// The scripted landing calls in fixture shape.
    pub landed: RefCell<Vec<Value>>,
}

/// Construction of the main command seam from one fixture input.
impl MainCommands {
    /// What:
    ///  `from_case` builds the seam from the captured task,
    ///  mvm and landing answers.
    /// Why:
    ///  every main case replays its exact answer sequences.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new MainCommands({ taskAnswers, mvmAnswers, landingAnswers });
    /// ```
    pub fn from_case(input: &Value) -> Self {
        // What: `task_answers` holds each rented task answer in order.
        // Why:  a step consumes one answer per attempt.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taskAnswers = [...input.taskAnswers];
        // ```
        let mut task_answers: VecDeque<Value> = VecDeque::new();
        if let Some(entries) = input["taskAnswers"].as_array() {
            for entry in entries {
                task_answers.push_back(entry.clone());
            }
        }
        let mut landing_answers: VecDeque<Value> = VecDeque::new();
        if let Some(entries) = input["landingAnswers"].as_array() {
            for entry in entries {
                landing_answers.push_back(entry.clone());
            }
        }
        let mvm_answers: Vec<Value> = input["mvmAnswers"].as_array().cloned().unwrap_or_default();
        return Self {
            plain: PlainRemoteBranchCommands::new(),
            task_answers: RefCell::new(task_answers),
            mvm_answers: RefCell::new(mvm_answers),
            mvm_used: RefCell::new(0),
            landing_answers: RefCell::new(landing_answers),
            calls: RefCell::new(Vec::new()),
            mvm_calls: RefCell::new(Vec::new()),
            landed: RefCell::new(Vec::new()),
        };
    }
}

/// The main command seam implementation.
impl RemoteBranchCommands for MainCommands {
    /// Delegate Git commands to the real production runner.
    fn git(
        &self,
        root: &str,
        args: &[&str],
        environment: &BranchEnvironment,
    ) -> CommandOutcome {
        return self.plain.git(root, args, environment);
    }

    /// Answer one rented task from the captured sequence.
    fn rented_task(
        &self,
        request: &RentedTaskRequest,
    ) -> Result<CommandOutcome, RemoteBranchError> {
        // What: `record` is the fixture-shaped call record.
        // Why:  expected `calls` list action, slot, machine, filters and worktree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls.push({ action, slot, machine, filterWords, worktree });
        // ```
        self.calls.borrow_mut().push(object_of(vec![
            ("action", Value::String(request.action.clone())),
            ("slot", Value::String(request.slot.word().to_owned())),
            ("machine", Value::String(request.machine.clone())),
            (
                "filterWords",
                value_of_strings(request.filter_words.as_slice()),
            ),
            ("worktree", Value::String(request.worktree.clone())),
        ]));
        let answer: Value = self
            .task_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| {
                return object_of(vec![("status", Value::from(0))]);
            });
        if let Some(message) = answer["throw"].as_str() {
            return Err(RemoteBranchError::plain(message.to_owned()));
        }
        return Ok(CommandOutcome {
            status: answer["status"].as_i64().unwrap_or(0) as i32,
            stdout: answer["stdout"].as_str().unwrap_or("").to_owned(),
            stderr: answer["stderr"].as_str().unwrap_or("").to_owned(),
            timed_out: false,
            problem: None,
        });
    }

    /// Answer one prefix listing from the captured sequence.
    fn list_prefix(
        &self,
        request: &PrefixListingRequest,
    ) -> CommandOutcome {
        // What: `args` is the backend words then list and prefix.
        // Why:  fixture `mvmCalls` records these exact words.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // [...backend.mvmArgumentWords, 'list', '--prefix', prefix];
        // ```
        let mut args: Vec<String> = request.backend.mvm_argument_words.clone();
        args.push(String::from("list"));
        args.push(String::from("--prefix"));
        args.push(request.prefix.clone());
        self.mvm_calls.borrow_mut().push(object_of(vec![
            ("args", value_of_strings(args.as_slice())),
            (
                "MVM_BACKEND",
                Value::String(kind_word(request.backend.kind).to_owned()),
            ),
        ]));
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
        let answer: &Value = &answers[index];
        return CommandOutcome {
            status: answer["status"].as_i64().unwrap_or(0) as i32,
            stdout: answer["stdout"].as_str().unwrap_or("").to_owned(),
            stderr: answer["stderr"].as_str().unwrap_or("").to_owned(),
            timed_out: false,
            problem: None,
        };
    }

    /// Answer one landing command from the captured sequence.
    fn landing(
        &self,
        request: &LandingCommandRequest,
    ) -> Result<CommandOutcome, RemoteBranchError> {
        // What: `record` is the fixture-shaped landed call.
        // Why:  expected `landed` records program and arguments only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // landed.push({ program, args });
        // ```
        self.landed.borrow_mut().push(object_of(vec![
            ("program", Value::String(request.program.clone())),
            (
                "args",
                value_of_strings(super::recorded_landing_words(request).as_slice()),
            ),
        ]));
        let answer: Value = self
            .landing_answers
            .borrow_mut()
            .pop_front()
            .unwrap_or_else(|| {
                return object_of(vec![("status", Value::from(0))]);
            });
        return Ok(CommandOutcome {
            status: answer["status"].as_i64().unwrap_or(0) as i32,
            stdout: answer["stdout"].as_str().unwrap_or("").to_owned(),
            stderr: answer["stderr"].as_str().unwrap_or("").to_owned(),
            timed_out: false,
            problem: None,
        });
    }
}
