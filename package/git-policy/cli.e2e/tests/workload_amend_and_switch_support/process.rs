//! What:
//!  A sterile worker process stand-in for captured amend and switch workload cases.
//! Why:
//!  The fixtures need deterministic wrapper and real-Git outcomes without a live service
//!  or a real child process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const process = { start, readBytes, checkedOutput };
//! ```

use super::config::ReplayConfig;
use super::recorder::InvocationRecorder;
use super::running::ReplayRunning;
use git_policy_cli_e2e::concurrent_report_ledger_model::ProcessOutcome;
use git_policy_cli_e2e::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;

/// What:
///  A process stand-in driven by captured case controls.
/// Why:
///  It records every started command and returns deterministic scripted outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { recorder, config }
/// ```
pub(crate) struct ReplayProcess {
    /// Shared invocation recorder.
    recorder: Arc<InvocationRecorder>,
    /// Captured case controls.
    config: ReplayConfig,
}

/// Construction and scripted outcomes for the replay process.
impl ReplayProcess {
    /// What:
    ///  Build a replay process with shared recorder and case controls.
    /// Why:
    ///  Tests share the recorder with the simulated amend reader.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new ReplayProcess({ recorder, ...config });
    /// ```
    pub(crate) fn new(
        recorder: Arc<InvocationRecorder>,
        config: ReplayConfig,
    ) -> Self {
        // What: Store the recorder and captured controls.
        // Why: Every method reads these fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { recorder, config };
        // ```
        return Self { recorder, config };
    }

    /// What:
    ///  Build a settled outcome with given exit code and streams.
    /// Why:
    ///  Scripted calls share one outcome shape.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { exitCode, stdout, stderr, durationMs: 0 }
    /// ```
    fn outcome(
        exit_code: f64,
        stdout: String,
        stderr: String,
    ) -> ProcessOutcome {
        // What: Build an outcome with zero duration.
        // Why: Timing is not part of the captured oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { exitCode, stdout, stderr, durationMs: 0 };
        // ```
        return ProcessOutcome {
            exit_code,
            signal: None,
            stdout,
            stderr,
            duration_ms: 0.0,
        };
    }

    /// What:
    ///  Record one specification and return a settled running handle.
    /// Why:
    ///  Every scripted start logs its command and settles with its outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// record(spec); return { outcome };
    /// ```
    fn settled(
        &self,
        spec: &ProcessSpec,
        outcome: ProcessOutcome,
    ) -> Box<dyn RunningWorkerProcess> {
        // What: Append this specification to the shared log.
        // Why: The test compares every command afterward.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.recorder.record(spec);
        // ```
        self.recorder.record(spec);
        // What: Return a handle already settled with the outcome.
        // Why: The workload awaits the outcome through this handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new ReplayRunning(outcome);
        // ```
        return Box::new(ReplayRunning::new(outcome));
    }

