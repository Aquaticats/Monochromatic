//! Start one release gate as a transient systemd unit and answer where it is.
//!
//! What:
//!  Validates the label,
//!  checks that the worktree holds the package,
//!  derives the unit and log,
//!  creates the log folder,
//!  and queues the unit over the injected launcher.
//! Why:
//!  The command answers at once and the verdict is read from the log later.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { startGateUnit } from './native-gate-start.ts';
//! ```

/// Import the gate caps record.
///
/// What:
///     `GateCaps` supplies the unit and container bounds.
/// Why:
///     the unit arguments and shell body read them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GateCaps } from './native-gate-caps.ts';
/// ```
use crate::gate_scope_caps::GateCaps;
/// Import path answers and path-kind lookup.
///
/// What:
///     `gate_log_path`,
///     `gate_worktree_path` and `path_kind_of` derive the unit worktree and log and test the package folder.
/// Why:
///     startup checks the worktree before systemd would fail at `CHDIR`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateLogPath, gateWorktreePath, pathKindOf } from './native-gate-paths.ts';
/// ```
use crate::gate_scope_paths::{
    PathKind,
    gate_log_path,
    gate_worktree_path,
    path_kind_of,
};
/// Import the command outcome type carried by a launcher answer.
///
/// What:
///     `GateCommandOutcome` holds the start's status and output streams.
/// Why:
///     the start reads the lines a queued unit printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandOutcome = { status: number; stdout: string; stderr: string; timedOut: boolean };
/// ```
use crate::gate_scope_run::GateCommandOutcome;
/// Import the unit argument builder.
///
/// What:
///     `gate_unit_arguments` writes the complete `systemd-run` argument array.
/// Why:
///     the start uses one builder shared with the unit fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateUnitArguments } from './native-gate-unit.ts';
/// ```
use crate::gate_scope_unit::gate_unit_arguments;
/// Import the injected unit-launch operation.
///
/// What:
///     `Source` names the production and test implementations of queueing a unit.
/// Why:
///     the start depends on the injected operation rather than starting `systemd-run` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateCommandOrThrow } from './native-gate-run.ts';
/// ```
use crate::gate_scope_unit_launcher::{
    SharedUnitLauncher,
    UnitLauncher,
};
/// Import the local moment and unit naming rules.
///
/// What:
///     `LocalMoment`,
///     `local_stamp`,
///     `gate_unit_name` and `gate_label_problems` build and validate the unit name.
/// Why:
///     the label and stamp are refused before the unit is queued.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateLabelProblems, gateUnitName, localStamp } from './native-gate-unit-name.ts';
/// ```
use crate::gate_scope_unit_name::{
    LocalMoment,
    gate_label_problems,
    gate_unit_name,
    local_stamp,
};
/// Import the gate refusal type.
///
/// What:
///     `NativeGateError` is the gate commands' person-actionable refusal.
/// Why:
///     a bad label or worktree is reported as one sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NativeGateError } from './native-gate-error.ts';
/// ```
use crate::gate_verdict_error::NativeGateError;
/// Import the lexical path resolver.
///
/// What:
///     `resolve_path` resolves the log directory before creation.
/// Why:
///     the log folder is made at the absolute path systemd will write to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(logDirectory)
/// ```
use crate::release_smoke_paths::resolve_path;
/// Import the JavaScript whitespace trimmer.
///
/// What:
///     `trim_javascript_whitespace` filters blank output lines the way the TypeScript does.
/// Why:
///     only non-blank lines the start printed are passed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// line.trim() !== ''
/// ```
use monochromatic_javascript_text::trim_javascript as trim_javascript_whitespace;
/// Import path handling for resolving the log folder.
///
/// What:
///     `Path` is Rust's borrowed filesystem path.
/// Why:
///     the log directory is resolved before it is created.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::Path;

/// Milliseconds a start may take before it is stopped.
///
/// What:
///     `GATE_START_DEADLINE_MILLISECONDS` is 120000.
/// Why:
///     `systemd-run` queues the unit and answers well under a second;
///     the bound stops one that never answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const gateStartDeadlineMilliseconds = 120_000;
/// ```
pub const GATE_START_DEADLINE_MILLISECONDS: u64 = 120_000;

/// The folder segments of the package a gate works on.
///
/// What:
///     `GATE_PACKAGE_SEGMENTS` is `package`,
///     `git-policy`,
///     `cli`.
/// Why:
///     a worktree without this folder has nothing to gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gatePackageSegments = ['package', 'git-policy', 'cli'] as const;
/// ```
pub const GATE_PACKAGE_SEGMENTS: [&str; 3] = ["package", "git-policy", "cli"];

