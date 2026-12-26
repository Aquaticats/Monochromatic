//! What:
//!  Starting every planned unit together and reporting which started and which did not.
//! Why:
//!  Units are independent and resumable,
//!  so one refusal stops none of the others,
//!  while a launch where any unit failed still exits nonzero.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { launchUnits } from './launch-units.ts';
//! ```

/// Import the shared runner and the started-unit record.
use crate::mutation_units_command::SharedCommandRunner;
/// Import the failure carrier used by unit starts and task joins.
use crate::mutation_units_failure::MutationUnitsError;
/// Import the start-line and wait-hint formatters.
use crate::mutation_units_report::format_wait_hint;
/// Import the started-unit record and its start helper.
use crate::mutation_units_start::{
    StartedUnit,
    start_unit,
};
/// Import the planned unit record.
use crate::mutation_units_unit_plan::UnitPlan;
/// Import serialization for fixture comparisons.
use serde::Serialize;
/// Import the boxed future type returned by the starter seam.
use std::future::Future;
/// Import the pinned box for the object-safe starter result.
use std::pin::Pin;
/// Import the runtime task set that starts units concurrently.
use tokio::task::JoinSet;

/// What:
///  Exit status of a launch where some unit did not start.
/// Why:
///  A caller waiting on the status must not take a partial launch for a full one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failedLaunchExitCode = 1;
/// ```
const FAILED_LAUNCH_EXIT_CODE: i32 = 1;

/// What:
///  `UnitStartCall` carries the unit name and systemd-run arguments to one start attempt.
///  `String` and `Vec<String>` own the texts because a concurrent start task is `'static`.
/// Why:
///  The starter seam accepts one owned call while the concrete start function reads borrowed slices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitStartCall = { unit: string; systemdRunArguments: readonly string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnitStartCall {
    /// Unit name to start.
    pub unit: String,
    /// Arguments after the systemd-run program name.
    pub systemd_run_arguments: Vec<String>,
}

/// What:
///  `UnitStarter` is the injection seam for starting one unit.
///  Its method borrows the starter read-only and returns a `'static` boxed future,
///  so a fake can record the call synchronously and the call can run in a runtime task.
/// Why:
///  Launching starts every unit concurrently and needs a shareable starter value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitStarter = (call: UnitStartCall) => Promise<StartedUnit>;
/// ```
pub trait UnitStarter {
    /// Start one unit and return its outcome.
    fn start(
        &self,
        call: UnitStartCall,
    ) -> Pin<Box<dyn Future<Output = Result<StartedUnit, MutationUnitsError>> + Send>>;
}

/// What:
///  `SystemdRunStarter` starts units through the shared program runner.
/// Why:
///  Production launching uses one stateless starter that starts systemd-run without a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const starter = startUnit;
/// ```
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemdRunStarter;

/// What:
///  `impl UnitStarter for SystemdRunStarter` forwards the call to the captured systemd-run starter.
/// Why:
///  The trait adapter keeps the concurrent launch code independent of the shared runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// start: startUnit
/// ```
impl UnitStarter for SystemdRunStarter {
    /// Start one systemd-run call through the shared runner.
    fn start(
        &self,
        call: UnitStartCall,
    ) -> Pin<Box<dyn Future<Output = Result<StartedUnit, MutationUnitsError>> + Send>> {
        return Box::pin(async move {
            // What: Build the stateless shared runner for this unit start.
            // Why: Each task starts its own child and awaits it through the shared library.
            let mut runner: SharedCommandRunner = SharedCommandRunner;
            // What: Delegate to the unit start function with owned texts.
            // Why: The call record already owns the unit name and arguments.
            return start_unit(
                call.unit.as_str(),
                call.systemd_run_arguments.as_slice(),
                &mut runner,
            )
            .await;
        });
    }
}

/// What:
///  `FailedUnit` names one unit systemd-run refused and the file whose campaign it was to run.
/// Why:
///  The summary lists each refused file and unit in file order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FailedUnit = { unit: string; file: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FailedUnit {
    /// Unit name that did not start.
    pub unit: String,
    /// Source file belonging to that unit.
    pub file: String,
}

/// What:
///  `LaunchOutcome` is what starting every planned unit produced:
///  printed lines,
///  started names,
///  failed units and the process exit status.
///  `Vec<String>` owns the printed lines and started names because the caller prints them later.
/// Why:
///  The launcher prints the lines and exits with the recorded status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LaunchOutcome = {
///   readonly lines: readonly string[];
///   readonly started: readonly string[];
///   readonly failed: readonly FailedUnit[];
///   readonly exitCode: number;
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LaunchOutcome {
    /// One line per unit,
    /// then a summary,
    /// then the wait hint when any started.
    pub lines: Vec<String>,
    /// Names of units that started,
    /// in file order.
    pub started: Vec<String>,
    /// Units that did not start,
    /// in file order.
    pub failed: Vec<FailedUnit>,
    /// Zero when every unit started,
    /// one when any did not.
    pub exit_code: i32,
}

