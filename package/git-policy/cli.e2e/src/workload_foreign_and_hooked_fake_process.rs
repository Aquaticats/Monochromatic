//! What:
//! Fake process and repository helpers for the foreign and hooked workload tests.
//! Why:
//! Captured cases exercise marker writes,
//! staged blobs and wrapper exits through
//! the real worker helpers without starting a commit service or host Git.

use super::fake_worker::{
    HoldingWorker,
    SettledWorker,
};
use crate::concurrent_worker_process::{
    ConcurrentWorkerProcess,
    ProcessSpec,
    RunningWorkerProcess,
    WorkerFuture,
};
use crate::concurrent_worker_test_support::{
    ExpectedInvocation,
    normalize_path,
    normalize_root,
};
use crate::concurrent_worker_worktree::attempt_token;
use crate::concurrent_report_ledger_model::ProcessOutcome;
use std::collections::BTreeMap;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Mutex;

const WARNING_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"configuration-warning\",\"code\":\"external-hooks-unsupported\"}\n";
const OTHER_FAILURE_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"other-failure\"}\n";
const UNPROVEN_OWNER_LINE: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"engine-failure\",\"code\":\"index-lock-unproven-owner\"}\n";
const FOREIGN_REFUSED: &str = "fatal: foreign refused\n";

/// How wrapper commit invocations answer.
enum CommitRule {
    /// Emit the hooks warning on every commit.
    WarnAll,
    /// Emit the hooks warning except for one token.
    WarnAllButToken(String),
    /// Exit zero with empty standard error.
    SucceedSilent,
    /// Exit two with the other failure event for every commit.
    FailAllOther,
    /// Exit two with the accepted event for one token and zero for the rest.
    AcceptUnprovenToken(String),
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

impl ConcurrentWorkerProcess for WorkloadFakeProcess {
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
