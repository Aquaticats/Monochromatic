//! What:
//!  A deterministic recording process stand-in for the captured launch tests.
//! Why:
//!  Launch fixtures pin exact argument vectors and complete environments,
//!  while exits,
//!  held processes and start refusals are supplied by the case input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process-fixture stand-in that records specs and answers configured outcomes
//! ```

/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use crate::concurrent_worker_test_support::{
    ExpectedInvocation,
    normalize_path,
    normalize_root,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::collections::BTreeMap;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::Arc;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::Mutex;
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use std::sync::atomic::{
    AtomicBool,
    AtomicUsize,
    Ordering,
};
/// What:
///  The imported names used below.
/// Why:
///  This module uses them through the shared workspace.
use tokio::sync::watch;

/// One recorded process invocation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct RecordedInvocation {
    /// Executable path or name.
    pub command: PathBuf,
    /// Argument vector.
    pub args: Vec<String>,
    /// Working directory.
    pub cwd: PathBuf,
    /// Complete child environment.
    pub env: BTreeMap<String, String>,
}

/// One configured response of the recording stand-in.
#[derive(Clone, Debug)]
pub(crate) struct FakeResponse {
    /// Exact argument array matched by the response.
    pub args: Vec<String>,
    /// Standard output text.
    pub stdout: Option<String>,
    /// Standard output bytes.
    pub stdout_bytes: Option<Vec<u8>>,
    /// Standard error text.
    pub stderr: String,
    /// Exit code.
    pub exit_code: i32,
}

/// How the recording stand-in answers a start.
#[derive(Clone, Debug)]
pub(crate) enum FakeStart {
    /// Exit with a status and streams.
    Exit {
        /// Exit code.
        exit_code: i32,
        /// Standard output text.
        stdout: String,
        /// Standard error text.
        stderr: String,
    },
    /// Hold the process unsettled until it is killed.
    Hold,
    /// Refuse the start with a message.
    Error {
        /// Refused start message.
        message: String,
    },
}

/// Recording process stand-in for captured launch tests.
pub(crate) struct RecordingProcess {
    /// Answer of `rev-parse HEAD`.
    pub head_output: String,
    /// Ordered responses for non-head queries.
    pub real_git_responses: Vec<FakeResponse>,
    /// How a start answers.
    pub start_behavior: FakeStart,
    /// Recorded invocations in call order.
    pub invocations: Mutex<Vec<RecordedInvocation>>,
    /// Number of kill calls received by running handles.
    pub kill_calls: Arc<AtomicUsize>,
}

/// What:
///  Implementation of the trait for this type.
/// Why:
///  The methods answer the trait contract.
impl RecordingProcess {
    /// Record one started process specification.
    fn record(
        &self,
        spec: &ProcessSpec,
    ) {
        let invocation = RecordedInvocation {
            command: spec.command.clone(),
            args: spec.args.clone(),
            cwd: spec.cwd.clone(),
            env: spec.env.clone(),
        };
        let mut guard = self
            .invocations
            .lock()
            .expect("the invocation log lock is healthy");
        guard.push(invocation);
    }

    /// Normalize recorded invocations into the fixture shape.
    pub(crate) fn normalized_invocations(
        &self,
        root: &Path,
    ) -> Vec<ExpectedInvocation> {
        let guard = self
            .invocations
            .lock()
            .expect("the invocation log lock is healthy");
        let mut normalized: Vec<ExpectedInvocation> = Vec::new();
        for invocation in guard.iter() {
            let mut env: BTreeMap<String, String> = BTreeMap::new();
            for (name, value) in &invocation.env {
                env.insert(name.clone(), normalize_root(value, root));
            }
            normalized.push(ExpectedInvocation {
                command: normalize_path(&invocation.command, root),
                args: invocation.args.clone(),
                cwd: normalize_path(&invocation.cwd, root),
                env,
            });
        }
        return normalized;
    }

    /// Find the configured response for an argument array.
    fn response_for(
        &self,
        args: &[String],
    ) -> Option<&FakeResponse> {
        let mut found: Option<&FakeResponse> = None;
        for response in &self.real_git_responses {
            if response.args.as_slice() == args {
                found = Some(response);
                break;
            }
        }
        return found;
    }
}

/// One running process returned by the recording stand-in.
struct RecordingRunning {
    /// Whether the process has settled.
    settled: Arc<AtomicBool>,
    /// Broadcasts the outcome to waiters.
    sender: watch::Sender<Option<ProcessOutcome>>,
    /// Number of kill calls.
    kill_calls: Arc<AtomicUsize>,
}

