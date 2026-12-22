//! What:
//!  Wrapper and real-Git responses for the workload recording process stand-in.
//! Why:
//!  Each captured mode selects deterministic exits,
//!  streams,
//!  head ids and editor marker behavior without starting a real program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // inert stand-in program bodies that answer from a mode file
//! ```

/// Import the parent stand-in mode and process record.
/// What:
///     `StandinMode` selects behavior and `WorkloadRecordingProcess` holds the mode.
/// Why:
///     The answers read the mode selected for the captured case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.mode
/// ```
use super::{
    StandinMode,
    WorkloadRecordingProcess,
};
/// Import the captured outcome record.
/// What:
///     `ProcessOutcome` holds exit code,
///     signal,
///     streams and duration of one settled process.
/// Why:
///     Every stand-in response is returned through this shared record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessOutcome = { exitCode; signal?; stdout; stderr; durationMs };
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// Import the worker process specification and running trait.
/// What:
///     `ProcessSpec` carries one exact command and `RunningWorkerProcess` is the returned handle.
/// Why:
///     The parent trait implementation delegates each wrapper start here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { start(spec): RunningProcess }
/// ```
use crate::concurrent_worker_process::{
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// Import filesystem functions.
/// What:
///     `fs::write` creates the editor marker and `fs::read_dir` looks for a release file.
/// Why:
///     The editor barrier and release-sensitive head answers use these folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { writeFileSync, readdirSync } from 'node:fs';
/// ```
use std::fs;
/// Import path types.
/// What:
///     `Path` and `PathBuf` name marker and program paths.
/// Why:
///     Marker and error text construction need owned and borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string;
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  Fixed first head id the stand-in real Git answers.
/// Why:
///  Head reads before release must be deterministic across runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEAD_ONE = '1111111111111111111111111111111111111111';
/// ```
const HEAD_ONE: &str = "1111111111111111111111111111111111111111";

/// What:
///  Fixed moved head id the stand-in real Git answers after release.
/// Why:
///  The head-moves case proves a changed branch is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEAD_TWO = '2222222222222222222222222222222222222222';
/// ```
const HEAD_TWO: &str = "2222222222222222222222222222222222222222";

/// What:
///  Fixed staged blob id that differs from the worktree blob id.
/// Why:
///  The staged-lost case proves a changed index entry is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HEAD_LOST = '3333333333333333333333333333333333333333';
/// ```
const HEAD_LOST: &str = "3333333333333333333333333333333333333333";

/// What:
///  One JSONL head-moved finding line.
/// Why:
///  Fast failure requires exactly this one decodable policy event.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '{"schemaVersion":1,"sequence":0,"type":"core-finding","code":"concurrent-commit/head-moved"}\n'
/// ```
const HEAD_MOVED_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"core-finding\",\"code\":\"concurrent-commit/head-moved\"}\n";

/// What:
///  One JSONL transaction-failed finding line.
/// Why:
///  The bad-failures case proves an unexpected finding is reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'error detail\n{"schemaVersion":1,"sequence":0,"type":"core-finding","code":"concurrent-commit/transaction-failed"}\n'
/// ```
const BAD_FAILURE_STDERR: &str = "error detail\n{\"schemaVersion\":1,\"sequence\":0,\"type\":\"core-finding\",\"code\":\"concurrent-commit/transaction-failed\"}\n";

/// What:
///  Build one captured outcome with no signal and zero duration.
/// Why:
///  Every stand-in answer uses the same normalized timing fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { exitCode, stdout, stderr, durationMs: 0 }
/// ```
fn outcome_of(
    exit_code: f64,
    stdout: &str,
    stderr: &str,
) -> ProcessOutcome {
    return ProcessOutcome {
        exit_code,
        signal: None,
        stdout: stdout.to_owned(),
        stderr: stderr.to_owned(),
        duration_ms: 0.0,
    };
}

/// What:
///  One stand-in running handle with its settled flag and outcome.
/// Why:
///  The barrier reads settlement during its wait and attempt finish reads the outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { settled: boolean; outcome: ProcessOutcome }
/// ```
struct StandingRunning {
    /// Whether the process reports itself settled.
    settled: bool,
    /// Outcome returned on settlement.
    outcome: ProcessOutcome,
}

/// What:
///  Implementation of the running process boundary for the stand-in.
/// Why:
///  Workloads await the same running handle shape as production.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { isSettled() { return settled; }, outcome: Promise.resolve(outcome) }
/// ```
impl RunningWorkerProcess for StandingRunning {
    /// What:
    ///  Report whether this stand-in settled.
    /// Why:
    ///  A held commit reports unsettled until its marker is observed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// running.isSettled()
    /// ```
    fn is_settled(&self) -> bool {
        return self.settled;
    }

    /// What:
    ///  Return the configured settled outcome.
    /// Why:
    ///  Attempt records keep these exit facts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await running.outcome
    /// ```
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        let settled: ProcessOutcome = self.outcome.clone();
        return Box::pin(async move {
            return Ok(settled);
        });
    }

    /// What:
    ///  Accept a kill without changing the configured outcome.
    /// Why:
    ///  These workload cases never kill a process.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// running.killGroup()
    /// ```
    fn kill(&self) -> WorkerFuture<'_, ()> {
        return Box::pin(async {
            return Ok(());
        });
    }
}

