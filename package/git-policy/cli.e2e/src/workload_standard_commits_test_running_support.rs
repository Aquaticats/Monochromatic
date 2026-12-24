//! What:
//!  The running handle and process-trait implementation of the native stand-in.
//! Why:
//!  Settlement gates,
//!  overlap counters and stand-in Git queries are implemented through the production worker interface.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // NativeRunning and ConcurrentWorkerProcess implementation
//! ```
/// What:
/// `ClaimSignal` is the gate a path claim waits on before it is released.
/// Why:
/// the running handle waits on an optional gate of this type before it settles.
use super::super::trace_claims::ClaimSignal;
/// What:
/// `STANDIN_HEAD` is the fixed commit id the stand-in answers for `rev-parse HEAD`.
/// Why:
/// the stand-in answers head queries with this exact id without a real commit.
use super::fixture_support::STANDIN_HEAD;
/// What:
/// `NativeProcessState` is the shared state record of the stand-in,
/// `NativeWorkerProcess` is the stand-in itself,
/// `ProcessKind` names add,
/// commit or other commands
/// and `effective_git_command` strips the wrapper prefixes from an argument list.
/// Why:
/// the running handle registers its settlement against this state and records its command kind.
use super::process_support::{
    NativeProcessState,
    NativeWorkerProcess,
    ProcessKind,
    effective_git_command,
};
/// What:
/// `ProcessOutcome` is the exit code,
/// signal,
/// streams and duration of one finished command;
/// its sibling a bare status code would lose the output and duration.
/// Why:
/// the running handle builds its settled outcome in this type.
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// What:
/// `ConcurrentWorkerProcess` is the process boundary the stand-in implements,
/// `ProcessSpec` is one command to start,
/// `RunningWorkerProcess` is the started handle and `WorkerFuture` is the boxed future each call answers with.
/// Why:
/// the stand-in implements the production worker interface so workloads run without spawning programs.
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// What:
/// `bytes_of_hex` decodes a hexadecimal path record back into bytes,
/// and `hex_of_bytes` encodes path bytes as hexadecimal;
/// their sibling a plain string path would lose the exact bytes commuting through Git.
/// Why:
/// the stand-in answers Git path queries with these encoded bytes.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::the_fields_of_a_record_with_a_path_as_hexadecimal_bytes::path_bytes_in_records::{
    bytes_of_hex,
    hex_of_bytes,
};
/// What:
/// `std::fs` gives plain functions to read the worktree files the stand-in stages;
/// its sibling `std::fs::File` would need manual buffering and closing.
/// Why:
/// the stand-in reads the file a `git add` call names.
use std::fs;
/// What:
/// `Path` is a borrowed filesystem path and `PathBuf` an owned growable one;
/// their sibling `String` would lose platform separator handling.
/// Why:
/// the stand-in joins and checks paths under its worktree.
use std::path::{
    Path,
    PathBuf,
};
/// What:
/// `Arc` shares the stand-in state and gates across threads,
/// `Mutex` guards that state,
/// `AtomicBool` is the lock-free settled flag and `Ordering` is the memory ordering its reads use;
/// their sibling `Rc`,
/// `RefCell` and a plain `bool` cannot be shared across threads.
/// Why:
/// several running handles settle on their own threads against one shared state.
use std::sync::{
    Arc,
    Mutex,
    atomic::{
        AtomicBool,
        Ordering,
    },
};
/// What:
/// `Duration` is a span of time used here for the stand-in's optional settlement delay;
/// its sibling a bare millisecond integer would lose the unit.
/// Why:
/// the stand-in sleeps for the delay this type names before it settles.
use std::time::Duration;
/// What:
/// `NativeRunning` is the started handle the stand-in answers for one command.
/// Why:
/// the workload settles and counts completion through this handle.
struct NativeRunning {
    /// Whether settlement has completed.
    settled: AtomicBool,
    /// Fixed outcome returned on settlement.
    outcome: ProcessOutcome,
    /// Optional gate that holds settlement.
    gate: Option<Arc<ClaimSignal>>,
    /// Optional delay in milliseconds before settlement.
    sleep_milliseconds: u64,
    /// Whether this process counts as an add,
    /// commit or other command.
    kind: ProcessKind,
    /// Shared overlap state.
    state: Arc<Mutex<NativeProcessState>>,
}

/// What:
///  Implementation of the running worker process trait.
/// Why:
///  The trace adapter settles attempts and checks connection through this handle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeRunning implements RunningWorkerProcess { ... }
/// ```
impl RunningWorkerProcess for NativeRunning {
    /// What:
    ///  Report whether settlement has completed.
    /// Why:
    ///  The handle uses one atomic flag for repeated settle calls.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.settled;
    /// ```
    fn is_settled(&self) -> bool {
        return self.settled.load(Ordering::SeqCst);
    }

