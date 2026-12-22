//! What:
//!  An inert in-process `ProgramRunner` and captured reporter for replaying
//!  the removal-force reference cases without starting any program.
//! Why:
//!  The driver cases pin argument arrays,
//!  log contents,
//!  exit statuses,
//!  errors and console lines;
//!  a typed fake holds all of those without a shell,
//!  Node or a stand-in executable.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // standIn(program, answers) prepends a PATH directory for each case.
//! ```

/// Import the runner trait.
/// What:
///     `ProgramRunner` is the four-operation command seam the shared guest
///     helpers call (siblings `SupervisorProgramRunner` and this fake).
/// Why:
///     The driver tests inject this fake and start no real guest command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn(program, args) replaced by recordedAnchors
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};

/// Import the report trait and its chosen guest type.
/// What:
///     `GuestRunReporter` receives the whole run's console lines and
///     `GuestChosen` names the guest in those lines.
/// Why:
///     The fake reporter records lines in the same transcript as recipe output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(...); console.error(...);
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;

/// Import the shared refusal record.
/// What:
///     `GuestScriptRefusal` is the error type returned by the runner methods.
/// Why:
///     The fake returns the same typed refusal on its own I/O refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new GuestDriverError(message);
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// Import the typed step and host request records.
/// What:
///     `GuestStepCommandRequest`, `GuestQuietCommandRequest` and
///     `GuestHostCommandRequest` carry each command's program and words.
/// Why:
///     The fake records those words and chooses each scripted answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // { program, argumentWords, log, timeoutMilliseconds }
/// ```
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};

/// Import the Node-compatible log path join.
/// What:
///     `join_posix` builds the host log path exactly as the TypeScript driver
///     does (sibling `Path::join` differs on absolute names).
/// Why:
///     The fake writes step logs at the same path the real runner uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use git_policy_cli_container_tests::guest_script_host_paths::join_posix;

/// Import ownership and mutable access helpers for the shared transcript.
/// What:
///     `Rc` shares one transcript value and `RefCell` permits runtime-checked
///     mutation from the runner and reporter (siblings `Arc` is for cross-thread
///     sharing and `Cell` cannot hold strings).
/// Why:
///     Recipe output and reporter lines must appear in one ordered transcript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const transcript = { stdout: '', stderr: '' }; // shared by closure and reporter
/// ```
use std::cell::RefCell;
use std::rc::Rc;

/// Import ordered map types for scripted answers.
/// What:
///     `BTreeMap` keeps program names and per-program indices in sorted order
///     (siblings `HashMap` is unordered).
/// Why:
///     Scripted answers are keyed by program name and consumed in call order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answers = { mvm: [...], node: [...], tar: [...] };
/// ```
use std::collections::BTreeMap;

/// Import filesystem and Unix mode types for step logs and pulled files.
/// What:
///     `OpenOptions`, `OpenOptionsExt::mode`, `Permissions` and
///     `PermissionsExt::from_mode` write the captured owner-only modes
///     (siblings `fs::write` would inherit the process mask).
/// Why:
///     Fixture log entries compare both bytes and explicit `0600` modes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFile } from 'node:fs/promises';
/// writeFile(path, text, { mode: 0o600 });
/// ```
use std::fs;
use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Import serde's deserializer trait for scripted answers.
/// What:
///     `Deserialize` reads each case's JSON answer queue (siblings typed
///     constructors would restate every recorded value).
/// Why:
///     The fixture input holds one answer queue per program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path, 'utf8'));
/// ```
use serde::Deserialize;

/// What:
///  One scripted stand-in answer:
///  its exit status,
///  standard output and error,
///  and the text a pull writes into its last argument.
///  The fields own strings because answers outlive one lookup
///  (siblings borrowed `&str` would borrow the fixture document).
/// Why:
///  The fixture records every stand-in response in this exact shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StandInAnswer = { status?: number; stdout?: string; stderr?: string; writeLastArgument?: string };
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StandInAnswer {
    /// What:
    ///  The status the command exits with;
    ///  `i32` matches process exit statuses (siblings `u32` cannot hold a
    ///  signaled negative status).
    /// Why:
    ///  Driver refusals branch on these statuses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// status?: number;
    /// ```
    pub status: i32,
    /// What:
    ///  Text the command writes on standard output,
    ///  owned because it is replayed into logs and transcripts.
    /// Why:
    ///  Log entries and host answers compare this text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stdout?: string;
    /// ```
    pub stdout: String,
    /// What:
    ///  Text the command writes on standard error,
    ///  owned for the same log and transcript reason.
    /// Why:
    ///  Failures quote the last lines of the combined step log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stderr?: string;
    /// ```
    pub stderr: String,
    /// What:
    ///  Text a pull command writes into the path of its last argument,
    ///  absent when the answer writes no file.
    /// Why:
    ///  The driver reads the pulled log from that destination path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeLastArgument?: string;
    /// ```
    pub write_last_argument: Option<String>,
}

