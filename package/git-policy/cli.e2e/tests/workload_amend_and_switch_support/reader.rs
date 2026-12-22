//! What:
//!  Scripted amend evidence reader for captured workload replay.
//! Why:
//!  `amend_landed_safely` reads log lines,
//!  ancestry,
//!  changed paths and tree bytes through this trait,
//!  so the stand-in supplies moved and unmoved landing facts and records the reads.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! class FixtureAmendReads implements ObservationRepositoryReads {}
//! ```

use super::recorder::InvocationRecorder;
use git_policy_cli_e2e::concurrent_observations_repository_reads::{
    HistoryCommit,
    MergeOutcome,
    ObservationRepositoryReads,
    ScenarioRepository,
};
use git_policy_cli_e2e::concurrent_report_ledger::WorkloadLedger;
use git_policy_cli_e2e::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    ProcessOutcome,
};
use git_policy_cli_e2e::concurrent_worker_process::ProcessSpec;
use std::collections::BTreeMap;
use std::path::{
    Path,
    PathBuf,
};
use std::sync::Arc;

/// What:
///  Scripted facts and recorder for amend landing reads.
/// Why:
///  One record keeps the moved and unmoved landing facts and captured bytes typed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AmendReadsConfig = { baseOid; rootOid; movedParentOid; landedOid; moved; selectedPath; capturedBytes };
/// ```
pub(crate) struct AmendReadsConfig {
    /// Requested base commit name.
    pub base_oid: String,
    /// Requested base parent commit name.
    pub root_oid: String,
    /// Moved-branch parent commit name.
    pub moved_parent_oid: String,
    /// Landed amend commit name.
    pub landed_oid: String,
    /// Whether the amend landed on a moved branch.
    pub moved: bool,
    /// Selected repository path.
    pub selected_path: String,
    /// Exact captured bytes of the selected path.
    pub captured_bytes: Vec<u8>,
}

/// What:
///  Simulated observation repository reads for one captured case.
/// Why:
///  The test exercises the shared amend expectation without real Git commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { recorder, realGit, worktree, realEnv, ...config }
/// ```
pub(crate) struct FixtureAmendReads {
    /// Shared invocation recorder.
    recorder: Arc<InvocationRecorder>,
    /// Real-Git program path recorded on simulated reads.
    real_git: PathBuf,
    /// Worktree directory recorded on simulated reads.
    worktree: PathBuf,
    /// Complete real-Git environment recorded on simulated reads.
    real_env: BTreeMap<String, String>,
    /// Scripted landing facts.
    config: AmendReadsConfig,
}

/// Construction and simulated read behavior for the amend evidence stand-in.
impl FixtureAmendReads {
    /// What:
    ///  Build the scripted amend reader for one captured case.
    /// Why:
    ///  The test configures moved or unmoved landing facts and exact captured bytes.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new FixtureAmendReads({ recorder, realGit, worktree, realEnv, ...config });
    /// ```
    pub(crate) fn new(
        recorder: Arc<InvocationRecorder>,
        real_git: PathBuf,
        worktree: PathBuf,
        real_env: BTreeMap<String, String>,
        config: AmendReadsConfig,
    ) -> Self {
        // What: Store the recorder and scripted facts.
        // Why: Trait methods read these fields without extra state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { recorder, realGit, worktree, realEnv, config };
        // ```
        return Self {
            recorder,
            real_git,
            worktree,
            real_env,
            config,
        };
    }

    /// What:
    ///  Record one simulated real-Git read command.
    /// Why:
    ///  The captured invocation list includes commands the TypeScript reader runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// invocations.push({ command: realGit, args, cwd: worktree, env: realEnv });
    /// ```
    fn record(
        &self,
        args: Vec<String>,
    ) {
        // What: Build a process specification from the simulated read.
        // Why: One recorder and normalizer handles process and reader calls together.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.recorder.record({ command: this.realGit, args, cwd: this.worktree, env: this.realEnv });
        // ```
        let spec = ProcessSpec {
            command: self.real_git.clone(),
            args,
            cwd: self.worktree.clone(),
            env: self.real_env.clone(),
        };
        // What: Append the specification to the shared log.
        // Why: The test compares all invocations after the workload returns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.recorder.record(spec);
        // ```
        self.recorder.record(&spec);
    }

