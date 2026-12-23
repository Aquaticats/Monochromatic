//! What:
//! Fake process and repository helpers for the foreign and hooked workload tests.
//! Why:
//! Captured cases exercise marker writes,
//! staged blobs and wrapper exits through the real worker helpers without starting a commit service or host Git.

/// Import the two running-process handles this fake answers with.
///
/// What:
///     `SettledWorker` is a process that already finished with one outcome,
///     and `HoldingWorker` one held until a release file appears;
///     their sibling the real process handle would start processes on the host.
/// Why:
///     `start` answers wrapper commits and foreign commits with these two handles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { HoldingWorker, SettledWorker } from './workload-foreign-and-hooked-fake-worker.ts';
/// ```
use super::fake_worker::{
    HoldingWorker,
    SettledWorker,
};
/// Import the worker process trait and its supported records.
///
/// What:
///     `ConcurrentWorkerProcess` is the trait this fake implements,
///     `ProcessSpec` holds one command's program,
///     arguments,
///     working folder and environment,
///     `RunningWorkerProcess` is the handle a started process answers with,
///     and `WorkerFuture` is the boxed future those methods answer with;
///     their sibling running the real process would need hosts and Git in a unit test.
/// Why:
///     the fake implements the process trait so replay tests start commits without a real service.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import {
///   ConcurrentWorkerProcess, ProcessSpec, RunningWorkerProcess, WorkerFuture,
/// } from './concurrent-worker-process.ts';
/// ```
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
/// Import the expected-invocation record and the path normalizers.
///
/// What:
///     `ExpectedInvocation` is one normalized process call (command,
///     arguments,
///     working folder,
///     environment),
///     `normalize_path` rewrites a fixture path by replacing the root prefix,
///     and `normalize_root` rewrites any path text inside a value;
///     their sibling comparing raw paths would break when the scratch folder differs.
/// Why:
///     `record` stores each invocation normalized against the fake's temporary root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ExpectedInvocation, normalizePath, normalizeRoot } from './concurrent-worker-test-support.ts';
/// ```
use crate::concurrent_worker_test_support::{
    ExpectedInvocation,
    normalize_path,
    normalize_root,
};
/// Import the attempt-token builder the fake commits read.
///
/// What:
///     `attempt_token` turns a worker label into the `E2E_TOKEN` word its commit receives;
///     its sibling a literal token here would drift from what the workload puts in the environment.
/// Why:
///     `new` matches one token against the rule that mentions it by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { attemptToken } from './concurrent-worker-worktree.ts';
/// ```
use crate::concurrent_worker_worktree::attempt_token;
/// Import the process outcome record.
///
/// What:
///     `ProcessOutcome` holds one finished process's exit code,
///     signal,
///     standard output and error,
///     and duration;
///     its sibling loose values would let a caller forget a stream.
/// Why:
///     `settled_outcome` and the fake's methods build outcomes in this shared record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ProcessOutcome } from './concurrent-report-ledger-model.ts';
/// ```
use crate::concurrent_report_ledger_model::ProcessOutcome;
/// Import the sorted map type environment maps use.
///
/// What:
///     `BTreeMap` is Rust's ordered map keyed by any comparable type;
///     its sibling `HashMap` would store the normalized environment in arbitrary order.
/// Why:
///     `record` normalizes each environment variable into a sorted map.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a Map whose keys stay sorted, or Object.fromEntries(entries.sort())
/// ```
use std::collections::BTreeMap;
/// Import the file system functions the fake's stand-ins use.
///
/// What:
///     `std::fs::read` reads one file's bytes and `std::fs::write` writes bytes to one file;
///     their sibling the async variants would need a runtime the fake does not have.
/// Why:
///     the fake copies the staged blob and writes the editor marker file through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync, writeFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import the borrowed and owned filesystem path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     their sibling `String` would keep the platform separator in the path text.
/// Why:
///     the fake stores owned roots and marker paths and compares commands against borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the mutex that guards the fake's mutable state across async calls.
///
/// What:
///     `Mutex` is Rust's lock around a value shared across threads;
///     its sibling `RefCell` is not safe to share across an async runtime's tasks.
/// Why:
///     the staged blob and the invocation log are written from borrows taken at run time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a single-threaded queue; the shared record is only mutated between awaits
/// ```
use std::sync::Mutex;

