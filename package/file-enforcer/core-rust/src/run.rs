//! What:
//!  Execute one command (`write`,
//! `check` or `explain`) against a worktree and report through an event sink.
//! Why:
//!  The server calls this under its write lock and the in-process path calls it directly,
//! so both behave the same;
//!  the exit code is decided here:
//! 0 clean,
//! 1 drift or rule failure,
//! 2 bad config.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function run(request: RunRequest, registry: RuleRegistry, sink: EventSink): number
//! ```

/// Imports `ConfigScope`,
/// `decode_config` from `crate::config_decode`.
use crate::config_decode::{
    ConfigScope,
    decode_config,
};
/// Imports `load_config_file` from `crate::config_load`.
use crate::config_load::load_config_file;
/// Imports `Diagnostic` from `crate::diagnostic`.
use crate::diagnostic::Diagnostic;
/// Imports `Drift`,
/// `compute_drift` from `crate::drift`.
use crate::drift::{
    Drift,
    compute_drift,
};
/// Imports `EventSink` from `crate::event`.
use crate::event::EventSink;
/// Imports `explain`,
/// `normalize_target` from `crate::explain`.
use crate::explain::{
    explain,
    normalize_target,
};
/// Imports `OutputScope`,
/// `select_drifts` from `crate::output_scope`.
use crate::output_scope::{
    OutputScope,
    select_drifts,
};
/// Imports `PlanReport`,
/// `plan_run`,
/// `plan_run_with_cache` from `crate::plan`.
use crate::plan::{
    PlanReport,
    plan_run,
    plan_run_with_cache,
};
/// Imports `WatchCache` from `crate::watch_cache`.
use crate::watch_cache::WatchCache;
/// Imports `RuleRegistry` from `crate::registry`.
use crate::registry::RuleRegistry;
/// Imports `Rule` from `crate::rule`.
use crate::rule::Rule;
/// Imports `finish_check`,
/// `finish_write` from `crate::run_finish`.
use crate::run_finish::{
    finish_check,
    finish_write,
};
/// Imports `Observed` from `crate::view_types`.
use crate::view_types::Observed;
/// Imports `BTreeMap` from `std::collections`.
///  `BTreeMap` is a sorted map from owned text to a value
/// (TS:
/// a `Map`,
/// iterated in key order).
use std::collections::BTreeMap;
/// Imports `Path`,
/// `PathBuf` from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///   Exit code `0`.
///   `i32` is a signed 32-bit integer,
/// the type process exit codes use.
/// Why:
///   Every generated file is up to date and no rule failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const EXIT_CLEAN = 0;
/// ```
pub const EXIT_CLEAN: i32 = 0;
/// What:
///   Exit code `1`.
/// Why:
///   Scripts can tell that files differ from their rules,
///   or a rule failed,
///   apart from a mistake in how the tool was called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const EXIT_DRIFT = 1;
/// ```
pub const EXIT_DRIFT: i32 = 1;
/// What:
///   Exit code `2`.
/// Why:
///   The command line or the config is wrong,
///   so nothing was planned.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const EXIT_USAGE = 2;
/// ```
pub const EXIT_USAGE: i32 = 2;

/// How many times a write replans after a read file changed before it gives up.
const REPLAN_LIMIT: usize = 3;

/// What:
///  Which command to run.
/// Why:
///  One request type serves the server protocol and the in-process path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunMode = { kind: 'write' } | { kind: 'check'; expectedDir?: string } | { kind: 'explain'; path: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RunMode {
    /// Regenerate every drifted file.
    Write,
    /// Report drift;
    /// optionally write the paired trees.
    Check {
        /// Directory for `actual/` and `expected/` trees.
        expected_dir: Option<PathBuf>,
    },
    /// Say which rules read or write a path.
    Explain {
        /// The path as typed.
        path: String,
    },
}

/// What:
///  Everything a run needs:
/// the worktree root,
/// the config file,
/// its scope,
/// the mode and which outputs the mode covers.
/// Why:
///  Each server request carries its canonical config path and options;
/// the config is re-read every run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RunRequest = { root: string; configPath: string; scope: ConfigScope; mode: RunMode; outputs: OutputScope };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RunRequest {
    /// Worktree root (or the home directory for per-user runs).
    pub root: PathBuf,
    /// Config file path.
    pub config_path: PathBuf,
    /// Repository or per-user config.
    pub scope: ConfigScope,
    /// The command.
    pub mode: RunMode,
    /// Which outputs `write` and `check` cover;
    /// `explain` ignores it.
    pub outputs: OutputScope,
}