/// What:
///  Whether any editor release marker exists in the marker directory.
/// Why:
///  The head-moves and head-read-fails cases branch on the release file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readdirSync(markerDir).some((name) => name.endsWith('.editor.release'))
/// ```
fn editor_released(marker_dir: &Path) -> bool {
    let entries = match fs::read_dir(marker_dir) {
        Ok(found) => found,
        Err(_error) => return false,
    };
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(".editor.release") {
            return true;
        }
    }
    return false;
}

/// What:
///  Build one error message in the captured checked-command shape.
/// Why:
///  Rejected queries carry the program,
///  arguments and captured standard error exactly as the worker boundary does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${command} ${args.join(' ')} exited 128\n${stderr}${stdout}`
/// ```
fn command_error(
    spec: &ProcessSpec,
    stderr: &str,
) -> String {
    return format!(
        "{} {} exited 128\n{stderr}",
        spec.command.display(),
        spec.args.join(" ")
    );
}

/// What:
///  Report whether a worker label has an odd numeric index.
/// Why:
///  The burst-even mode lands even workers and fails odd workers fast.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const match = /^w(\d+)$/.exec(label); match !== null && Number(match[1]) % 2 === 1
/// ```
fn odd_worker_label(label: &str) -> bool {
    let rest: &str = match label.strip_prefix('w') {
        Some(found) => found,
        None => return false,
    };
    return match rest.parse::<u32>() {
        Ok(index) => index % 2 == 1,
        Err(_parse) => false,
    };
}