/// A captured configuration-warning event line a wrapper commit prints to standard error.
/// Why:
///     `CommitRule::WarnAll` and `WarnAllButToken` answer wrapper commits with this captured line.
const WARNING_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":\"external-hooks-unsupported\"}\n";
/// A captured engine-failure event line with the `other-failure` code.
/// Why:
///     `CommitRule::FailAllOther` answers each wrapper commit with this exit-two failure line.
const OTHER_FAILURE_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"other-failure\"}\n";
/// A captured engine-failure event line with the `index-lock-unproven-owner` code.
/// Why:
///     `CommitRule::AcceptUnprovenToken` answers the accepted token's commit with this line.
const UNPROVEN_OWNER_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"index-lock-unproven-owner\"}\n";
/// The standard error line the fake's foreign real-Git commit prints when it refuses.
/// Why:
///     the `foreign-settles-before-editor` variation answers its foreign commit with this refusal.
const FOREIGN_REFUSED: &str = "fatal: foreign refused\n";

/// How wrapper commit invocations answer.
enum CommitRule {
    /// Emit the hooks warning on every commit.
    WarnAll,
    /// Emit the hooks warning except for one token.
    WarnAllButToken(/** The attempt token whose wrapper commit answers silently. */ String),
    /// Exit zero with empty standard error.
    SucceedSilent,
    /// Exit two with the other failure event for every commit.
    FailAllOther,
    /// Exit two with the accepted event for one token and zero for the rest.
    AcceptUnprovenToken(/** The token whose commit exits two with the unproven-owner event. */ String),
}

/// How the real-Git foreign commit answers.
struct ForeignRule {
    /// Whether the editor marker appears before settlement.
    writes_marker: bool,
    /// Exit code reported after settlement.
    exit_code: f64,
    /// Standard error reported after settlement.
    stderr: &'static str,
}

/// Fake process boundary for one captured workload case.
pub(super) struct WorkloadFakeProcess {
    /// Temporary root the paths are normalized against.
    root: PathBuf,
    /// Real Git executable path configured in the repository.
    real_git: PathBuf,
    /// Fixed head reading answered by checked output.
    head: String,
    /// How wrapper commit starts answer.
    commits: CommitRule,
    /// How the foreign real-Git commit answers.
    foreign: ForeignRule,
    /// Whether checked queries refuse with a start message.
    real_git_missing: bool,
    /// Bytes the wrapper `add` stand-in copied for index reads.
    staged_blob: Mutex<Option<Vec<u8>>>,
    /// Normalized invocations in call order.
    invocations: Mutex<Vec<ExpectedInvocation>>,
}

/// Give the fake process its scenario-name constructor.
///
/// What:
///     this `impl` block gives `WorkloadFakeProcess` one constructor that maps a captured scenario name
///     and variation onto the commit and foreign rules the fake answers with;
///     its sibling writing each rule at the call site would repeat the variation table.
/// Why:
///     each captured replay case builds its fake from its own scenario name and variation.
impl WorkloadFakeProcess {
    /// Build the fake configured from a captured scenario name,
    /// variation and head reading.
    pub(super) fn new(
        root: &Path,
        scenario: &str,
        variation: &str,
        head: String,
    ) -> Self {
        let commits = match (scenario, variation) {
            ("hooks-config-concurrent", "hooks-missing-warning") => {
                CommitRule::WarnAllButToken(attempt_token("w1"))
            }
            ("hooks-config-concurrent", _) => CommitRule::WarnAll,
            ("lint-staged-stash-concurrent", _) => CommitRule::WarnAll,
            ("ssh-signing-concurrent", _) => CommitRule::SucceedSilent,
            ("foreign-index-lock-unproven", "foreign-bystander-rejected") => {
                CommitRule::FailAllOther
            }
            ("foreign-index-lock-unproven", "foreign-accepted-bystander") => {
                CommitRule::AcceptUnprovenToken(attempt_token("w1"))
            }
            _ => CommitRule::SucceedSilent,
        };
        let foreign = if variation == "foreign-settles-before-editor" {
            ForeignRule {
                writes_marker: false,
                exit_code: 1.0,
                stderr: FOREIGN_REFUSED,
            }
        } else if variation == "foreign-bystander-rejected" {
            ForeignRule {
                writes_marker: true,
                exit_code: 7.0,
                stderr: "",
            }
        } else {
            ForeignRule {
                writes_marker: true,
                exit_code: 0.0,
                stderr: "",
            }
        };
        return Self {
            root: root.to_path_buf(),
            real_git: root.join("standin").join("realgit"),
            head,
            commits,
            foreign,
            real_git_missing: variation == "real-git-missing",
            staged_blob: Mutex::new(None),
            invocations: Mutex::new(Vec::new()),
        };
    }