/// The unit,
/// log and worktree one started gate answers with.
///
/// What:
///     `StartedGate` owns the three absolute names;
///     its sibling a tuple would lose which path is which.
/// Why:
///     main tip passes the unit and worktree to the checks beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartedGate = { unit: string; log: string; worktree: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StartedGate {
    /// The unit's name,
    /// without `.service`.
    pub unit: String,
    /// Absolute path of the gate's log file.
    pub log: String,
    /// Absolute path of the worktree the gate runs in.
    pub worktree: String,
}

/// Inputs for starting one gate unit.
///
/// What:
///     `StartGateUnitInput` holds the repository,
///     worktree,
///     label,
///     log folder,
///     caps,
///     moment and print callback;
///     its sibling many positional arguments could be swapped.
/// Why:
///     the launch CLI and tests construct one named input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Input = { repository, worktree, label, logDirectory, caps, moment, print };
/// ```
pub struct StartGateUnitInput<'a> {
    /// The checkout the worktree belongs to.
    pub repository: &'a str,
    /// The worktree name under the worktrees folder,
    /// or an absolute path.
    pub worktree: &'a str,
    /// What the gate covers,
    /// in lowercase letters,
    /// digits and hyphens.
    pub label: &'a str,
    /// The folder the gate log is written to.
    pub log_directory: &'a str,
    /// The caps of the unit and its container.
    pub caps: &'a GateCaps,
    /// The moment the unit name is stamped with.
    pub moment: LocalMoment,
    /// Prints one line of the launch's output.
    pub print: &'a mut dyn FnMut(&str),
}

/// Start one gate unit through the production shared launcher.
///
/// What:
///     calls `start_gate_unit_with_launcher` with `SharedUnitLauncher`.
/// Why:
///     production starts units only through the shared bounded runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startGateUnit({ repository, worktree, label, logDirectory, caps, moment, print });
/// ```
pub fn start_gate_unit(input: StartGateUnitInput<'_>) -> Result<StartedGate, NativeGateError> {
    let mut shared: SharedUnitLauncher = SharedUnitLauncher;
    return start_gate_unit_with_launcher(input, &mut shared);
}

/// Start one gate unit over an injected unit launcher.
///
/// What:
///     performs the label,
///     package,
///     unit,
///     log and folder checks,
///     then asks `launcher` to queue the unit and prints its lines and answer line.
/// Why:
///     tests start no real systemd unit and production passes the shared launcher.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await startGateUnit({ ...fields, launch: standIn });
/// ```
pub fn start_gate_unit_with_launcher(
    input: StartGateUnitInput<'_>,
    launcher: &mut dyn UnitLauncher,
) -> Result<StartedGate, NativeGateError> {
    let label_problems: Vec<String> = gate_label_problems(input.label);
    if !label_problems.is_empty() {
        return Err(NativeGateError::new(label_problems.join("\n")));
    }
    let worktree_path: String = gate_worktree_path(input.repository, input.worktree)?;
    let package_path: String = git_policy_rented_try::guest_script_host_paths::join_posix(&[
        worktree_path.clone(),
        String::from(GATE_PACKAGE_SEGMENTS[0]),
        String::from(GATE_PACKAGE_SEGMENTS[1]),
        String::from(GATE_PACKAGE_SEGMENTS[2]),
    ]);
    let holds_package: bool = path_kind_of(package_path.as_str())? != PathKind::Missing;
    if !holds_package {
        return Err(NativeGateError::new(format!(
            "{worktree_path} holds no {}, so there is nothing there to gate; pass a worktree name under the repository's worktrees folder or the worktree's full path.",
            GATE_PACKAGE_SEGMENTS.join("/")
        )));
    }
    let stamp: String = local_stamp(input.moment)?;
    let unit: String = gate_unit_name(input.label, stamp.as_str());
    let log: String = gate_log_path(input.log_directory, unit.as_str())?;
    let resolved_log_directory: String = match resolve_path(Path::new(input.log_directory)) {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(error) => {
            return Err(NativeGateError::new(format!(
                "the log folder {} could not be resolved: {}",
                input.log_directory, error
            )));
        }
    };
    if let Err(error) = std::fs::create_dir_all(resolved_log_directory.as_str()) {
        return Err(NativeGateError::new(format!(
            "the log folder {resolved_log_directory} could not be made: {error}"
        )));
    }
    let arguments: Vec<String> = gate_unit_arguments(
        unit.as_str(),
        worktree_path.as_str(),
        log.as_str(),
        input.caps,
    );
    let started: GateCommandOutcome =
        launcher.launch(arguments.as_slice(), GATE_START_DEADLINE_MILLISECONDS)?;
    for line in started.stdout.split('\n') {
        if !trim_javascript_whitespace(line).is_empty() {
            (input.print)(line);
        }
    }
    for line in started.stderr.split('\n') {
        if !trim_javascript_whitespace(line).is_empty() {
            (input.print)(line);
        }
    }
    (input.print)(format!("{unit}.service={log}").as_str());
    return Ok(StartedGate {
        unit,
        log,
        worktree: worktree_path,
    });
}
