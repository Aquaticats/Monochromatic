//! What:
//!  Recording worker process stand-in and disposable directory helpers for prepared barrier controls.
//! Why:
//!  The start and release controls share one deterministic process boundary,
//!  file materializer and sorted directory listing without spawning a real process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // inert wrapper and real-Git stand-ins recording arguments, directory and environment
//! ```

use super::{
    PHASE_SIGNAL_VARIABLE,
    PREPARED_PHASE,
    marker_name,
};
use crate::concurrent_report_ledger_model::ProcessOutcome;
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
use crate::concurrent_worker_test_support::{
    normalize_path,
    normalize_root,
};
use crate::scenario_arrival_barrier_reference_fixtures::{
    CapturedCall,
    StartCase,
};
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Mutex;

/// What:
///  A started stand-in process with its settled flag and captured outcome.
/// Why:
///  Prepared barrier start controls need deterministic arrivals without spawning a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { settled: boolean; outcome: ProcessOutcome }
/// ```
struct FakeRunning {
    /// Whether the process has settled.
    settled: bool,
    /// Settled outcome returned by the process handle.
    outcome: ProcessOutcome,
}

/// What:
///  Implementation of the running process boundary for the stand-in.
/// Why:
///  The barrier reads settlement during its marker wait and finish reads the outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { isSettled() { return settled; }, outcome: Promise.resolve(outcome) }
/// ```
impl RunningWorkerProcess for FakeRunning {
    /// What:
    ///  Report whether the stand-in settled.
    /// Why:
    ///  A running stand-in lets the marker exist first while a settled one ends the wait.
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
    ///  The finished attempt records these exit facts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await running.outcome
    /// ```
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        let outcome: ProcessOutcome = self.outcome.clone();
        return Box::pin(async move {
            return Ok(outcome);
        });
    }

    /// What:
    ///  Accept a kill without changing another control's outcome.
    /// Why:
    ///  The start cases do not kill their stand-in.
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
///  Recording worker process stand-in for prepared barrier cases.
/// Why:
///  It records launch specifications,
///  answers the head query and writes the marker file for marker cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // inert wrapper and real-Git stand-ins recording arguments, directory and environment
/// ```
pub(super) struct ArrivalTestProcess {
    /// Head answer returned by the real Git stand-in.
    pub(super) head: String,
    /// Whether the real Git stand-in refuses the head query.
    pub(super) real_git_fails: bool,
    /// Behavior word selecting marker,
    /// settled or failed stand-in behavior.
    pub(super) mode: String,
    /// Recorded process specifications in call order.
    pub(super) invocations: Mutex<Vec<ProcessSpec>>,
}

/// Methods that record and normalize stand-in invocations.
impl ArrivalTestProcess {
    /// What:
    ///  Clone one specification into the recorded list.
    /// Why:
    ///  The test compares wrapper and real-Git invocations after the call returns.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// invocations.push(spec);
    /// ```
    fn record(
        &self,
        spec: &ProcessSpec,
    ) {
        let mut guard = self
            .invocations
            .lock()
            .expect("the invocation lock is healthy");
        guard.push(spec.clone());
    }

    /// What:
    ///  Normalize invocations of the wrapper or real Git stand-in.
    /// Why:
    ///  The fixture stores `<root>` in directories and environments and separates both programs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { args, cwd: normalize(cwd), env: sortedNormalized(env) }
    /// ```
    pub(super) fn normalized_calls(
        &self,
        root: &Path,
        wrapper: bool,
    ) -> Vec<CapturedCall> {
        let guard = self
            .invocations
            .lock()
            .expect("the invocation lock is healthy");
        let mut calls: Vec<CapturedCall> = Vec::new();
        for spec in guard.iter() {
            let is_wrapper: bool = spec.command.as_os_str() == "git";
            if is_wrapper != wrapper {
                continue;
            }
            let mut env: BTreeMap<String, String> = BTreeMap::new();
            for (name, value) in &spec.env {
                env.insert(name.clone(), normalize_root(value.as_str(), root));
            }
            calls.push(CapturedCall {
                args: spec.args.clone(),
                cwd: normalize_path(spec.cwd.as_path(), root),
                env,
            });
        }
        return calls;
    }
}