/// What:
///  Emit a list of diagnostics as `error` events.
/// Why:
///  Config and rule problems share one shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emitErrors(sink: EventSink, errors: Diagnostic[]): void
/// ```
pub fn emit_errors(
    sink: &mut dyn EventSink,
    errors: &[Diagnostic],
) {
    for error in errors {
        sink.emit(error.to_event("error"));
    }
}

/// What:
///  Load,
/// decode and build the rules of a config;
/// `Err` carries the exit code and the diagnostics already emitted.
/// Why:
///  Any failure here is a bad config:
/// exit code 2.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function loadRules(request: RunRequest, registry: RuleRegistry, sink: EventSink): Rule[] | number
/// ```
pub fn load_rules(
    request: &RunRequest,
    registry: &RuleRegistry,
    sink: &mut dyn EventSink,
) -> Result<Vec<Box<dyn Rule>>, i32> {
    let document = match load_config_file(&request.config_path) {
        Ok(document) => document,
        Err(error) => {
            emit_errors(sink, &[error]);
            return Err(EXIT_USAGE);
        }
    };
    let display = request.config_path.display().to_string();
    let config = match decode_config(&document, request.scope, &display) {
        Ok(config) => config,
        Err(errors) => {
            emit_errors(sink, &errors);
            return Err(EXIT_USAGE);
        }
    };
    match registry.build(&config) {
        Ok(rules) => return Ok(rules),
        Err(errors) => {
            emit_errors(sink, &errors);
            return Err(EXIT_USAGE);
        }
    }
}

/// What:
///  Emit a plan's warnings as `warning` events.
/// Why:
///  A kind that is not wired is a warning,
/// never drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emitWarnings(sink: EventSink, report: PlanReport): void
/// ```
pub(crate) fn emit_warnings(
    sink: &mut dyn EventSink,
    report: &PlanReport,
) {
    for warning in &report.warnings {
        sink.emit(warning.to_event("warning"));
    }
}

/// What:
///  Plan the run and compute its drift,
/// replanning while a file the plan read changes under it.
/// Why:
///  Snapshot revalidation:
/// a plan built on files that changed since is discarded and redone,
/// so `write` never publishes from stale reads.
/// The race with writers that do not use the server is documented,
/// not denied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planAndDiff(root: string, rules: Rule[], revalidate: boolean, outputs: OutputScope): [PlanReport, Drift[]]
/// ```
fn plan_and_diff(
    root: &Path,
    rules: &[Box<dyn Rule>],
    revalidate: bool,
    outputs: OutputScope,
) -> Result<(PlanReport, Vec<Drift>), Diagnostic> {
    return plan_and_diff_with_cache(root, rules, revalidate, outputs, None);
}

/// What:
///  Plan and diff,
/// handing the watch cache back and forth when one is supplied.
/// Why:
///  Watch reuses copies and rule plans between rounds;
/// `check` and `write` pass no cache and read everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planAndDiffWithCache(root, rules, revalidate, outputs, cache?: { value: WatchCache }): [PlanReport, Drift[]]
/// ```
/// What:
///  Put the view's cache back where the caller keeps it.
/// Why:
///  Every return path keeps the next watch round incremental,
/// including failures that still leave usable copies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function returnCache(cache: { value?: WatchCache }, view: View): void
/// ```
fn return_cache(
    cache: &mut Option<&mut WatchCache>,
    view: &mut crate::view::View,
) {
    if let Some(slot) = cache.as_deref_mut()
        && let Some(used) = view.take_cache()
    {
        *slot = used;
    }
}