    /// What:
    ///  Wait for the gate and delay then return the fixed outcome.
    /// Why:
    ///  Trace controls observe claim release before and after this settlement.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await gate?.done; await sleep(ms); return outcome;
    /// ```
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        return Box::pin(async move {
            // What: Return the outcome immediately when already settled.
            // Why: The attempt finisher calls settle again after the executor pre-settles.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (this.settled) return this.outcome;
            // ```
            if self.settled.load(Ordering::SeqCst) {
                return Ok(self.outcome.clone());
            }
            // What: Mark this add or commit as active and update its peak.
            // Why: Concurrency controls measure whether adds or commits overlapped.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state.activeAdds += 1; state.maxActiveAdds = Math.max(...);
            // ```
            {
                let mut state = self
                    .state
                    .lock()
                    .expect("the native process state lock is healthy");
                match self.kind {
                    ProcessKind::Add => {
                        state.active_adds += 1;
                        if state.active_adds > state.max_active_adds {
                            state.max_active_adds = state.active_adds;
                        }
                    }
                    ProcessKind::Commit => {
                        state.active_commits += 1;
                        if state.active_commits > state.max_active_commits {
                            state.max_active_commits = state.active_commits;
                        }
                    }
                    ProcessKind::Other => {}
                }
            }
            // What: Wait behind the configured gate when one exists.
            // Why: The test releases a specific attempt's landing through this signal.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await gate?.wait();
            // ```
            if let Some(gate) = &self.gate {
                gate.wait().await;
            }
            // What: Wait the configured delay when greater than zero.
            // Why: The delay gives another lane time to overlap this process.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (ms > 0) await sleep(ms);
            // ```
            if self.sleep_milliseconds > 0 {
                tokio::time::sleep(Duration::from_millis(self.sleep_milliseconds)).await;
            }
            // What: Leave the active set before reporting settlement.
            // Why: Peak overlap records whether another process was still active.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state.activeAdds -= 1;
            // ```
            {
                let mut state = self
                    .state
                    .lock()
                    .expect("the native process state lock is healthy");
                match self.kind {
                    ProcessKind::Add => {
                        state.active_adds -= 1;
                    }
                    ProcessKind::Commit => {
                        state.active_commits -= 1;
                        // Count the commit settlement so controls can assert every started commit ended.
                        // Why: The old trace control pins two starts and two ends.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // state.commitEnds += 1;
                        // ```
                        state.commit_ends = state.commit_ends.saturating_add(1);
                    }
                    ProcessKind::Other => {}
                }
            }
            // What: Remember that settlement completed.
            // Why: Repeated settle calls then return without waiting again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.settled = true;
            // ```
            self.settled.store(true, Ordering::SeqCst);
            // What: Return the fixed recorded outcome.
            // Why: Attempts and auxiliaries read exit code and streams from it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return this.outcome;
            // ```
            return Ok(self.outcome.clone());
        });
    }

    /// What:
    ///  Mark the process settled on a kill request.
    /// Why:
    ///  The trace workloads do not kill attempts,
    ///  but the trait requires the operation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// this.settled = true;
    /// ```
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async {
            self.settled.store(true, Ordering::SeqCst);
            return Ok(());
        });
    }
}