    /// What:
    ///  Return the observed parent commit for the configured landing kind.
    /// Why:
    ///  Replacement amends keep the requested base's parents and moved amends name the descendant.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// moved ? movedParentOid : rootOid
    /// ```
    fn observed_parent(&self) -> String {
        // What: Choose the moved parent or the requested base parent.
        // Why: The verdict distinguishes replacement from moved-branch landing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.config.moved ? this.config.moved_parent_oid : this.config.root_oid;
        // ```
        if self.config.moved {
            return self.config.moved_parent_oid.clone();
        }
        return self.config.root_oid.clone();
    }
}

/// Observation boundary behavior for the scripted amend reader.
impl ObservationRepositoryReads for FixtureAmendReads {
    /// Refuse history reads unused by the amend expectation.
    async fn read_history(
        &self,
        _repository: &ScenarioRepository,
    ) -> Result<Vec<HistoryCommit>, String> {
        return Err(String::from("unused replay history read"));
    }

    /// Return captured bytes for the landed selected path and absence elsewhere.
    async fn tree_bytes(
        &self,
        _repository: &ScenarioRepository,
        commit: &str,
        path: &str,
    ) -> Result<Option<Vec<u8>>, String> {
        // What: Record the tree listing and blob reads the real reader runs.
        // Why: The invocation list includes `ls-tree` and `cat-file blob`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // record(['ls-tree','-z',commit,'--',path]);
        // record(['cat-file','blob',oid]);
        // ```
        self.record(vec![
            String::from("ls-tree"),
            String::from("-z"),
            commit.to_owned(),
            String::from("--"),
            path.to_owned(),
        ]);
        self.record(vec![
            String::from("cat-file"),
            String::from("blob"),
            String::from("6666666666666666666666666666666666666666"),
        ]);
        // What: Return captured bytes only for the landed commit and selected path.
        // Why: The verdict compares those bytes with the attempt capture.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return commit === landed && path === selected ? capturedBytes : null;
        // ```
        if commit == self.config.landed_oid && path == self.config.selected_path {
            return Ok(Some(self.config.captured_bytes.clone()));
        }
        return Ok(None);
    }

    /// Answer whether the requested base is an ancestor of the moved parent.
    async fn is_ancestor(
        &self,
        _repository: &ScenarioRepository,
        git_dir: Option<&Path>,
        oid: &str,
        reference: &str,
    ) -> Result<bool, String> {
        // What: Build the captured `merge-base --is-ancestor` argument vector.
        // Why: The invocation list records the same arguments the real reader runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // record([...(gitDir ? [`--git-dir=${gitDir}`] : []), 'merge-base', '--is-ancestor', oid, reference]);
        // ```
        let mut args: Vec<String> = Vec::new();
        if let Some(directory) = git_dir {
            args.push(format!("--git-dir={}", directory.display()));
        }
        args.push(String::from("merge-base"));
        args.push(String::from("--is-ancestor"));
        args.push(oid.to_owned());
        args.push(reference.to_owned());
        self.record(args);
        // What: Report ancestry only for the moved landing's base and parent.
        // Why: Replacement amends rely on parent equality instead.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return moved && oid === baseOid && reference === movedParentOid;
        // ```
        return Ok(self.config.moved
            && oid == self.config.base_oid
            && reference == self.config.moved_parent_oid);
    }

    /// Return the selected path as the commit's changed paths.
    async fn changed_paths(
        &self,
        _repository: &ScenarioRepository,
        commit: &HistoryCommit,
    ) -> Result<Vec<String>, String> {
        // What: Build the captured `diff-tree` argument vector.
        // Why: The invocation list includes both changed-path reads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // record(['diff-tree','--no-commit-id','--name-only','--no-renames','-r','-z', ...]);
        // ```
        let mut args: Vec<String> = vec![
            String::from("diff-tree"),
            String::from("--no-commit-id"),
            String::from("--name-only"),
            String::from("--no-renames"),
            String::from("-r"),
            String::from("-z"),
        ];
        if let Some(parent) = commit.parent.as_ref() {
            args.push(parent.clone());
        }
        args.push(commit.oid.clone());
        self.record(args);
        // What: Return the amend's selected path.
        // Why: Both parent and base comparisons expect that path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [selectedPath];
        // ```
        return Ok(vec![self.config.selected_path.clone()]);
    }