/// What:
///  Implementation of the worker process boundary for the prepared barrier stand-in.
/// Why:
///  The launch function reads head and starts a commit through this one typed seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const process = { start, readBytes, checkedOutput };
/// ```
impl ConcurrentWorkerProcess for ArrivalTestProcess {
    /// What:
    ///  Record one start,
    ///  write a marker when requested and return its running handle.
    /// Why:
    ///  The barrier observes either the marker file,
    ///  a settled process or a failed outcome.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const running = startProcess(spec);
    /// ```
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            self.record(spec);
            if self.mode.as_str() == "marker" {
                let signal: &String = spec
                    .env
                    .get(PHASE_SIGNAL_VARIABLE)
                    .expect("the marker case carries the phase signal");
                let prefix: String = format!("{PREPARED_PHASE}:pause:");
                let directory: &str = signal
                    .strip_prefix(prefix.as_str())
                    .expect("the phase signal names the marker directory");
                let marker: PathBuf = Path::new(directory).join(marker_name());
                fs::write(marker.as_path(), "").expect("the marker file is written");
            }
            let outcome: ProcessOutcome = if self.mode.as_str() == "failed" {
                ProcessOutcome {
                    exit_code: 7.0,
                    signal: None,
                    stdout: String::new(),
                    stderr: String::from("boom\n"),
                    duration_ms: 0.0,
                }
            } else {
                ProcessOutcome {
                    exit_code: 0.0,
                    signal: None,
                    stdout: String::new(),
                    stderr: String::new(),
                    duration_ms: 0.0,
                }
            };
            let settled: bool =
                self.mode.as_str() == "settled" || self.mode.as_str() == "failed";
            return Ok(Box::new(FakeRunning {
                settled,
                outcome,
            }) as Box<dyn RunningWorkerProcess>);
        });
    }

    /// What:
    ///  Record and refuse an unexpected byte read.
    /// Why:
    ///  Explicit commit launch captures worktree bytes and never reads the index through this method.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// throw new Error('unexpected readBytes');
    /// ```
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        self.record(spec);
        return Box::pin(async {
            return Err(String::from("unexpected read_bytes"));
        });
    }

    /// What:
    ///  Answer the head query and refuse any other checked command.
    /// Why:
    ///  The launch reads HEAD once before starting the wrapper commit.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// realGit({ repository, args: ['rev-parse', 'HEAD'] })
    /// ```
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        return Box::pin(async move {
            self.record(spec);
            let arguments: Vec<&str> = spec.args.iter().map(String::as_str).collect();
            if arguments.as_slice() == ["rev-parse", "HEAD"] {
                if self.real_git_fails {
                    return Err(format!(
                        "{} {} exited 1\nhead failed\npartial",
                        spec.command.display(),
                        spec.args.join(" ")
                    ));
                }
                return Ok(format!("{}\n", self.head));
            }
            return Err(format!(
                "{} {} has no stand-in answer",
                spec.command.display(),
                spec.args.join(" ")
            ));
        });
    }
}

/// What:
///  Create the scenario directories and worktree files for one start case.
/// Why:
///  Launch captures explicit paths and writes only inside the disposable root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// mkdir(join(root, 'repo')); writeFile(join(root, 'repo', path), content);
/// ```
pub(super) fn materialize_start_root(
    root: &Path,
    test_case: &StartCase,
) {
    for directory in ["markers", "logs", "repo", "home", "tools", "runtime"] {
        fs::create_dir_all(root.join(directory)).expect("a case directory is created");
    }
    for file in &test_case.input.files {
        let target: PathBuf = root.join("repo").join(file.path.as_str());
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).expect("the file parent is created");
        }
        fs::write(target.as_path(), file.content.as_str()).expect("a case file is written");
    }
}

/// What:
///  List one marker directory's file names and contents in sorted order.
/// Why:
///  The capture records exact release and marker files with empty contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Object.fromEntries(readdirSync(dir).sort().map(name => [name, readFileSync(join(dir, name), 'utf8')]));
/// ```
pub(super) fn list_files(directory: &Path) -> BTreeMap<String, String> {
    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for entry_result in fs::read_dir(directory).expect("the marker directory is readable") {
        let entry = entry_result.expect("a marker directory entry is readable");
        let name: String = entry.file_name().to_string_lossy().into_owned();
        let content: String =
            fs::read_to_string(entry.path()).expect("a marker file is readable");
        files.insert(name, content);
    }
    return files;
}