/// What:
///  Implementation of the worker process trait for the native stand-in.
/// Why:
///  Fixture replay and trace controls both drive the production worker interface.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeWorkerProcess implements ConcurrentWorkerProcess { ... }
/// ```
impl ConcurrentWorkerProcess for NativeWorkerProcess {
    /// What:
    ///  Record and start one command with configured fixture or trace behavior.
    /// Why:
    ///  The result settles through a handle that supports gates,
    ///  delays and fixed failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// async start(spec) { return handle; }
    /// ```
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            // What: Refuse wrapper starts when the missing-wrapper fixture control is active.
            // Why: The captured Node error is `could not start git` before the script runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (missingWrapper && spec.command === 'git') throw new FixtureCommandError('could not start git');
            // ```
            if self.fixture_missing_wrapper && spec.command.as_path() == Path::new("git") {
                return Err(String::from("could not start git"));
            }
            // What: Record this invocation before deciding its outcome.
            // Why: Invocation comparisons include every call that reached the process boundary.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state.invocations.push(spec);
            // ```
            self.record(spec);
            // What: Skip leading config options to find the effective subcommand.
            // Why: Trace seed commits disable hooks with leading `-c` pairs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const [command, rest] = effectiveCommand(spec.args);
            // ```
            let (command, rest) = effective_git_command(spec.args.as_slice());
            // What: Start with a successful empty outcome.
            // Why: Most commands in fixture and trace controls exit zero with no output.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const outcome = { exitCode: 0, stdout: '', stderr: '', durationMs: 0 };
            // ```
            let mut outcome = ProcessOutcome {
                exit_code: 0.0,
                signal: None,
                stdout: String::new(),
                stderr: String::new(),
                duration_ms: 0.0,
            };
            // What: Set defaults for process kind,
            //  delay and settle gate.
            // Why: Only add and commit commands carry overlap or gated settlement.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let kind = 'other'; let sleepMs = 0; let gate = undefined;
            // ```
            let mut kind: ProcessKind = ProcessKind::Other;
            let mut sleep_milliseconds: u64 = 0;
            let mut gate: Option<Arc<ClaimSignal>> = None;
            // What: Read the optional attempt token from the child environment.
            // Why: Wrapper commit attempts identify themselves with E2E_TOKEN.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const token = spec.env.E2E_TOKEN;
            // ```
            let token: Option<String> = spec.env.get("E2E_TOKEN").cloned();
            // What: Branch on the effective Git subcommand.
            // Why: Each command has its captured exit,
            //  output and recording behavior.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // switch (command) { ... }
            // ```
            match command {
                "rev-parse" => {
                    // What: Answer the stand-in head object name.
                    // Why: Attempt launch records this fixed stand-in head before starting Git.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // outcome.stdout = STANDIN_HEAD + '\n';
                    // ```
                    outcome.stdout = format!("{STANDIN_HEAD}\n");
                }
                "add" => {
                    // What: Mark this process as an add and remember its path start count.
                    // Why: Failed-add controls count starts and staging controls measure add overlap.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // kind = 'add'; state.addStarts.set(target, (state.addStarts.get(target) ?? 0) + 1);
                    // ```
                    kind = ProcessKind::Add;
                    sleep_milliseconds = self.add_sleep_milliseconds;
                    let target: String = rest.last().cloned().unwrap_or_default();
                    {
                        let mut state = self
                            .state
                            .lock()
                            .expect("the native process state lock is healthy");
                        let count: usize =
                            state.add_starts.get(target.as_str()).copied().unwrap_or(0);
                        state.add_starts.insert(target.clone(), count + 1);
                    }
                    // What: Make the configured failing add path exit 128.
                    // Why: The failed-add control checks the recorded failure without retry.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (self.failAddPath === target) { outcome.exitCode = 128; outcome.stderr = ...; }
                    // ```
                    if self.fail_add_path.as_deref() == Some(target.as_str()) {
                        outcome.exit_code = 128.0;
                        outcome.stderr = String::from(
                            "fatal: Unable to create '/repo/.git/index.lock': File exists.\n",
                        );
                    }
                }
                "commit" => {
                    // What: Mark this process as a commit and record its token.
                    // Why: Claim controls wait for named commit attempts to start and settle.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // kind = 'commit'; state.commitStarts.push(token); gate = self.settleGates.get(token);
                    // ```
                    kind = ProcessKind::Commit;
                    sleep_milliseconds = self.commit_sleep_milliseconds;
                    let recorded_token: String = token.clone().unwrap_or_default();
                    {
                        let mut state = self
                            .state
                            .lock()
                            .expect("the native process state lock is healthy");
                        state.commit_starts.push(recorded_token);
                    }
                    if let Some(token_text) = &token {
                        gate = self.settle_gates.get(token_text).cloned();
                    }
                    // What: Make wrapper commits fail when the planted fixture control is active.
                    // Why: The control distinguishes a wrapper failure from a real-Git seed failure.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (self.fixtureFailWrapperCommit && token !== undefined) { outcome.exitCode = 128; ... }
                    // ```
                    if self.fixture_fail_wrapper_commit && token.is_some() {
                        outcome.exit_code = 128.0;
                        outcome.stderr = String::from("planted wrapper commit failure\n");
                    }
                    // What: Make wrapper commits exit 1 as a replay conflict naming a selected path.
                    // Why: Concurrent trace replay accepts that finding while the other workloads reject it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (self.conflictAllCommits && token) { outcome.exitCode = 1; outcome.stderr = `{"code":"concurrent-commit/replay-conflict","message":"${selected}"}\n`; }
                    // ```
                    if self.conflict_all_commits && token.is_some() {
                        let selected: String = spec.args.last().cloned().unwrap_or_default();
                        outcome.exit_code = 1.0;
                        outcome.stderr = format!(
                            "{{\"code\":\"concurrent-commit/replay-conflict\",\"message\":\"{selected}\"}}\n"
                        );
                    }
                }
                "push" => {}
                _ => {
                    // What: Fail an unknown subcommand with the stand-in diagnostic.
                    // Why: The captured stand-in refuses commands it does not model.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // outcome.exitCode = 1; outcome.stderr = `fake git: unknown ${args.join(' ')}\n`;
                    // ```
                    outcome.exit_code = 1.0;
                    outcome.stderr = format!("fake git: unknown {}\n", spec.args.join(" "));
                }
            }
            // What: Apply the fixture real-Git failure switch to a matching subcommand.
            // Why: Captured rejection cases fail seed commit or push with exit 128.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (self.fixtureFailRealGit === command) { outcome.exitCode = 128; outcome.stderr = 'planted realGit failure\n'; outcome.stdout = ''; }
            // ```
            if self.fixture_fail_realgit.as_deref() == Some(command) {
                outcome.exit_code = 128.0;
                outcome.stderr = String::from("planted realGit failure\n");
                outcome.stdout = String::new();
            }
            // What: Wrap the outcome in a running handle sharing the state and gate.
            // Why: Settlement may be held until the test releases the gate.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new NativeRunning({ settled: false, outcome, gate, sleepMs, kind, state });
            // ```
            let running = NativeRunning {
                settled: AtomicBool::new(false),
                outcome,
                gate,
                sleep_milliseconds,
                kind,
                state: Arc::clone(&self.state),
            };
            return Ok(Box::new(running) as Box<dyn RunningWorkerProcess>);
        });
    }

    /// What:
    ///  Answer a checked text query with deterministic stand-in output.
    /// Why:
    ///  Attempt head reads and index listings use the checked-output boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// checkedOutput(spec)
    /// ```
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        return Box::pin(async move {
            // What: Record this query as a process invocation.
            // Why: Captured rows include real-Git queries beside wrapper commands.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state.invocations.push(spec);
            // ```
            self.record(spec);
            // What: Answer `rev-parse HEAD` with the fixed stand-in object name.
            // Why: Attempt launch stores this head before starting the wrapper commit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (args[0] === 'rev-parse' && args[1] === 'HEAD') return STANDIN_HEAD + '\n';
            // ```
            if spec.args.len() == 2 && spec.args[0] == "rev-parse" && spec.args[1] == "HEAD" {
                return Ok(format!("{STANDIN_HEAD}\n"));
            }
            // What: Answer index stage listing from the current worktree file.
            // Why: Index capture reads stage-zero entries for the selected paths.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (args[0] === 'ls-files') { ... }
            // ```
            if spec.args.len() >= 4 && spec.args[0] == "ls-files" {
                let target: &str = spec.args.last().expect("ls-files names a path").as_str();
                let full: PathBuf = spec.cwd.join(target);
                match fs::metadata(full.as_path()) {
                    Ok(metadata) if metadata.is_file() => {
                        let oid: String = hex_of_bytes(target.as_bytes());
                        return Ok(format!("100644 {oid} 0\t{target}\0"));
                    }
                    _ => return Ok(String::new()),
                }
            }
            // What: Refuse a query the stand-in does not model.
            // Why: Unexpected real-Git work must fail loudly in tests.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`unexpected checked_output ${args.join(' ')}`);
            // ```
            return Err(format!("unexpected checked_output {}", spec.args.join(" ")));
        });
    }

    /// What:
    ///  Answer a binary query for an index blob from the worktree file.
    /// Why:
    ///  Index capture reads the staged blob bytes through the read-bytes boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBytes(spec)
    /// ```
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async move {
            // What: Record this binary query as a process invocation.
            // Why: Captured rows include cat-file reads in their invocation list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // state.invocations.push(spec);
            // ```
            self.record(spec);
            // What: Decode the stand-in blob object name for cat-file.
            // Why: The stand-in names objects by the hexadecimal spelling of the worktree path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (args[0] === 'cat-file' && args[1] === 'blob') { ... }
            // ```
            if spec.args.len() == 3 && spec.args[0] == "cat-file" && spec.args[1] == "blob" {
                let Some(decoded) = bytes_of_hex(spec.args[2].as_str()) else {
                    return Err(String::from("the stand-in blob name is not hexadecimal"));
                };
                let target: String =
                    String::from_utf8(decoded).map_err(|error| return error.to_string())?;
                let bytes: Vec<u8> = fs::read(spec.cwd.join(target.as_str()))
                    .map_err(|error| return error.to_string())?;
                return Ok(bytes);
            }
            // What: Refuse a binary query the stand-in does not model.
            // Why: Unexpected binary reads must fail loudly in tests.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`unexpected read_bytes ${args.join(' ')}`);
            // ```
            return Err(format!("unexpected read_bytes {}", spec.args.join(" ")));
        });
    }
}