/// What:
///  One recorded command call:
///  the program name and its complete argument array.
///  Both fields own strings because the call list outlives each request
///  (siblings borrowed slices would borrow dropped requests).
/// Why:
///  Fixture comparisons check every program and complete argument array in
///  call order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Call = { program: string; args: readonly string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecordedCall {
    /// What:
    ///  The program name as the runner requested it.
    /// Why:
    ///  The fixture names `node`,
    ///  `mvm` and `tar`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// program: string;
    /// ```
    pub program: String,
    /// What:
    ///  The complete argument words passed after the program name.
    /// Why:
    ///  The fixture pins every word and its order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// args: readonly string[];
    /// ```
    pub args: Vec<String>,
}

/// What:
///  The driver's standard output and error collected in order,
///  including visible recipe output and reporter lines.
///  Both strings own their bytes because the test reads them after the run.
/// Why:
///  The captured expected streams combine those sources in event order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run = { stdout: '', stderr: '' };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Transcript {
    /// What:
    ///  Everything written on standard output so far.
    /// Why:
    ///  The fixture compares the complete output stream.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stdout: string;
    /// ```
    pub stdout: String,
    /// What:
    ///  Everything written on standard error so far.
    /// Why:
    ///  The fixture compares console lines and the final error together.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stderr: string;
    /// ```
    pub stderr: String,
}

impl Transcript {
    /// Append text to the captured standard output.
    pub fn append_stdout(
        &mut self,
        text: &str,
    ) {
        self.stdout.push_str(text);
    }

    /// Append text to the captured standard error.
    pub fn append_stderr(
        &mut self,
        text: &str,
    ) {
        self.stderr.push_str(text);
    }
}

/// What:
///  The inert program runner:
///  scripted answer queues per program,
///  a call list and a shared transcript.
///  The answer map and indices own their keys and answer values,
///  and `Rc<RefCell<Transcript>>` shares one transcript with the reporter
///  (sibling `Arc` would require thread-safe values).
/// Why:
///  Every shared guest helper runs through this one typed fake in tests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const standIn = { answers, calls, next(program) };
/// ```
pub struct FakeRunner {
    /// The scripted answers keyed by program name.
    pub answers: BTreeMap<String, Vec<StandInAnswer>>,
    /// The next answer index per program.
    pub answer_indices: BTreeMap<String, usize>,
    /// Every call in invocation order.
    pub calls: Vec<RecordedCall>,
    /// The shared captured output stream.
    pub transcript: Rc<RefCell<Transcript>>,
}

impl FakeRunner {
    /// Build one fake over answer queues and a shared transcript.
    pub fn new(
        answers: BTreeMap<String, Vec<StandInAnswer>>,
        transcript: Rc<RefCell<Transcript>>,
    ) -> Self {
        return Self {
            answers,
            answer_indices: BTreeMap::new(),
            calls: Vec::new(),
            transcript,
        };
    }

    /// Record one call and take that program's next scripted answer.
    fn next_answer(
        &mut self,
        program: &str,
        args: &[String],
    ) -> StandInAnswer {
        // What: Record the call before taking its answer.
        // Why: Fixture call order matches the order commands were requested.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls.push({ program, args });
        // ```
        self.calls.push(RecordedCall {
            program: program.to_owned(),
            args: args.to_vec(),
        });
        // What: Read and advance the next index for this program.
        // Why: Each program's answers are consumed in call order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = indices[program] ?? 0;
        // indices[program] = index + 1;
        // ```
        let answer_index: usize = match self.answer_indices.get(program) {
            Some(current) => *current,
            None => 0,
        };
        // What: Store the index following this answer.
        // Why: The next call of this program takes its next queue entry.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // indices[program] = answerIndex + 1;
        // ```
        let _ = self
            .answer_indices
            .insert(program.to_owned(), answer_index.saturating_add(1));
        // What: Clone the scripted answer or default to status zero.
        // Why: A short answer list behaves like the capture stand-in's default.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return answers[program]?.[previousIndex] ?? { status: 0 };
        // ```
        return match self
            .answers
            .get(program)
            .and_then(|queue| return queue.get(answer_index))
        {
            Some(found) => found.clone(),
            None => StandInAnswer::default(),
        };
    }

