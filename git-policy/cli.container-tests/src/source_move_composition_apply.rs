//! What:
//!  The reusable makeTheMove composition:
//!  plan conversion,
//!  apply,
//!  format,
//!  check,
//!  commit and rollback.
//! Why:
//!  Every disk write is recorded in one undo log,
//!  so a failed step restores every written path.
//!  The capture from the TypeScript `makeTheMove` fixes the refusal sentence and restored order.

/// Import the apply family.
use crate::source_move_apply_check::{
    CheckAnswer,
    CheckRunner,
    ShellCheckRunner,
    run_check,
};
/// What:
///  `GitAnswer` is a trimmed Git answer or the no-answer case,
///  `commit_move` stages and commits the move,
///  and `refuse_uncommitted_paths` refuses when a touched path already holds someone's edit.
///  Their sibling `git` runs a bare Git command without the commit steps.
/// Why:
///  the move refuses to commit over uncommitted edits and makes its one commit with these.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await refuseUncommittedPaths({ ... }); const hash = await commitMove({ ... });
/// ```
use crate::source_move_apply_commit::{
    GitAnswer,
    commit_move,
    refuse_uncommitted_paths,
};
/// What:
///  `repository_path` spells one crate path from the repository root,
///  and `stage_every_path` stages exactly the paths the plan touches.
///  Their sibling `every_written_path` only lists those paths.
/// Why:
///  the commit names every path explicitly and never in bulk.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await stageEveryPath({ ... }); const spelled = repositoryPath({ ... });
/// ```
use crate::source_move_apply_commit_paths::{
    repository_path,
    stage_every_path,
};
/// What:
///  `PlainRustFormatter` is the real `rustfmt` runner,
///  `RustFormatter` is the seam it implements
///  and `format_rewritten_rust` formats the selected Rust files.
///  Their sibling `selected_rust_files` only picks the files.
/// Why:
///  the move formats every rewritten Rust file and records that in its undo log.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const formatted = await formatRewrittenRust({ ... });
/// ```
use crate::source_move_apply_format::{
    PlainRustFormatter,
    RustFormatter,
    format_rewritten_rust,
};
/// What:
///  `GitBackend` is the seam one Git command runs through,
///  `PlainGitBackend` is the real `git` runner and `git` runs one command through the seam.
///  Their sibling `commit_move` wraps a commit around one such command.
/// Why:
///  the runtime holds one backend and the production runtime points at the plain one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const answer = await git({ options, args }, runtime.git);
/// ```
use crate::source_move_apply_git_command::{
    GitBackend,
    PlainGitBackend,
    git,
};
/// What:
///  `GitContext` is the repository root and complete environment every Git command of one move carries.
///  Its sibling `MoveOptions` holds the whole command line instead.
/// Why:
///  each Git call of the move names the repository and that environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const context: GitContext = { repositoryRoot, environment };
/// ```
use crate::source_move_apply_options::GitContext;
/// What:
///  `apply_plan` writes one complete plan to disk.
///  Its sibling `make_the_move` wraps it with the formatter,
///  check and commit.
/// Why:
///  the move's writes must happen only after the whole plan is known.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await applyPlan({ options, plan, undo });
/// ```
use crate::source_move_apply_plan::apply_plan;
/// What:
///  `ApplyPlan` is the disk work one plan asks for:
///  moved paths,
///  rewritten files,
///  text writes and the allow list.
///  Its sibling `CompositionPlan` is the model plan the move composed before conversion.
/// Why:
///  the apply steps read the converted plan rather than the composition record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const applyPlanValue: ApplyPlan = applyPlanOf(plan);
/// ```
use crate::source_move_apply_plan_types::ApplyPlan;
/// What:
///  `UndoAnswer` is what undoing the log put back,
///  and `UndoLog` records every write of the move so a stop can reverse it.
///  Their sibling `GitAnswer` is one Git answer rather than the whole restore.
/// Why:
///  a stopped move restores every path it wrote before reporting the refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const putBack = await undo.undoAll({ ... });
/// ```
use crate::source_move_apply_undo_log::{
    UndoAnswer,
    UndoLog,
};
/// What:
///  `every_written_path` lists each path the plan touches in touch order.
///  Its sibling `repository_path` spells one of them from the repository root.
/// Why:
///  the move checks every path for uncommitted edits and names them in its revocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const written = everyWrittenPath({ plan });
/// ```
use crate::source_move_apply_written_paths::every_written_path;
/// Import the composition plan and concrete helper implementations.
use crate::source_move_composition_apply_plan::{
    apply_options_of,
    apply_plan_of,
    git_context_of,
};
/// What:
///  `from_apply` converts an apply failure into the sweep failure the move reports.
///  Its sibling `from_model` converts a model failure the same way.
/// Why:
///  every apply step returns `SourceMoveApplyError` and the move's result carries `SweepFailure`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (error) => error;
/// ```
use crate::source_move_composition_errors::from_apply;
/// What:
///  `CompositionPlan` is the move plan the composition step builds before the apply steps write it.
///  Its sibling `ApplyPlan` is its converted,
///  ordered write shape.
/// Why:
///  `make_the_move` receives one composition plan and converts it once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan: CompositionPlan = planOf({ ... });
/// ```
use crate::source_move_composition_plan::CompositionPlan;
/// What:
///  `ConcreteLinkTargets` resolves the target of a planned link move,
///  and `ConcreteTextDisagreements` answers whether a rewritten file disagrees with its planned text.
///  Their sibling a test's stand-in readers would record answers instead of reading the tree.
/// Why:
///  the production move passes the real tree readers when it applies its plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await applyPlan({ options, plan, undo, linkTargets: concreteLinkTargets, disagreements: concreteTextDisagreements });
/// ```
use crate::source_move_composition_text::{
    ConcreteLinkTargets,
    ConcreteTextDisagreements,
};
/// What:
///  `MoveOptions` is the whole command line one move runs with:
///  paths,
///  message,
///  check command and dry-run flag.
///  Its sibling `GitContext` holds only the repository root and environment.
/// Why:
///  the move reads its crate root,
///  repository root,
///  message and check command from this one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const crateRoot = options.crateRoot;
/// ```
use crate::source_move_model_records::MoveOptions;
/// What:
///  `MoveCheckReport` is the check command's word and exit code as the move reports them.
///  Its sibling `CheckAnswer` is the runner's own answer before the report shape.
/// Why:
///  the made move carries the check report when a check command ran.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const check: MoveCheckReport = { command, exitCode };
/// ```
use crate::source_move_model_report_records::MoveCheckReport;
/// Import the sweep failure type.
use crate::source_move_sweep_failure::SweepFailure;
/// Import serialization for the direct move answer.
use serde::Serialize;
/// Import sorted collections for plan conversion and deduplication.
use std::collections::BTreeSet;
/// Import path types for the crate root.
use std::path::Path;