/// What:
///  Plan and diff with an optional persistent watch cache.
/// Why:
///  Watch keeps copies and rule plans between rounds;
/// `check` and `write` pass no cache and read everything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planAndDiffWithCache(root, rules, revalidate, outputs, cache?): [PlanReport, Drift[]]
/// ```
pub(crate) fn plan_and_diff_with_cache(
    root: &Path,
    rules: &[Box<dyn Rule>],
    revalidate: bool,
    outputs: OutputScope,
    mut cache: Option<&mut WatchCache>,
) -> Result<(PlanReport, Vec<Drift>), Diagnostic> {
    let mut attempts = 0;
    let mut pending: Option<WatchCache> = match cache.as_deref_mut() {
        Some(slot) => Some(std::mem::take(slot)),
        None => None,
    };
    loop {
        let mut report = match pending.take() {
            Some(value) => plan_run_with_cache(root, rules, Some(value)),
            None => plan_run(root, rules),
        };
        attempts += 1;
        if !report.errors.is_empty() {
            return_cache(&mut cache, &mut report.view);
            return Ok((report, Vec::new()));
        }
        let all_drifts = match compute_drift(&mut report) {
            Ok(value) => value,
            Err(error) => {
                return_cache(&mut cache, &mut report.view);
                return Err(error);
            }
        };
        // The scope filter reads `.gitignore` files through the view, before the revalidation below, so those reads are checked too.
        let drifts = match select_drifts(&mut report.view, all_drifts, outputs) {
            Ok(value) => value,
            Err(error) => {
                return_cache(&mut cache, &mut report.view);
                return Err(error);
            }
        };
        let changed = if revalidate {
            match report.view.changed_paths() {
                Ok(value) => value,
                Err(error) => {
                    return_cache(&mut cache, &mut report.view);
                    return Err(error);
                }
            }
        } else {
            Vec::new()
        };
        if changed.is_empty() {
            return_cache(&mut cache, &mut report.view);
            return Ok((report, drifts));
        }
        if let Some(mut used) = report.view.take_cache() {
            used.clear_all();
            pending = Some(used);
        }
        if attempts >= REPLAN_LIMIT {
            if let Some(slot) = cache.as_deref_mut()
                && let Some(used) = pending.take()
            {
                *slot = used;
            }
            let message = format!(
                "{} changed while the plan was being built, {attempts} times in a row",
                changed.join(", ")
            );
            return Err(Diagnostic::new("snapshot-changed", &message)
                .with_hint("stop the other writer and run again"));
        }
    }
}

/// What:
///  Run one request and return the exit code.
/// Why:
///  The single entry point under both the server and the in-process path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function run(request: RunRequest, registry: RuleRegistry, sink: EventSink): number
/// ```
pub fn run(
    request: &RunRequest,
    registry: &RuleRegistry,
    sink: &mut dyn EventSink,
) -> i32 {
    let mut paths = WatchPaths::default();
    return run_detailed(request, registry, sink, &mut paths);
}

/// What:
///  The repo-relative paths a run depended on:
/// files read or planned,
/// directories listed,
/// and the state a write left each path it changed in.
/// Why:
///  `watch` watches exactly these,
/// so its set cannot be narrower than what the run read,
/// and it needs the written states to recognize its own write in a later round.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WatchPaths = { files: string[]; directories: string[]; unsettledSources: string[]; writtenStates: Map<string, Observed> };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct WatchPaths {
    /// Files read,
    /// planned or observed (absent ones included).
    pub files: Vec<String>,
    /// Directories listed (absent ones included).
    pub directories: Vec<String>,
    /// Files read whose text holds unresolved Git conflict markers.
    /// Why:
    ///  Watch names them and keeps their generated copies as they were.
    pub unsettled_sources: Vec<String>,
    /// The state each path a write changed was left in,
    /// keyed by repo-relative path.
    pub written_states: BTreeMap<String, Observed>,
}

/// What:
///  Run one request,
/// also reporting the paths the run depended on.
/// Why:
///  The server's `watch` calls this to learn what to watch after each cycle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runDetailed(request: RunRequest, registry: RuleRegistry, sink: EventSink, paths: WatchPaths): number
/// ```
pub fn run_detailed(
    request: &RunRequest,
    registry: &RuleRegistry,
    sink: &mut dyn EventSink,
    paths: &mut WatchPaths,
) -> i32 {
    let rules = match load_rules(request, registry, sink) {
        Ok(rules) => rules,
        Err(code) => return code,
    };
    let is_write = request.mode == RunMode::Write;
    let outputs = if matches!(request.mode, RunMode::Explain { .. }) {
        OutputScope::All
    } else {
        request.outputs
    };
    let (report, drifts) = match plan_and_diff(&request.root, &rules, is_write, outputs) {
        Ok(pair) => pair,
        Err(error) => {
            emit_errors(sink, &[error]);
            return EXIT_DRIFT;
        }
    };
    let (read_files, read_directories) = report.view.read_paths();
    paths.files = read_files;
    paths.directories = read_directories;
    paths.unsettled_sources = report.view.unsettled_sources();
    emit_warnings(sink, &report);
    if !report.errors.is_empty() {
        emit_errors(sink, &report.errors);
        return EXIT_DRIFT;
    }
    if let RunMode::Explain {
        path,
    } = &request.mode
    {
        for event in explain(&report, &normalize_target(&request.root, path)) {
            sink.emit(event);
        }
        return EXIT_CLEAN;
    }
    match &request.mode {
        RunMode::Check {
            expected_dir,
        } => return finish_check(request, sink, &drifts, expected_dir),
        _ => return finish_write(request, sink, &report, &drifts, paths),
    }
}