    /// Write a scripted pull file into the command's last argument.
    fn write_pulled_file(
        &self,
        answer: &StandInAnswer,
        args: &[String],
    ) -> Result<(), GuestScriptRefusal> {
        let Some(text) = answer.write_last_argument.as_ref() else {
            return Ok(());
        };
        let destination: &String = match args.last() {
            Some(found) => found,
            None => {
                return Err(GuestScriptRefusal::plain(String::from(
                    "stand-in pull answer has no destination argument",
                )));
            }
        };
        if let Some(parent) = Path::new(destination).parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
        let mut file = match OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(destination)
        {
            Ok(opened) => opened,
            Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
        };
        if let Err(error) = file.write_all(text.as_bytes()) {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
        if let Err(error) = fs::set_permissions(destination, fs::Permissions::from_mode(0o600)) {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
        return Ok(());
    }
}

impl ProgramRunner for FakeRunner {
    /// Run one logged step and write its scripted output into the step log.
    fn run_step(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        let answer: StandInAnswer =
            self.next_answer(request.program.as_str(), request.argument_words.as_slice());
        let log_path: String = join_posix(&[request.log_directory.clone(), request.log.clone()]);
        if let Some(parent) = Path::new(&log_path).parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
        let mut file = match OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o600)
            .open(log_path.as_str())
        {
            Ok(opened) => opened,
            Err(error) => return Err(GuestScriptRefusal::plain(error.to_string())),
        };
        if let Err(error) = file.write_all(answer.stdout.as_bytes()) {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
        if let Err(error) = file.write_all(answer.stderr.as_bytes()) {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
        if let Err(error) =
            fs::set_permissions(log_path.as_str(), fs::Permissions::from_mode(0o600))
        {
            return Err(GuestScriptRefusal::plain(error.to_string()));
        }
        self.write_pulled_file(&answer, request.argument_words.as_slice())?;
        return Ok(answer.status);
    }

    /// Run one quiet step and return its scripted status.
    fn run_quiet(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        let answer: StandInAnswer =
            self.next_answer(request.program.as_str(), request.argument_words.as_slice());
        self.write_pulled_file(&answer, request.argument_words.as_slice())?;
        return Ok(answer.status);
    }

    /// Run one visible step and append its scripted streams to the transcript.
    fn run_visible(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        let answer: StandInAnswer =
            self.next_answer(request.program.as_str(), request.argument_words.as_slice());
        self.transcript
            .borrow_mut()
            .append_stdout(answer.stdout.as_str());
        self.transcript
            .borrow_mut()
            .append_stderr(answer.stderr.as_str());
        self.write_pulled_file(&answer, request.argument_words.as_slice())?;
        return Ok(answer.status);
    }

    /// Run one host query and return its scripted status and streams.
    fn run_host(
        &mut self,
        request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
        let answer: StandInAnswer =
            self.next_answer(request.program.as_str(), request.args.as_slice());
        return Ok(GuestHostCommandOutcome {
            status: answer.status,
            stdout: answer.stdout,
            stderr: answer.stderr,
            timed_out: false,
            problem: None,
        });
    }
}

/// What:
///  The test reporter that appends whole-run console lines to the shared
///  transcript.
///  It owns one shared transcript reference because the runner also records
///  visible output into it (sibling independent buffers would lose order).
/// Why:
///  Whole-run kept and failure lines must compare at their captured positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
/// console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
/// console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
/// ```
pub struct CapturedReporter {
    /// The transcript shared with the fake runner.
    pub transcript: Rc<RefCell<Transcript>>,
}

impl GuestRunReporter for CapturedReporter {
    /// Record the kept-guest standard-output line.
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.transcript.borrow_mut().append_stdout(&format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy\n",
            chosen.name
        ));
    }

    /// Record the no-guest-destroyed standard-error line.
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        self.transcript.borrow_mut().append_stderr(&format!(
            "{label}: no guest was destroyed, because this run did not create '{}'\n",
            chosen.name
        ));
    }

    /// Record the destruction-also-failed standard-error line.
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        self.transcript.borrow_mut().append_stderr(&format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}\n",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}