/// The production Git backend for a real move.
static PRODUCTION_GIT: PlainGitBackend = PlainGitBackend;
/// The production Rust formatter for a real move.
static PRODUCTION_FORMATTER: PlainRustFormatter = PlainRustFormatter;
/// The production check runner for a real move.
static PRODUCTION_CHECK: ShellCheckRunner = ShellCheckRunner;

/// What:
///  The three outside programs one move starts:
///  Git,
///  the formatter and the check runner.
/// Why:
///  Production takes the bounded plain implementations,
///  while a test supplies native stand-ins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { git: execFileAsync, format: rustfmt, check: /bin/sh }
/// ```
pub struct MoveRuntime<'a> {
    /// The Git command backend.
    pub git: &'a dyn GitBackend,
    /// The Rust formatter.
    pub formatter: &'a dyn RustFormatter,
    /// The check command runner.
    pub check: &'a dyn CheckRunner,
}

/// What:
///  `impl MoveRuntime<'static>` builds the production runtime over the shared bounded programs.
/// Why:
///  the binary's own move runs with the real Git,
///  formatter and check runners,
///  while a test builds a runtime with recorded ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// MoveRuntime.production();
/// ```
impl MoveRuntime<'static> {
    /// Build the production runtime over the shared bounded programs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const runtime = { git, format: formatRewrittenRust, check: runCheck };
    /// ```
    pub fn production() -> Self {
        return Self {
            git: &PRODUCTION_GIT,
            formatter: &PRODUCTION_FORMATTER,
            check: &PRODUCTION_CHECK,
        };
    }
}

/// What:
///  What writing one plan and making its commit answered.
/// Why:
///  The folder and file moves report the starting commit,
///  formatted files,
///  check,
///  paths and hash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { startCommit, formatted, check?, paths, hash }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MadeMove {
    /// The commit the move started from.
    pub start_commit: String,
    /// Every Rust file the move formatted.
    pub formatted: Vec<String>,
    /// The check command answer,
    /// when one ran.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check: Option<MoveCheckReport>,
    /// Every path the commit names.
    pub paths: Vec<String>,
    /// The hash the wrapper answered for the commit.
    pub hash: String,
}