    /// Record one normalized invocation.
    fn record(
        &self,
        spec: &ProcessSpec,
    ) {
        let mut env: BTreeMap<String, String> = BTreeMap::new();
        for (name, value) in &spec.env {
            env.insert(name.clone(), normalize_root(value, &self.root));
        }
        let invocation = ExpectedInvocation {
            command: normalize_path(&spec.command, &self.root),
            args: spec.args.clone(),
            cwd: normalize_path(&spec.cwd, &self.root),
            env,
        };
        let mut guard = self
            .invocations
            .lock()
            .expect("the invocation log lock is healthy");
        guard.push(invocation);
    }

    /// Return every recorded invocation in call order.
    pub(super) fn normalized_invocations(&self) -> Vec<ExpectedInvocation> {
        let guard = self
            .invocations
            .lock()
            .expect("the invocation log lock is healthy");
        return guard.clone();
    }

    /// Answer one wrapper commit start from the configured rule.
    fn wrapper_commit_outcome(
        &self,
        token: &str,
    ) -> ProcessOutcome {
        let (exit_code, stderr): (f64, &str) = match &self.commits {
            CommitRule::WarnAll => (0.0, WARNING_LINE),
            CommitRule::WarnAllButToken(silent) => {
                if token == silent.as_str() {
                    (0.0, "")
                } else {
                    (0.0, WARNING_LINE)
                }
            }
            CommitRule::SucceedSilent => (0.0, ""),
            CommitRule::FailAllOther => (2.0, OTHER_FAILURE_LINE),
            CommitRule::AcceptUnprovenToken(accepted) => {
                if token == accepted.as_str() {
                    (2.0, UNPROVEN_OWNER_LINE)
                } else {
                    (0.0, "")
                }
            }
        };
        return settled_outcome(exit_code, "", stderr);
    }
}