    /// What:
    ///  Answer one wrapper command specification.
    /// Why:
    ///  Wrapper commits,
    ///  staging and branch switch have deterministic captured outcomes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (spec.command === 'git') { ... }
    /// ```
    async fn start_wrapper(
        &self,
        spec: &ProcessSpec,
    ) -> Result<Box<dyn RunningWorkerProcess>, String> {
        // What: Read the wrapper subcommand word.
        // Why: Each subcommand selects one scripted outcome.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = spec.args[0] ?? '';
        // ```
        let command: &str = match spec.args.first() {
            Some(word) => word.as_str(),
            None => "",
        };
        if command == "add" {
            // What: Answer the staging wrapper command with success.
            // Why: The captured `add partial.txt` exits zero.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { exitCode: 0, stdout: '', stderr: '' };
            // ```
            return Ok(self.settled(spec, Self::outcome(0.0, String::new(), String::new())));
        }
        if command == "switch" {
            // What: Answer the wrapper switch with the captured refusal.
            // Why: The wrapper refuses to switch while tracked files are modified.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { exitCode: 1, stderr: 'e2e wrapper refused...' };
            // ```
            return Ok(self.settled(
                spec,
                Self::outcome(
                    1.0,
                    String::new(),
                    String::from(
                        "e2e wrapper refused the branch switch while tracked files were modified\n",
                    ),
                ),
            ));
        }
        if command != "commit" {
            // What: Reject an unexpected wrapper command.
            // Why: A new wrapper call must not pass silently.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`unexpected wrapper command: ${spec.args.join(' ')}`);
            // ```
            return Err(format!(
                "unexpected wrapper command: {}",
                spec.args.join(" ")
            ));
        }
        // What: Read the commit arguments as searchable text.
        // Why: Captured refusal and mode checks use the full argument vector.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const joined = spec.args.join(' ');
        // ```
        let joined: String = spec.args.join(" ");
        if let Some(pattern) = self.config.wrapper_fail_on.as_deref()
            && joined.contains(pattern)
        {
            // What: Answer the captured wrapper refusal with exit 7.
            // Why: Failure cases must propagate this exact outcome.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { exitCode: 7, stderr: `e2e wrapper refused ${pattern}\n` };
            // ```
            return Ok(self.settled(
                spec,
                Self::outcome(
                    7.0,
                    String::new(),
                    format!("e2e wrapper refused {pattern}\n"),
                ),
            ));
        }
        if self.config.branch_held {
            // What: Read the token and marker directory from the attempt environment.
            // Why: The held commit marks `editor-open` before the scenario waits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const token = spec.env.E2E_TOKEN;
            // ```
            let token: String = match spec.env.get("E2E_TOKEN") {
                Some(value) => value.clone(),
                None => String::from("untokened"),
            };
            let markers: &Path = match spec.env.get("E2E_MARKER_DIR") {
                Some(value) => Path::new(value.as_str()),
                None => Path::new("/nonexistent"),
            };
            // What: Write the editor-open marker file.
            // Why: The marker wait observes this file as arrival.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // writeFile(join(markers, `${token}.editor-open`), '');
            // ```
            let marker: PathBuf = markers.join(format!("{token}.editor-open"));
            fs::write(marker.as_path(), "").map_err(|error| return error.to_string())?;
            // What: Settle with the captured branch-change refusal.
            // Why: The held commit must not land on the switched branch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return { exitCode: 1, stderr: 'e2e wrapper refused...' };
            // ```
            return Ok(self.settled(
                spec,
                Self::outcome(
                    1.0,
                    String::new(),
                    String::from(
                        "e2e wrapper refused the commit because the checked-out branch changed\n",
                    ),
                ),
            ));
        }
        if let Some(barrier) = self.config.barrier.as_ref() {
            // What: Wait until every concurrent wrapper commit arrived.
            // Why: The fixture keeps the four-party race deterministic.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await barrier.wait();
            // ```
            barrier.wait().await;
        }
        // What: Answer a captured successful commit with empty streams.
        // Why: Quiet commits exit zero with no output.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { exitCode: 0, stdout: '', stderr: '' };
        // ```
        return Ok(self.settled(spec, Self::outcome(0.0, String::new(), String::new())));
    }

    /// What:
    ///  Answer one real-Git command specification.
    /// Why:
    ///  Setup and observation reads use captured object names and refusal injection.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (spec.command === realGit) { ... }
    /// ```
    fn start_real_git(
        &self,
        spec: &ProcessSpec,
    ) -> Box<dyn RunningWorkerProcess> {
        // What: Read the real-Git arguments as searchable text.
        // Why: Failure injection matches an argument substring from the case.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const joined = spec.args.join(' ');
        // ```
        let joined: String = spec.args.join(" ");
        if let Some(pattern) = self.config.fail_on.as_deref()
            && joined.contains(pattern)
        {
            // What: Answer the captured real-Git refusal.
            // Why: The workload must propagate the command failure.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return settled({ exitCode: 128, stderr: `fatal: capture refused ${pattern}\n` });
            // ```
            return self.settled(
                spec,
                Self::outcome(
                    128.0,
                    String::new(),
                    format!("fatal: capture refused {pattern}\n"),
                ),
            );
        }
        // What: Answer head and side tip reads with fixed object names.
        // Why: Setup commands read `rev-parse HEAD` and observation reads the side tip.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stdout = args[0] === 'rev-parse' ? fixedOid + '\n' : '';
        // ```
        let stdout: String = if spec.args == ["rev-parse", "HEAD"] {
            format!("{}\n", self.config.base_oid)
        } else if spec.args == ["rev-parse", "refs/heads/side"] {
            format!("{}\n", self.config.side_oid)
        } else {
            String::new()
        };
        // What: Answer every other real-Git setup command with success.
        // Why: Commit,
        // push,
        // branch and switch setup only need exit zero here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return settled({ exitCode: 0, stdout, stderr: '' });
        // ```
        return self.settled(spec, Self::outcome(0.0, stdout, String::new()));
    }
}