/// Apply a plan,
/// run the formatter,
/// check,
/// stage and commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await applyPlan(...); await formatRewrittenRust(...); await runCheck(...); await stageEveryPath(...); await commitMove(...);
/// ```
fn run_the_writes(
    options: &MoveOptions,
    edition: &str,
    runtime: &MoveRuntime<'_>,
    apply_plan_value: &ApplyPlan,
    context: &GitContext,
    written: &[String],
    start_commit: &str,
    undo: &mut UndoLog,
) -> Result<MadeMove, SweepFailure> {
    // The crate root every relative move path stands under.
    let crate_root: &Path = Path::new(options.crate_root.as_str());
    // Every planned disk change, recorded in the undo log.
    apply_plan(
        &apply_options_of(options),
        apply_plan_value,
        undo,
        &ConcreteLinkTargets,
        &ConcreteTextDisagreements,
    )
    .map_err(from_apply)?;
    // The Rust files the formatter selected.
    let formatted: Vec<String> = format_rewritten_rust(
        crate_root,
        edition,
        apply_plan_value,
        undo,
        runtime.formatter,
    )
    .map_err(from_apply)?;
    // What the check command answered, when one was given.
    let check: Option<MoveCheckReport> = match options.check_command.as_deref() {
        Some(command) => {
            let answer: CheckAnswer =
                run_check(crate_root, command, runtime.check).map_err(from_apply)?;
            Some(MoveCheckReport {
                command: answer.command,
                exit_code: answer.exit_code,
            })
        }
        None => None,
    };
    // Stage every touched path explicitly.
    stage_every_path(crate_root, context, apply_plan_value, runtime.git).map_err(from_apply)?;
    // Every written path spelled from the repository root.
    let mut paths: Vec<String> = Vec::new();
    for path in written {
        let spelled: String = repository_path(
            crate_root,
            Path::new(options.repository_root.as_str()),
            path.as_str(),
        )
        .map_err(from_apply)?;
        paths.push(spelled);
    }
    // The commit hash the wrapper answered.
    let hash: String = commit_move(
        context,
        options.message.as_deref(),
        paths.as_slice(),
        runtime.git,
    )
    .map_err(from_apply)?;
    return Ok(MadeMove {
        start_commit: start_commit.to_string(),
        formatted,
        check,
        paths,
        hash,
    });
}

/// Build the refusal sentence for a stop that put every written path back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${error.message}\nthe move stopped before its commit and put back ${count} paths to ${startCommit}...`
/// ```
fn stopped_sentence(
    stopping: &SweepFailure,
    put_back: UndoAnswer,
    start_commit: &str,
) -> String {
    // Every restored path once, in restore order.
    let mut once: Vec<String> = Vec::new();
    // The paths already named.
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for path in put_back.paths {
        if seen.insert(path.clone()) {
            once.push(path);
        }
    }
    // The restored path list clause.
    let paths_clause: String = if once.is_empty() {
        ", and had written none".to_string()
    } else {
        format!(": {}", once.join(", "))
    };
    // The Git index clause, when Git answered with an index failure.
    let index_clause: String = match put_back.index {
        GitAnswer::NoAnswer => String::new(),
        GitAnswer::Answer {
            text,
        } => format!("; Git answered for the index: {text}"),
    };
    return format!(
        "{}\nthe move stopped before its commit and put back {} paths to {}{}{}",
        stopping.message(),
        once.len(),
        start_commit,
        paths_clause,
        index_clause
    );
}

/// What:
///  Writes one plan's whole move,
///  makes its one commit,
///  and puts every path back on a stop.
/// Why:
///  A refused or failed step leaves the tree at the starting commit with the refusal naming the paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await makeTheMove({ options, plan, edition });
/// ```
pub fn make_the_move(
    options: &MoveOptions,
    plan: &CompositionPlan,
    edition: &str,
    runtime: &MoveRuntime<'_>,
) -> Result<MadeMove, SweepFailure> {
    // The crate root every relative move path stands under.
    let crate_root: &Path = Path::new(options.crate_root.as_str());
    // The apply plan with ordered text writes.
    let apply_plan_value: ApplyPlan = apply_plan_of(plan);
    // Every written path once, in touch order.
    let mut written: Vec<String> = Vec::new();
    // The paths already listed.
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for path in every_written_path(&apply_plan_value) {
        if seen.insert(path.clone()) {
            written.push(path);
        }
    }
    // The Git context of this move.
    let context: GitContext = git_context_of(options);
    // The command words asking for the starting commit.
    let rev_parse_args: Vec<String> = vec!["rev-parse".to_string(), "HEAD".to_string()];
    // What Git answered for the starting commit.
    let start_commit_output: String =
        git(&context, rev_parse_args.as_slice(), runtime.git).map_err(from_apply)?;
    // The first line of the answer, empty when Git printed none.
    let start_commit: String = start_commit_output
        .split('\n')
        .next()
        .unwrap_or("")
        .to_string();
    refuse_uncommitted_paths(
        crate_root,
        &context,
        written.as_slice(),
        start_commit.as_str(),
        runtime.git,
    )
    .map_err(from_apply)?;
    // Every write the move makes, recorded for a stop.
    let mut undo: UndoLog = UndoLog::new();
    let result: Result<MadeMove, SweepFailure> = run_the_writes(
        options,
        edition,
        runtime,
        &apply_plan_value,
        &context,
        written.as_slice(),
        start_commit.as_str(),
        &mut undo,
    );
    return match result {
        Ok(made) => Ok(made),
        Err(stopping) => {
            let put_back: UndoAnswer = match undo.undo_all(
                crate_root,
                &context,
                start_commit.as_str(),
                written.as_slice(),
                runtime.git,
            ) {
                Ok(answer) => answer,
                Err(undo_failure) => {
                    return Err(SweepFailure::Refusal(format!(
                        "{}\nthe move stopped before its commit, and putting its paths back failed: {}",
                        stopping.message(),
                        undo_failure.message()
                    )));
                }
            };
            return Err(SweepFailure::Refusal(stopped_sentence(
                &stopping,
                put_back,
                start_commit.as_str(),
            )));
        }
    };
}