    /// Refuse first-parent chains unused by the amend expectation.
    async fn first_parent_chain(
        &self,
        _repository: &ScenarioRepository,
        _newest: &str,
        _oldest: &str,
    ) -> Result<Vec<String>, String> {
        return Err(String::from("unused replay first-parent read"));
    }

    /// Refuse merges unused by the amend expectation.
    async fn merge_onto(
        &self,
        _repository: &ScenarioRepository,
        _current: &[u8],
        _base: &[u8],
        _other: &[u8],
    ) -> Result<MergeOutcome, String> {
        return Err(String::from("unused replay merge read"));
    }

    /// Answer log and requested-base parent reads with scripted commit lines.
    async fn git_text(
        &self,
        _repository: &ScenarioRepository,
        args: Vec<String>,
    ) -> Result<String, String> {
        // What: Read the Git subcommand at the front of the argument vector.
        // Why: The amend expectation asks only for `log` and `rev-list`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const command = args[0] ?? '';
        // ```
        let command: String = match args.first() {
            Some(word) => word.clone(),
            None => String::new(),
        };
        // What: Record this simulated checked Git text read.
        // Why: The invocation list includes the reader's log and rev-list calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // record(args);
        // ```
        self.record(args);
        if command == "log" {
            // What: Return one landed commit line with its configured parent.
            // Why: The expectation matches the bracketed amend token to this commit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `${landedOid} ${observedParent}\n`;
            // ```
            return Ok(format!(
                "{} {}\n",
                self.config.landed_oid,
                self.observed_parent()
            ));
        }
        if command == "rev-list" {
            // What: Return the requested base and its configured parent.
            // Why: Replacement amends must keep exactly those parents.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return `${baseOid} ${rootOid}\n`;
            // ```
            return Ok(format!(
                "{} {}\n",
                self.config.base_oid,
                self.config.root_oid
            ));
        }
        // What: Refuse an unscripted checked text read.
        // Why: A new read needs an explicit stand-in answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`unexpected git text read: ${command}`);
        // ```
        return Err(format!("unexpected git text read: {command}"));

    }

    /// Refuse process reads unused by the amend expectation.
    async fn run_process(
        &self,
        _program: &Path,
        _args: Vec<String>,
        _cwd: &Path,
        _env: &BTreeMap<String, String>,
    ) -> Result<ProcessOutcome, String> {
        return Err(String::from("unused replay process read"));
    }

    /// Refuse byte process reads unused by the amend expectation.
    async fn run_bytes(
        &self,
        _program: &Path,
        _args: Vec<String>,
        _cwd: &Path,
        _env: &BTreeMap<String, String>,
    ) -> Result<Vec<u8>, String> {
        return Err(String::from("unused replay byte process read"));
    }

    /// Refuse worktree reads unused by the amend expectation.
    async fn read_worktree(
        &self,
        _repository: &ScenarioRepository,
        _path: &str,
    ) -> Result<Option<Vec<u8>>, String> {
        return Err(String::from("unused replay worktree read"));
    }

    /// Refuse common-directory listing unused by the amend expectation.
    async fn read_common_entries(
        &self,
        _common_dir: &Path,
    ) -> Result<Vec<String>, String> {
        return Err(String::from("unused replay leftover read"));
    }

    /// Return no leftover roots for the unused classification call.
    fn classify_leftovers(
        &self,
        _entries: &[String],
    ) -> Vec<String> {
        return Vec::new();
    }

    /// Report no push rejection for the unused presentation call.
    fn rejection_reached_person(
        &self,
        _attempt: &AttemptRecord,
        _attempts: &[AttemptRecord],
        _auxiliaries: &[AuxiliaryRecord],
    ) -> bool {
        return false;
    }

    /// Refuse service settlement unused by the amend expectation.
    async fn settle_service_work(
        &self,
        _git_dir: &Path,
    ) -> Result<Vec<String>, String> {
        return Err(String::from("unused replay service settle"));
    }

    /// Refuse push-notice display unused by the amend expectation.
    async fn show_push_notices(
        &self,
        _repository: &ScenarioRepository,
        _ledger: &mut WorkloadLedger,
    ) -> Result<(), String> {
        return Err(String::from("unused replay push notices"));
    }
}
