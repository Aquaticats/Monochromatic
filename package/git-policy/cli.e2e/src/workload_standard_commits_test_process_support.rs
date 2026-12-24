//! What:
//!  Native worker process stand-in state and command planning.
//! Why:
//!  Workload controls need deterministic recorded invocations and gates without Node or shell fixture programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // NativeWorkerProcess and effective command parsing
//! ```
/// What:
/// `ClaimSignal` is the gate a path claim waits on before it is released.
/// Why:
/// the native process stand-in stores an optional gate of this type to hold settlement.
use super::super::trace_claims::ClaimSignal;
/// What:
/// `ProcessSpec` is the exact command record of one started program;
/// its sibling a bare argument list would lose the command and environment.
/// Why:
/// the stand-in records each invocation as this command record.
use crate::concurrent_worker_process::ProcessSpec;
/// What:
/// `BTreeMap` is the sorted map type used here for the stand-in's recorded environment maps;
/// its sibling `HashMap` would not keep a fixed order.
/// Why:
/// the stand-in records ordered environments for each invocation.
use std::collections::BTreeMap;
/// What:
/// `Arc` is the shared-ownership pointer that lets tests and handles share one stand-in state,
/// and `Mutex` is the mutual-exclusion lock guarding it;
/// their sibling `Rc` and `RefCell` are single-threaded.
/// Why:
/// the stand-in's state is shared across tests,
/// handles and concurrent commits.
use std::sync::{
    Arc,
    Mutex,
};
/// What:
///  The kind of command a native stand-in invocation represents.
/// Why:
///  Only add and commit settle overlap is measured by concurrency controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProcessKind = 'add' | 'commit' | 'other';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ProcessKind {
    /// A wrapper `git add` command.
    Add,
    /// A wrapper or real-Git `git commit` command.
    Commit,
    /// Any other command.
    Other,
}

/// What:
///  Shared state recorded by the native process stand-in.
/// Why:
///  Tests inspect invocations,
///  start counts and peak overlap without reading hidden fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const state = { invocations: [], addStarts: new Map(), commitStarts: [], activeAdds: 0, maxActiveAdds: 0, activeCommits: 0, maxActiveCommits: 0 };
/// ```
pub(crate) struct NativeProcessState {
    /// Recorded process specifications in call order.
    pub(crate) invocations: Vec<ProcessSpec>,
    /// Number of add starts per staged path.
    pub(crate) add_starts: BTreeMap<String, usize>,
    /// Commit tokens in start order.
    pub(crate) commit_starts: Vec<String>,
    /// Number of commits that reached settlement.
    pub(crate) commit_ends: usize,
    /// Adds currently settling.
    pub(crate) active_adds: usize,
    /// Peak concurrent adds observed.
    pub(crate) max_active_adds: usize,
    /// Commits currently settling.
    pub(crate) active_commits: usize,
    /// Peak concurrent commits observed.
    pub(crate) max_active_commits: usize,
}

/// What:
///  A native stand-in for the worker process interface.
/// Why:
///  Fixture replay and trace concurrency controls use deterministic in-memory outcomes without Node or shell programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class NativeWorkerProcess implements ConcurrentWorkerProcess { ... }
/// ```
pub(crate) struct NativeWorkerProcess {
    /// Whether wrapper starts refuse with the missing-program message.
    pub(crate) fixture_missing_wrapper: bool,
    /// Subcommand the fixture stand-in fails with exit 128.
    pub(crate) fixture_fail_realgit: Option<String>,
    /// Whether wrapper commits fail as a planted fixture control.
    pub(crate) fixture_fail_wrapper_commit: bool,
    /// Whether every wrapper commit exits 1 with a replay-conflict finding.
    pub(crate) conflict_all_commits: bool,
    /// Add path that exits 128 without retry.
    pub(crate) fail_add_path: Option<String>,
    /// Delay in milliseconds while an add settles.
    pub(crate) add_sleep_milliseconds: u64,
    /// Delay in milliseconds while a commit settles.
    pub(crate) commit_sleep_milliseconds: u64,
    /// Settlement gates keyed by attempt message token.
    pub(crate) settle_gates: BTreeMap<String, Arc<ClaimSignal>>,
    /// Shared recorded state.
    pub(crate) state: Arc<Mutex<NativeProcessState>>,
}

/// What:
///  Constructors and configuration builders for the native process stand-in.
/// Why:
///  Each test configures only the fixture behavior or gate it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// new NativeWorkerProcess(options)
/// ```
impl NativeWorkerProcess {
    /// What:
    ///  Build a stand-in configured for captured fixture replay.
    /// Why:
    ///  The fixture behavior answers stand-in Git queries and optional planted failures.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeWorkerProcess({ failRealGit, failWrapperCommit, missingWrapper })
    /// ```
    pub(crate) fn fixture(
        fail_realgit: Option<&str>,
        fail_wrapper_commit: bool,
        missing_wrapper: bool,
    ) -> Self {
        return Self {
            fixture_missing_wrapper: missing_wrapper,
            fixture_fail_realgit: fail_realgit.map(str::to_owned),
            fixture_fail_wrapper_commit: fail_wrapper_commit,
            conflict_all_commits: false,
            fail_add_path: None,
            add_sleep_milliseconds: 0,
            commit_sleep_milliseconds: 0,
            settle_gates: BTreeMap::new(),
            state: Arc::new(Mutex::new(NativeProcessState {
                invocations: Vec::new(),
                add_starts: BTreeMap::new(),
                commit_starts: Vec::new(),
                commit_ends: 0,
                active_adds: 0,
                max_active_adds: 0,
                active_commits: 0,
                max_active_commits: 0,
            })),
        };
    }