/// Build a settled process outcome with duration zero.
pub(super) fn settled_outcome(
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

/// Answer the wrapper and real-Git commands the captured workloads start.
///
/// What:
///     this `impl` block makes `WorkloadFakeProcess` satisfy `ConcurrentWorkerProcess`:
///     `start` starts a wrapper or foreign commit from its configured rule,
///     `read_bytes` answers the staged-blob `cat-file` query,
///     and `checked_output` answers the fixed head and index queries;
///     its sibling running real processes would need hosts and Git in a unit test.
/// Why:
///     the replay tests hand this fake to the workload bodies as their process boundary.
impl ConcurrentWorkerProcess for WorkloadFakeProcess {
    /// Record the call and answer it from the configured commit or foreign rule.
    /// Why:
    ///     wrapper commits and real-Git commits each follow a captured rule table.
    fn start<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Box<dyn RunningWorkerProcess>> {
        return Box::pin(async move {
            self.record(spec);
            if spec.command == Path::new("git") {
                if spec.args.first().map(String::as_str) == Some("add") {
                    let path: &str = spec
                        .args
                        .iter()
                        .position(|arg| return arg == "--")
                        .and_then(|index| return spec.args.get(index + 1))
                        .map(String::as_str)
                        .unwrap_or("");
                    let bytes: Vec<u8> = fs::read(spec.cwd.join(path))
                        .map_err(|error| return error.to_string())?;
                    let mut guard = self
                        .staged_blob
                        .lock()
                        .expect("the staged blob lock is healthy");
                    *guard = Some(bytes);
                    let outcome: ProcessOutcome = settled_outcome(0.0, "", "");
                    return Ok(Box::new(SettledWorker { outcome }) as Box<dyn RunningWorkerProcess>);
                }
                let token: &str = spec
                    .env
                    .get("E2E_TOKEN")
                    .map(String::as_str)
                    .unwrap_or("");
                let outcome: ProcessOutcome = self.wrapper_commit_outcome(token);
                return Ok(Box::new(SettledWorker { outcome }) as Box<dyn RunningWorkerProcess>);
            }
            if spec.command == self.real_git {
                if spec.args.first().map(String::as_str) == Some("commit") {
                    let outcome: ProcessOutcome =
                        settled_outcome(self.foreign.exit_code, "", self.foreign.stderr);
                    if !self.foreign.writes_marker {
                        return Ok(
                            Box::new(SettledWorker { outcome }) as Box<dyn RunningWorkerProcess>
                        );
                    }
                    let marker_dir: &str = spec
                        .env
                        .get("E2E_MARKER_DIR")
                        .map(String::as_str)
                        .unwrap_or("");
                    let token: &str = spec
                        .env
                        .get("E2E_TOKEN")
                        .map(String::as_str)
                        .unwrap_or("");
                    let marker: PathBuf = Path::new(marker_dir).join(format!("{token}.editor"));
                    fs::write(marker, "").map_err(|error| return error.to_string())?;
                    let release: PathBuf =
                        Path::new(marker_dir).join(format!("{token}.editor.release"));
                    return Ok(
                        Box::new(HoldingWorker::new(release, outcome))
                            as Box<dyn RunningWorkerProcess>
                    );
                }
                let outcome: ProcessOutcome = settled_outcome(0.0, "", "");
                return Ok(Box::new(SettledWorker { outcome }) as Box<dyn RunningWorkerProcess>);
            }
            return Err(format!(
                "unexpected command {} in the workload fake",
                spec.command.display()
            ));
        });
    }

    /// Record the call and answer the `cat-file blob` query with the staged bytes.
    /// Why:
    ///     the workload reads its staged blob back through this query.
    fn read_bytes<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, Vec<u8>> {
        return Box::pin(async move {
            self.record(spec);
            if spec.args.first().map(String::as_str) == Some("cat-file")
                && spec.args.get(1).map(String::as_str) == Some("blob")
            {
                let guard = self
                    .staged_blob
                    .lock()
                    .expect("the staged blob lock is healthy");
                return match guard.as_ref() {
                    Some(bytes) => Ok(bytes.clone()),
                    None => Err(String::from("no staged blob was recorded")),
                };
            }
            return Err(String::from("unexpected read_bytes in the workload fake"));
        });
    }

    /// Record and answer the checked snapshot queries.
    /// Why:
    ///     the workload asks for the fixed head and index listing through this method.
    fn checked_output<'a>(
        &'a self,
        spec: &'a ProcessSpec,
    ) -> WorkerFuture<'a, String> {
        return Box::pin(async move {
            if self.real_git_missing {
                return Err(format!("could not start {}", spec.command.display()));
            }
            self.record(spec);
            match spec
                .args
                .iter()
                .map(String::as_str)
                .collect::<Vec<&str>>()
                .as_slice()
            {
                ["rev-parse", "HEAD"] => return Ok(format!("{}\n", self.head)),
                args if args.first() == Some(&"ls-files") => {
                    let guard = self
                        .staged_blob
                        .lock()
                        .expect("the staged blob lock is healthy");
                    if guard.is_none() {
                        return Ok(String::new());
                    }
                    let path: &str = spec
                        .args
                        .iter()
                        .position(|arg| return arg == "--")
                        .and_then(|index| return spec.args.get(index + 1))
                        .map(String::as_str)
                        .unwrap_or("");
                    return Ok(format!("100644 {} 0\t{}\0", self.head, path));
                }
                _ => return Err(String::from("unexpected checked_output in the workload fake")),
            }
        });
    }
}