/// What:
///  Implementation of the trait for this type.
/// Why:
///  The methods answer the trait contract.
impl ConcurrentWorkerProcess for RecordingProcess {
    /// What:
    ///  Answer one trait method call.
    /// Why:
    ///  The worker uses this operation through the trait.
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            if let FakeStart::Error {
                message,
            } = &self.start_behavior
            {
                return Err(message.clone());
            }
            self.record(spec);
            match &self.start_behavior {
                FakeStart::Error {
                    message,
                } => return Err(message.clone()),
                FakeStart::Exit {
                    exit_code,
                    stdout,
                    stderr,
                } => {
                    let outcome = ProcessOutcome {
                        exit_code: f64::from(*exit_code),
                        signal: None,
                        stdout: stdout.clone(),
                        stderr: stderr.clone(),
                        duration_ms: 0.0,
                    };
                    let settled: Arc<AtomicBool> = Arc::new(AtomicBool::new(true));
                    let (sender, _receiver) = watch::channel(Some(outcome));
                    return Ok(Box::new(RecordingRunning {
                        settled,
                        sender,
                        kill_calls: Arc::clone(&self.kill_calls),
                    }) as Box<dyn RunningWorkerProcess>);
                }
                FakeStart::Hold => {
                    let settled: Arc<AtomicBool> = Arc::new(AtomicBool::new(false));
                    let (sender, _receiver) = watch::channel(None);
                    return Ok(Box::new(RecordingRunning {
                        settled,
                        sender,
                        kill_calls: Arc::clone(&self.kill_calls),
                    }) as Box<dyn RunningWorkerProcess>);
                }
            }
        });
    }

    /// What:
    ///  Answer a configured byte query.
    /// Why:
    ///  Index capture reads captured blob bytes.
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async move {
            self.record(spec);
            let Some(response) = self.response_for(&spec.args) else {
                return Err(format!(
                    "{} {} has no recorded response",
                    spec.command.display(),
                    spec.args.join(" ")
                ));
            };
            if response.exit_code != 0 {
                return Err(format!(
                    "{} {} exited {}\n{}",
                    spec.command.display(),
                    spec.args.join(" "),
                    response.exit_code,
                    response.stderr
                ));
            }
            if let Some(bytes) = response.stdout_bytes.as_ref() {
                return Ok(bytes.clone());
            }
            return Ok(response.stdout.clone().unwrap_or_default().into_bytes());
        });
    }

    /// What:
    ///  Answer a configured checked text query.
    /// Why:
    ///  Head and index listing reads use this route.
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        return Box::pin(async move {
            self.record(spec);
            if spec.args.as_slice() == ["rev-parse", "HEAD"] {
                return Ok(self.head_output.clone());
            }
            let Some(response) = self.response_for(&spec.args) else {
                return Err(format!(
                    "{} {} has no recorded response",
                    spec.command.display(),
                    spec.args.join(" ")
                ));
            };
            if response.exit_code != 0 {
                return Err(format!(
                    "{} {} exited {}\n{}{}",
                    spec.command.display(),
                    spec.args.join(" "),
                    response.exit_code,
                    response.stderr,
                    response.stdout.clone().unwrap_or_default()
                ));
            }
            return Ok(response.stdout.clone().unwrap_or_default());
        });
    }
}

/// What:
///  Implementation of the trait for this type.
/// Why:
///  The methods answer the trait contract.
impl RunningWorkerProcess for RecordingRunning {
    /// What:
    ///  Answer one trait method call.
    /// Why:
    ///  The worker uses this operation through the trait.
    fn is_settled(&self) -> bool {
        return self.settled.load(Ordering::SeqCst);
    }

    /// What:
    ///  Wait for the recorded outcome.
    /// Why:
    ///  Launch settlement records this outcome in the ledger.
    fn settle(&self) -> WorkerFuture<'_, ProcessOutcome> {
        return Box::pin(async move {
            let mut receiver = self.sender.subscribe();
            loop {
                let current = receiver.borrow_and_update().clone();
                if let Some(outcome) = current {
                    return Ok(outcome);
                }
                if receiver.changed().await.is_err() {
                    return Err(String::from("the recorded outcome channel closed"));
                }
            }
        });
    }

    /// What:
    ///  Record a kill and settle a held process.
    /// Why:
    ///  Captured kill cases check the recorded outcome.
    fn kill(&self) -> WorkerFuture<'_, ()> {
        let _count = self.kill_calls.fetch_add(1, Ordering::SeqCst);
        return Box::pin(async move {
            if !self.settled.swap(true, Ordering::SeqCst) {
                let outcome = ProcessOutcome {
                    exit_code: -1.0,
                    signal: Some(String::from("SIGKILL")),
                    stdout: String::new(),
                    stderr: String::new(),
                    duration_ms: 0.0,
                };
                let _previous = self.sender.send_replace(Some(outcome));
            }
            return Ok(());
        });
    }
}