    /// What:
    ///  Build an unconfigured native stand-in for trace adapter controls.
    /// Why:
    ///  Trace controls start from immediate success and add only the delay,
    ///  gate or failure under test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new NativeWorkerProcess()
    /// ```
    pub(crate) fn trace() -> Self {
        return Self::fixture(None, false, false);
    }

    /// What:
    ///  Set the add settlement delay.
    /// Why:
    ///  A short delay lets the staging serialization control observe overlap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.addSleepMs = ms;
    /// ```
    pub(crate) fn with_add_sleep_milliseconds(
        mut self,
        milliseconds: u64,
    ) -> Self {
        self.add_sleep_milliseconds = milliseconds;
        return self;
    }

    /// What:
    ///  Set the commit settlement delay.
    /// Why:
    ///  A short delay lets the non-staging concurrency control observe overlap.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.commitSleepMs = ms;
    /// ```
    pub(crate) fn with_commit_sleep_milliseconds(
        mut self,
        milliseconds: u64,
    ) -> Self {
        self.commit_sleep_milliseconds = milliseconds;
        return self;
    }

    /// What:
    ///  Make every wrapper commit exit 1 with a replay-conflict finding naming a selected path.
    /// Why:
    ///  Expectation controls distinguish zero-exit-only scenarios from landed-or-conflicted replay.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.conflictAllCommits = true;
    /// ```
    pub(crate) fn with_conflicting_commits(mut self) -> Self {
        self.conflict_all_commits = true;
        return self;
    }

    /// What:
    ///  Make one add path exit 128.
    /// Why:
    ///  The failed-add control checks no retry and that the next add still runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.failAddPath = path;
    /// ```
    pub(crate) fn with_failed_add_path(
        mut self,
        path: &str,
    ) -> Self {
        self.fail_add_path = Some(path.to_owned());
        return self;
    }

    /// What:
    ///  Hold settlement of one attempt token behind a claim signal.
    /// Why:
    ///  Claim controls release a commit's landing only when the test chooses.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.settleGates.set(token, gate);
    /// ```
    pub(crate) fn with_settle_gate(
        mut self,
        token: &str,
        gate: Arc<ClaimSignal>,
    ) -> Self {
        self.settle_gates.insert(token.to_owned(), gate);
        return self;
    }

    /// What:
    ///  Clone the shared recorded state handle.
    /// Why:
    ///  Tests inspect invocations and overlap while the stand-in is moved into a spawned task.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// process.state
    /// ```
    pub(crate) fn state(&self) -> Arc<Mutex<NativeProcessState>> {
        return Arc::clone(&self.state);
    }

    /// What:
    ///  Record one exact process specification.
    /// Why:
    ///  Invocation comparisons include every call to the worker boundary.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// state.invocations.push(spec);
    /// ```
    pub(crate) fn record(
        &self,
        spec: &ProcessSpec,
    ) {
        let mut guard = self
            .state
            .lock()
            .expect("the native process state lock is healthy");
        guard.invocations.push(spec.clone());
    }
}

/// What:
///  Split leading `-c key=value` options from the effective Git subcommand.
/// Why:
///  The captured stand-in answers hook-disabled commands by their real subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// while (args[index] === '-c') index += 2;
/// return [args[index], args.slice(index + 1)];
/// ```
pub(crate) fn effective_git_command(args: &[String]) -> (&str, &[String]) {
    // What: Start at the first argument.
    // Why: Leading config pairs precede the subcommand in trace seed commits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    // What: Skip each `-c` and its following config value.
    // Why: The effective subcommand follows all config pairs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (args[index] === '-c') index += 2;
    // ```
    while args.get(index).map(String::as_str) == Some("-c") && index + 1 < args.len() {
        index += 2;
    }
    // What: Read the effective subcommand or an empty word when absent.
    // Why: Unknown empty commands fail with the stand-in diagnostic.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = args[index] ?? '';
    // ```
    let command: &str = match args.get(index) {
        Some(word) => word.as_str(),
        None => "",
    };
    // What: Identify where remaining arguments start.
    // Why: The caller reads `--` paths or the failing add target from the tail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rest = args.slice(index + 1);
    // ```
    let rest_start: usize = if index < args.len() {
        index + 1
    } else {
        args.len()
    };
    return (command, &args[rest_start..]);
}