/// Process boundary behavior for the replay stand-in.
impl ConcurrentWorkerProcess for ReplayProcess {
    /// What:
    ///  Record and answer one command start.
    /// Why:
    ///  The workload starts wrapper commits and auxiliary commands here,
    ///  and the repository runner adapter forwards real-Git commands here.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// start(spec) { record(spec); return await scripted(spec); }
    /// ```
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            // What: Classify the command by its program path.
            // Why: Wrapper commands use `git` while real Git uses the repository program path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return spec.command === 'git' ? this.startWrapper(spec) : this.startRealGit(spec);
            // ```
            if spec.command.as_os_str() == "git" {
                return self.start_wrapper(spec).await;
            }
            return Ok(self.start_real_git(spec));
        });
    }

    /// What:
    ///  Record and answer one checked real-Git text query.
    /// Why:
    ///  Attempt launch reads `HEAD` and index capture reads `ls-files --stage`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// checkedOutput(spec) { record(spec); return scriptedStdout; }
    /// ```
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        return Box::pin(async move {
            // What: Record the query before returning its answer.
            // Why: The captured invocation list includes these reads.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.recorder.record(spec);
            // ```
            self.recorder.record(spec);
            if spec.args == ["rev-parse", "HEAD"] {
                // What: Answer HEAD with the fixed base object name.
                // Why: Attempt records capture this name before start.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return `${baseOid}\n`;
                // ```
                return Ok(format!("{}\n", self.config.base_oid));
            }
            if spec.args
                == [
                    "ls-files",
                    "--stage",
                    "-z",
                    "--",
                    "partial.txt",
                ]
            {
                // What: Answer the index listing with one stage-zero entry.
                // Why: Index capture splits mode,
                // object ID and stage from this record.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return `100644 ${stagedOid} 0\tpartial.txt\0`;
                // ```
                return Ok(format!(
                    "100644 {} 0\tpartial.txt\0",
                    self.config.staged_oid
                ));
            }
            // What: Refuse an unscripted checked query.
            // Why: A new query needs an explicit stand-in answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`unexpected checked output: ${spec.args.join(' ')}`);
            // ```
            return Err(format!(
                "unexpected checked output: {}",
                spec.args.join(" ")
            ));
        });
    }

    /// What:
    ///  Record and answer one exact real-Git byte read.
    /// Why:
    ///  Index capture reads staged blob bytes through this method.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// readBytes(spec) { record(spec); return stagedBytes; }
    /// ```
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async move {
            // What: Record the byte query before returning its bytes.
            // Why: The captured invocation list includes `cat-file blob`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.recorder.record(spec);
            // ```
            self.recorder.record(spec);
            if spec.args.first().map(String::as_str) == Some("cat-file")
                && spec.args.get(1).map(String::as_str) == Some("blob")
            {
                // What: Return the exact staged blob bytes supplied by the test.
                // Why: The ledger digest and index capture compare those bytes.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return stagedBytes;
                // ```
                return Ok(self.config.staged_bytes.clone());
            }
            // What: Refuse an unscripted byte query.
            // Why: A new query needs an explicit stand-in answer.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw new Error(`unexpected byte query: ${spec.args.join(' ')}`);
            // ```
            return Err(format!(
                "unexpected byte query: {}",
                spec.args.join(" ")
            ));
        });
    }
}
