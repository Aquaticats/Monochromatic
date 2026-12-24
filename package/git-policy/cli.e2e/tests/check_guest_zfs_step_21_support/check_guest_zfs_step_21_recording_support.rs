//! The recording runner and collecting reporter for the step 21 guest fixtures.
//! Why:
//!  The captured cases need exact ordered calls,
//!  scripted stream output,
//!  log files and pulled target writes without starting Node or a guest.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const runner = { runStep, runQuiet, runVisible, runHost };
//! ```
use git_policy_cli_container_tests::guest_execution_program_runner::{
    GuestHostCommandOutcome,
    ProgramRunner,
};
use git_policy_cli_container_tests::guest_execution_whole_run::GuestRunReporter;
use git_policy_cli_container_tests::guest_script_chosen_run::GuestChosen;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;
use git_policy_cli_container_tests::guest_script_step_ending::{
    GuestHostCommandRequest,
    GuestQuietCommandRequest,
    GuestStepCommandRequest,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs::{
    OpenOptions,
    write,
};
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
/// One scripted stand-in answer.
/// What:
///  `StandAnswer` holds the status,
///  both output streams and an optional pulled-log write (sibling raw JSON lookups would repeat at each call).
/// Why:
///  The fixture answers are consumed per program in call order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Answer = { status?: number; stdout?: string; stderr?: string; copy_to_last?: string };
/// ```
#[derive(Clone, Debug, Default)]
pub struct StandAnswer {
    /// The process exit status.
    pub status: i32,
    /// Text the program writes to standard output.
    pub stdout: String,
    /// Text the program writes to standard error.
    pub stderr: String,
    /// Text written to the command's last argument when present.
    pub copy_to_last: Option<String>,
}

/// One recorded stand-in call.
/// What:
///  `CallRecord` holds the program word and complete argument array (sibling joined string would lose argument boundaries).
/// Why:
///  Command ordering and exact argv are part of the captured behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Call = { program: string; args: string[] };
/// ```
#[derive(Clone, Debug)]
pub struct CallRecord {
    /// The program name the driver asked for.
    pub program: String,
    /// Its complete argument array.
    pub args: Vec<String>,
}

/// A recording runner that replays scripted stand-in answers.
/// What:
///  `RecordingRunner` records every call,
///  consumes each program's answer stream in order,
///  writes step logs and pulled files where the TypeScript stand-in did,
///  and keeps visible command output.
/// Why:
///  The captured cases need exact argv and file effects without starting Node or a guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const runner = { runStep, runQuiet, runVisible, runHost };
/// ```
pub struct RecordingRunner {
    /// Scripted answers by program name.
    answers: BTreeMap<String, Vec<StandAnswer>>,
    /// How many calls each program already consumed.
    counters: BTreeMap<String, usize>,
    /// Recorded calls in invocation order.
    pub calls: Vec<CallRecord>,
    /// Text visible commands wrote to standard output.
    pub visible_stdout: String,
    /// Text visible commands wrote to standard error.
    pub visible_stderr: String,
}

impl RecordingRunner {
    /// Build one recording runner from a fixture answer object.
    /// What:
    ///  `new` parses every program's answer list in sorted program order (sibling raw answer lookup would repeat parsing).
    /// Why:
    ///  Each case owns its own runner state.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const runner = recordingRunner(input.answers);
    /// ```
    pub fn new(answers: &Value) -> Self {
        // Build the answer map from the fixture object.
        // Why: Each program has its own independent answer sequence.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const map = new Map(Object.entries(answers).map(([name, list]) => [name, parse(list)]));
        // ```
        let mut parsed_answers: BTreeMap<String, Vec<StandAnswer>> = BTreeMap::new();
        if let Some(object) = answers.as_object() {
            for (program, list) in object {
                // Parse one answer array.
                // Why: A short or absent array is treated as all zero answers.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const parsed = list.map((answer) => ({ status: answer.status ?? 0, stdout: answer.stdout ?? '', stderr: answer.stderr ?? '', copy_to_last: answer.copy_to_last }));
                // ```
                let mut sequence: Vec<StandAnswer> = Vec::new();
                if let Some(items) = list.as_array() {
                    for item in items {
                        sequence.push(StandAnswer {
                            status: item.get("status").and_then(Value::as_i64).unwrap_or(0) as i32,
                            stdout: item
                                .get("stdout")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned(),
                            stderr: item
                                .get("stderr")
                                .and_then(Value::as_str)
                                .unwrap_or("")
                                .to_owned(),
                            copy_to_last: item
                                .get("copy_to_last")
                                .and_then(Value::as_str)
                                .map(str::to_owned),
                        });
                    }
                }
                parsed_answers.insert(program.clone(), sequence);
            }
        }
        // Return the runner with empty call and counter tables.
        // Why: Each case starts before its first command.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { caseDir, answers: map, counters: new Map(), calls: [] };
        // ```
        return Self {
            answers: parsed_answers,
            counters: BTreeMap::new(),
            calls: Vec::new(),
            visible_stdout: String::new(),
            visible_stderr: String::new(),
        };
    }

    /// Record one call and take the next scripted answer.
    /// What:
    ///  `next_call_answer` appends the call and advances that program's counter (sibling reset per mode would break the shared sequence).
    /// Why:
    ///  The TypeScript stand-in used one counter per program across all modes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// appendFileSync(calls, JSON.stringify({ program, args }) + '\n');
    /// const index = counters[program] ?? 0; counters[program] = index + 1;
    /// const answer = answers[Math.min(index, answers.length - 1)] ?? {};
    /// ```
    fn next_call_answer(
        &mut self,
        program: &str,
        argument_words: &[String],
    ) -> StandAnswer {
        // Record the program and its exact argument array.
        // Why: Call order and argument boundaries are compared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls.push({ program, args });
        // ```
        self.calls.push(CallRecord {
            program: program.to_owned(),
            args: argument_words.to_vec(),
        });
        // Advance this program's call index.
        // Why: Answers are consumed in invocation order and the last repeats.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = counters[program] ?? 0; counters[program] = index + 1;
        // ```
        let index: usize = self.counters.get(program).copied().unwrap_or(0);
        self.counters
            .insert(program.to_owned(), index.saturating_add(1));
        // Return the scripted answer or a zero-status default.
        // Why: A program with no scripted answers still exits zero.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return answers[Math.min(index, answers.length - 1)] ?? { status: 0 };
        // ```
        let sequence: Option<&Vec<StandAnswer>> = self.answers.get(program);
        let answer: StandAnswer = match sequence {
            // Choose the clamped answer index.
            // Why: The last recorded answer repeats after the list ends.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const chosen = sequence[Math.min(index, sequence.length - 1)];
            // ```
            Some(list) if !list.is_empty() => {
                // Clamp the call index to the last answer.
                // Why: The stand-in repeats its final answer.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // sequence[Math.min(index, sequence.length - 1)];
                // ```
                let at: usize = index.min(list.len().saturating_sub(1));
                return list[at].clone();
            }
            // Absence or an empty list yields the default answer.
            // Why: Status zero and no output match an unscripted success.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return {};
            // ```
            _ => StandAnswer::default(),
        };
        return answer;
    }

    /// Write one pulled file when the answer names text.
    /// What:
    ///  `write_last_argument` writes `copy_to_last` to the command's last argument (sibling no write would leave the pulled log missing).
    /// Why:
    ///  The stand-in wrote the pulled log to `mvm pull`'s destination.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// writeFileSync(args[args.length - 1], answer.copy_to_last);
    /// ```
    fn write_last_argument(
        &self,
        answer: &StandAnswer,
        argument_words: &[String],
    ) {
        // Do nothing when the answer names no copied text.
        // Why: Most calls only exit or write their log.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (answer.copy_to_last === undefined) return;
        // ```
        let Some(text) = answer.copy_to_last.as_deref() else {
            return;
        };
        // Write the text to the last argument when there is one.
        // Why: `mvm pull`'s last argument is the host destination.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const target = args[args.length - 1]; if (target !== undefined) writeFileSync(target, text);
        // ```
        if let Some(target) = argument_words.last() {
            let _written = write(target, text);
        }
    }
}

impl ProgramRunner for RecordingRunner {
    /// Run one logged step and write both streams to its log.
    /// What:
    ///  `run_step` records the call,
    ///  truncates or creates the owner-only log,
    ///  writes answer output there and performs any copied-file write.
    /// Why:
    ///  A failed step's kept file and refusal tail read that log.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runStepCommand(request);
    /// ```
    fn run_step(
        &mut self,
        request: &GuestStepCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Record the call and take its scripted answer.
        // Why: Stand-in calls are ordered across all runner methods.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = recordAndNext(request.program, request.argumentWords);
        // ```
        let answer: StandAnswer =
            self.next_call_answer(request.program.as_str(), request.argument_words.as_slice());
        // Build the log path with the shared POSIX joiner.
        // Why: The shared step command names the log relative to the run's folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const path = join(request.logDirectory, request.log);
        // ```
        let log_path: String =
            git_policy_cli_container_tests::guest_script_host_paths::join_posix(&[
                request.log_directory.clone(),
                request.log.clone(),
            ]);
        // Open and truncate the log with owner-only creation mode.
        // Why: Each call opens the log again as the shared step command does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = await open(path, 'w', 0o600);
        // ```
        let mut log_file = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(git_policy_cli_container_tests::guest_options_bounds::LOG_FILE_MODE)
            .open(log_path.as_str())
            .map_err(|error| return GuestScriptRefusal::plain(error.to_string()))?;
        // Write the answer's standard output to the log.
        // Why: The stand-in child inherited the opened log descriptor.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write(answer.stdout ?? '');
        // ```
        if !answer.stdout.is_empty() {
            let _written = log_file.write_all(answer.stdout.as_bytes());
        }
        // Write the answer's standard error to the same log.
        // Why: A refused command's tail quotes those lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stderr.write(answer.stderr ?? '');
        // ```
        if !answer.stderr.is_empty() {
            let _written = log_file.write_all(answer.stderr.as_bytes());
        }
        // Write a copied pull target when the answer asks for one.
        // Why: Completion reads the pulled file after `mvm pull`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (answer.copy_to_last) writeFileSync(lastArg, answer.copy_to_last);
        // ```
        self.write_last_argument(&answer, request.argument_words.as_slice());
        // Return the scripted exit status.
        // Why: Shared step handling judges failures and kept logs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.exit(answer.status);
        // ```
        return Ok(answer.status);
    }

    /// Run one quiet step and return its status.
    /// What:
    ///  `run_quiet` records the call and answer without a log or output.
    /// Why:
    ///  Launchers and file probes print nothing the driver reads.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runQuietStepCommand(request);
    /// ```
    fn run_quiet(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Record the quiet call and return its scripted status.
        // Why: Its status is the whole answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return answer.status;
        // ```
        let answer: StandAnswer =
            self.next_call_answer(request.program.as_str(), request.argument_words.as_slice());
        return Ok(answer.status);
    }

    /// Run one visible step and keep its output for the captured streams.
    /// What:
    ///  `run_visible` records the call and appends any scripted output to the driver streams.
    /// Why:
    ///  Recipe steps inherit the driver's own stdout and stderr.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runVisibleStepCommand(request);
    /// ```
    fn run_visible(
        &mut self,
        request: &GuestQuietCommandRequest,
    ) -> Result<i32, GuestScriptRefusal> {
        // Record the visible call and take its scripted answer.
        // Why: Visible recipe calls share the same program counter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = recordAndNext(request.program, request.argumentWords);
        // ```
        let answer: StandAnswer =
            self.next_call_answer(request.program.as_str(), request.argument_words.as_slice());
        // Append visible output to the driver streams.
        // Why: The child inherited the driver's standard streams.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // process.stdout.write(answer.stdout ?? ''); process.stderr.write(answer.stderr ?? '');
        // ```
        self.visible_stdout.push_str(answer.stdout.as_str());
        self.visible_stderr.push_str(answer.stderr.as_str());
        // Return the scripted status.
        // Why: The shared visible step reports nonzero statuses.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return answer.status;
        // ```
        return Ok(answer.status);
    }

    /// Run one host query and answer its captured streams and status.
    /// What:
    ///  `run_host` records the call and returns the scripted outcome record.
    /// Why:
    ///  Last-line and other host queries read standard output and status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await runGateCommand(request);
    /// ```
    fn run_host(
        &mut self,
        request: &GuestHostCommandRequest,
    ) -> Result<GuestHostCommandOutcome, GuestScriptRefusal> {
        // Record the host call and take its scripted answer.
        // Why: Host queries share the per-program answer counter.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = recordAndNext(request.program, request.args);
        // ```
        let answer: StandAnswer =
            self.next_call_answer(request.program.as_str(), request.args.as_slice());
        // Return the shared host outcome with the captured streams.
        // Why: Completion reads status and stdout through that record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { status, stdout, stderr, timedOut: false };
        // ```
        return Ok(GuestHostCommandOutcome {
            status: answer.status,
            stdout: answer.stdout,
            stderr: answer.stderr,
            timed_out: false,
            problem: None,
        });
    }
}

/// Collects the lines the whole-run reporter prints.
/// What:
///  `CollectingReporter` records standard output and error lines separately (sibling console output would not be comparable).
/// Why:
///  The captured corpus compares the exact lines printed by the lifecycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const lines = { stdout: [], stderr: [] };
/// ```
#[derive(Default)]
pub struct CollectingReporter {
    /// Printed standard output lines.
    stdout: Vec<String>,
    /// Printed standard error lines.
    stderr: Vec<String>,
}

impl CollectingReporter {
    /// All standard output lines joined as console output.
    /// What:
    ///  `stdout_text` returns each line with a trailing newline (sibling concatenation without newlines would lose line ends).
    /// Why:
    ///  `console.log` writes one newline per line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lines.stdout.map((line) => line + '\n').join('');
    /// ```
    pub fn stdout_text(&self) -> String {
        // Join each line with a newline.
        // Why: Every reporter call is one console line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.stdout.map((line) => `${line}\n`).join('');
        // ```
        let mut text: String = String::new();
        for line in &self.stdout {
            text.push_str(line.as_str());
            text.push('\n');
        }
        return text;
    }

    /// All standard error lines joined as console error output.
    /// What:
    ///  `stderr_text` returns each line with a trailing newline (sibling join without newline would change the text).
    /// Why:
    ///  `console.error` writes one newline per line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// lines.stderr.map((line) => line + '\n').join('');
    /// ```
    pub fn stderr_text(&self) -> String {
        // Join each line with a newline.
        // Why: Every reporter call is one console error line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.stderr.map((line) => `${line}\n`).join('');
        // ```
        let mut text: String = String::new();
        for line in &self.stderr {
            text.push_str(line.as_str());
            text.push('\n');
        }
        return text;
    }
}

impl GuestRunReporter for CollectingReporter {
    /// Record the kept-guest line.
    /// What:
    ///  `kept_guest` stores the captured keep line (sibling console write would bypass comparison).
    /// Why:
    ///  The line format matches the shared terminal reporter.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.log(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
    /// ```
    fn kept_guest(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Store the formatted keep line.
        // Why: The fixture compares exact output text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stdout.push(`${label}: --keep-guest kept '${chosen.name}' to inspect and destroy`);
        // ```
        self.stdout.push(format!(
            "{label}: --keep-guest kept '{}' to inspect and destroy",
            chosen.name
        ));
    }

    /// Record the creation-refusal line.
    /// What:
    ///  `no_guest_destroyed` stores the line printed when creation failed (sibling stderr write would bypass comparison).
    /// Why:
    ///  The fixture compares exact error lines.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
    /// ```
    fn no_guest_destroyed(
        &mut self,
        label: &str,
        chosen: &GuestChosen,
    ) {
        // Store the formatted no-guest line.
        // Why: The fixture compares exact error text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stderr.push(`${label}: no guest was destroyed, because this run did not create '${chosen.name}'`);
        // ```
        self.stderr.push(format!(
            "{label}: no guest was destroyed, because this run did not create '{}'",
            chosen.name
        ));
    }

    /// Record the destruction-also-failed line.
    /// What:
    ///  `destroy_also_failed` stores the refusal's name and message beside the guest name (sibling `Display` alone omits the class name).
    /// Why:
    ///  The shared terminal reporter prints the same line for a failed destruction after a work refusal.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// console.error(`git-policy guest run: destroying '${chosen.name}' also failed: ${String(destruction)}`);
    /// ```
    fn destroy_also_failed(
        &mut self,
        chosen: &GuestChosen,
        destruction: &GuestScriptRefusal,
    ) {
        // Store the formatted destruction failure line.
        // Why: The fixture compares exact error text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.stderr.push(`git-policy guest run: destroying '${chosen.name}' also failed: ${destruction.name}: ${destruction.message}`);
        // ```
        self.stderr.push(format!(
            "git-policy guest run: destroying '{}' also failed: {}: {}",
            chosen.name,
            destruction.name(),
            destruction.message()
        ));
    }
}