/// What:
///  Start every planned unit concurrently and build the launch outcome.
/// Why:
///  All starts are issued in plan order,
///  one refusal does not stop the others,
///  and the wait hint lists only units that started.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcomes = await Promise.all(plans.map(async (plan) => ({
///   plan,
///   started: await start({ unit: plan.unit, systemdRunArguments: plan.systemdRunArguments }),
/// })));
/// ```
pub async fn launch_units(
    plans: &[UnitPlan],
    starter: &dyn UnitStarter,
    also_wait_for: &[String],
) -> Result<LaunchOutcome, MutationUnitsError> {
    // What: Create the runtime task set that starts the units concurrently.
    // Why: Every unit start runs as its own task while results return by plan index.
    let mut tasks: JoinSet<(usize, Result<StartedUnit, MutationUnitsError>)> = JoinSet::new();
    // What: Issue every starter call synchronously in plan order before spawning.
    // Why: This keeps the observed call order the same as TypeScript's Promise.all mapping.
    for (index, plan) in plans.iter().enumerate() {
        // What: Build the owned call record from the plan.
        // Why: The spawned task must own every text it uses.
        let call: UnitStartCall = UnitStartCall {
            unit: plan.unit.clone(),
            systemd_run_arguments: plan.systemd_run_arguments.clone(),
        };
        // What: Ask the starter for the start future.
        // Why: A stand-in records the call at this point in plan order.
        let started_future = starter.start(call);
        // What: Spawn one runtime task for that start future and its plan index.
        // Why: JoinSet collects completion order while the index restores plan order.
        tasks.spawn(async move {
            let started = started_future.await;
            return (index, started);
        });
    }
    // What: Reserve one result slot per plan.
    // Why: Concurrent tasks may finish in any order.
    let mut results: Vec<Option<Result<StartedUnit, MutationUnitsError>>> =
        (0..plans.len()).map(|_| return None).collect();
    // What: Await every spawned start task.
    // Why: The outcome needs every unit's result before it can report.
    while let Some(joined) = tasks.join_next().await {
        // What: Match the runtime join result.
        // Why: A cancelled or panicking task is an unexpected host failure.
        let (index, started) = match joined {
            Ok(value) => value,
            Err(error) => {
                return Err(MutationUnitsError::unexpected(
                    "Error",
                    format!("waiting for a unit start task failed: {error}"),
                ));
            }
        };
        results[index] = Some(started);
    }
    // What: Collect outcomes in plan order while building printed lines.
    // Why: Every output list keeps the file order TypeScript produced.
    let mut lines: Vec<String> = Vec::<String>::new();
    let mut started_names: Vec<String> = Vec::<String>::new();
    let mut failed_units: Vec<FailedUnit> = Vec::<FailedUnit>::new();
    for (index, plan) in plans.iter().enumerate() {
        // What: Take this plan's result out of the slot.
        // Why: Each index has exactly one task result.
        let outcome: Result<StartedUnit, MutationUnitsError> = match results[index].take() {
            Some(value) => value,
            None => {
                return Err(MutationUnitsError::unexpected(
                    "Error",
                    "a unit start task produced no outcome",
                ));
            }
        };
        // What: Match the unit outcome or propagate a starter failure.
        // Why: A start error rejects the whole launch as TypeScript's Promise.all did.
        let started: StartedUnit = outcome?;
        // What: Print the unit's own line first.
        // Why: Every unit gets one line before any summary.
        lines.push(started.line.clone());
        // What: Branch on whether the unit started.
        // Why: Started units join the wait hint and refused units join the summary.
        if started.started {
            started_names.push(plan.unit.clone());
        } else {
            failed_units.push(FailedUnit {
                unit: plan.unit.clone(),
                file: plan.file.clone(),
            });
        }
    }
    // What: Add the refusal summary when any unit did not start.
    // Why: The caller sees how many started and how to relaunch the failed files.
    if !failed_units.is_empty() {
        lines.push(format!(
            "Started {} of {} units; {} did not start:",
            started_names.len(),
            plans.len(),
            failed_units.len()
        ));
        for failure in &failed_units {
            lines.push(format!(
                "- {} ({}); the systemd-run error is on that unit's line above",
                failure.file, failure.unit
            ));
        }
        lines.push(String::from(
            "The units that started keep running: they are independent, and a stopped one resumes when launched again.",
        ));
        lines.push(String::from(
            "To start the failed files, launch only them under another label: a tag belongs to a file's position in the list, so the same label would reuse the tags of the running units.",
        ));
    }
    // What: Add the wait hint when at least one unit started.
    // Why: The hint lists also-waited units before the started file units.
    if !started_names.is_empty() {
        let mut wait_units: Vec<String> = also_wait_for.to_vec();
        wait_units.extend(started_names.iter().cloned());
        lines.push(format_wait_hint(wait_units.as_slice()));
    }
    // What: Choose the exit status from whether any unit failed.
    // Why: Zero means every unit started and one means a partial launch.
    let exit_code: i32 = if failed_units.is_empty() {
        0
    } else {
        FAILED_LAUNCH_EXIT_CODE
    };
    // What: Return the typed outcome record.
    // Why: The caller prints its lines and uses its status.
    return Ok(LaunchOutcome {
        lines,
        started: started_names,
        failed: failed_units,
        exit_code,
    });
}

/// What:
///  Start every planned unit through the shared systemd-run starter.
/// Why:
///  This is the production integration point for actual execution later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await launchUnits({ plans, alsoWaitFor });
/// ```
pub async fn launch_units_with_shared_runner(
    plans: &[UnitPlan],
    also_wait_for: &[String],
) -> Result<LaunchOutcome, MutationUnitsError> {
    // What: Build the stateless production starter.
    // Why: Each unit starts through the shared program-watching library.
    let starter: SystemdRunStarter = SystemdRunStarter;
    // What: Delegate to the injectable entry point with that starter.
    // Why: Production and capture tests share one outcome builder.
    return launch_units(plans, &starter, also_wait_for).await;
}