/// What:
///  Answer one wrapper start from the mode.
/// Why:
///  Wrapper add and commit outcomes and the editor marker drive each case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // wrapper stand-in: add, commit, held editor marker and JSONL finding
/// ```
impl WorkloadRecordingProcess {
    /// What:
    ///  Answer one real-Git checked query from the mode.
    /// Why:
    ///  Head,
    ///  stage inspection and hashing answers decide the captured expectations.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if (args[0] === 'rev-parse' && args[1] === 'HEAD') ...
    /// ```
    pub(super) fn answer_real_git(
        &self,
        spec: &ProcessSpec,
    ) -> Result<String, String> {
        let first: &str = spec.args.first().map(String::as_str).unwrap_or("");
        let second: &str = spec.args.get(1).map(String::as_str).unwrap_or("");
        if first == "rev-parse" && second == "HEAD" {
            let marker_dir: PathBuf = match spec.env.get("E2E_MARKER_DIR") {
                Some(text) => PathBuf::from(text),
                None => PathBuf::from(""),
            };
            let released: bool = editor_released(marker_dir.as_path());
            if self.mode == StandinMode::RealGitFails
                || (self.mode == StandinMode::HeadReadFails && released)
            {
                return Err(command_error(spec, "fatal: no head\n"));
            }
            if self.mode == StandinMode::HeadMoves && released {
                return Ok(format!("{HEAD_TWO}\n"));
            }
            return Ok(format!("{HEAD_ONE}\n"));
        }
        if first == "ls-files" && second == "--stage" {
            let path: &str = spec.args.last().map(String::as_str).unwrap_or("");
            if self.mode == StandinMode::IndexQueryFails && path == "staged-0.txt" {
                return Err(command_error(spec, "fatal: bad index\n"));
            }
            let oid: &str = if self.mode == StandinMode::StagedLost {
                HEAD_LOST
            } else {
                HEAD_TWO
            };
            return Ok(format!("100644 {oid} 0\t{path}\n"));
        }
        if first == "hash-object" {
            return Ok(format!("{HEAD_TWO}\n"));
        }
        return Err(format!(
            "unexpected real-git query: {}",
            spec.args.join(" ")
        ));
    }

    /// What:
    ///  Answer one wrapper start from the mode.
    /// Why:
    ///  Wrapper add and commit outcomes and the editor marker drive each case.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// // wrapper stand-in: add, commit, held editor marker and JSONL finding
    /// ```
    pub(super) fn answer_wrapper(
        &self,
        spec: &ProcessSpec,
    ) -> Result<Box<dyn RunningWorkerProcess>, String> {
        let first: &str = spec.args.first().map(String::as_str).unwrap_or("");
        if first == "add" {
            let outcome: ProcessOutcome = if self.mode == StandinMode::AddsFail {
                outcome_of(128.0, "", "fatal: add failed\n")
            } else {
                outcome_of(0.0, "", "")
            };
            return Ok(Box::new(StandingRunning {
                settled: true,
                outcome,
            }));
        }
        if first != "commit" {
            return Err(format!(
                "unexpected wrapper command: {}",
                spec.args.join(" ")
            ));
        }
        let token: String = spec.env.get("E2E_TOKEN").cloned().unwrap_or_default();
        let label: String = token.strip_prefix("E2E-TOKEN-").unwrap_or("").to_owned();
        if spec.env.contains_key("GIT_EDITOR") {
            if self.mode == StandinMode::NoMarker {
                return Ok(Box::new(StandingRunning {
                    settled: true,
                    outcome: outcome_of(1.0, "", HEAD_MOVED_LINE),
                }));
            }
            let marker_dir: String = spec.env.get("E2E_MARKER_DIR").cloned().unwrap_or_default();
            let marker: PathBuf = PathBuf::from(marker_dir).join(format!("{token}.editor"));
            if let Err(error) = fs::write(marker.as_path(), "") {
                return Err(format!("write editor marker: {error}"));
            }
            return Ok(Box::new(StandingRunning {
                settled: false,
                outcome: outcome_of(1.0, "", HEAD_MOVED_LINE),
            }));
        }
        let outcome: ProcessOutcome = match self.mode {
            StandinMode::CommitsFail => outcome_of(1.0, "nothing to commit\n", "boom\n"),
            StandinMode::WinnerFails if label == "winner" => outcome_of(1.0, "", "winner failed\n"),
            StandinMode::BadFailures => outcome_of(1.0, "", BAD_FAILURE_STDERR),
            StandinMode::BurstEven => {
                if odd_worker_label(label.as_str()) {
                    outcome_of(1.0, "", HEAD_MOVED_LINE)
                } else {
                    outcome_of(0.0, "", "")
                }
            }
            _ => outcome_of(0.0, "", ""),
        };
        return Ok(Box::new(StandingRunning {
            settled: true,
            outcome,
        }));
    }
}
