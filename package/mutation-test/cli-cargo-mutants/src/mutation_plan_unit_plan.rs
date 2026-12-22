//! What:
//!  Plans the systemd unit of every file of one launch without starting anything.
//! Why:
//!  Each file gets its own image tag,
//!  log base and unit name,
//!  and two files that derive one unit name must stop the launch before any unit runs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { planUnits } from './plan.ts';
//! ```

/// What:
///  `build_systemd_run_arguments` builds the capped transient user unit arguments.
/// Why:
///  The plan exposes one complete argument list after the systemd-run program name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildSystemdRunArguments } from './systemd-run-arguments.ts';
/// ```
use crate::container_options_systemd_run::{
    SystemdRunArgumentsInput,
    build_systemd_run_arguments,
};
/// What:
///  `CargoMutantsToolingError` is the shared operational failure returned by name builders and duplicate checks.
/// Why:
///  Rejected plans must carry the exact captured message and class name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from './error.ts';
/// ```
use crate::mutation_arguments_error::CargoMutantsToolingError;
/// What:
///  `javascript_json_string` quotes file and name text in duplicate-name refusals.
/// Why:
///  The captured refusal embeds `JSON.stringify` of both files and the shared name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(holder);
/// ```
use crate::mutation_arguments_json_text::javascript_json_string;
/// What:
///  `LauncherOptions` is the validated options record read by the planner.
/// Why:
///  The planner reads every file,
///  name prefix,
///  tag template,
///  scope,
///  timeout and container limit from one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LauncherOptions } from './options.ts';
/// ```
use crate::mutation_arguments_launcher_options::LauncherOptions;
/// What:
///  The name builders create the unit name,
///  log base and image tag of one file.
/// Why:
///  The planner shares those pure builders with the captured name fixtures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildImageTag, buildLogBase, buildUnitName } from './names.ts';
/// ```
use crate::mutation_arguments_names::{
    build_image_tag,
    build_log_base,
    build_unit_name,
};
/// What:
///  `build_task_arguments` renders the task flags forwarded after `--`.
/// Why:
///  The shell body carries the same forwarded arguments the task parser reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildTaskArguments } from './task-arguments.ts';
/// ```
use crate::mutation_arguments_task_arguments::{
    TaskArgumentRequest,
    build_task_arguments,
};
/// What:
///  `ShellBodyInput` and `build_shell_body` build the shell loop run inside the unit.
/// Why:
///  The planner needs the quoted task command and retry loop.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildShellBody } from './shell-body.ts';
/// ```
use crate::mutation_plan_shell_body::{
    ShellBodyInput,
    build_shell_body,
};
/// What:
///  `UnitEnvironmentInput` and `build_unit_environment` build the setenv entries of the unit.
/// Why:
///  The planner forwards the image tag,
///  person entries,
///  TMPDIR,
///  PATH and HOME to systemd-run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildUnitEnvironment } from './unit-environment.ts';
/// ```
use crate::mutation_plan_unit_environment::{
    UnitEnvironmentInput,
    build_unit_environment,
};
/// What:
///  `Serialize` lets tests compare unit plans with the captured JSON shape.
/// Why:
///  The fixture stores each plan with camelCase field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitPlan = { readonly file: string; ... };
/// ```
use serde::Serialize;
/// What:
///  `HashMap` is a hash table mapping a taken name to the file that took it.
///       Its sibling `BTreeMap` keeps keys sorted,
///  which this duplicate check does not need.
/// Why:
///  Every derived unit name is checked against the files before it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const units = new Map<string, string>();
/// ```
use std::collections::HashMap;

/// What:
///  `UnitPlan` is one file's campaign,
///  ready to start.
///       Every field owns its text (sibling borrowed `&str` cannot outlive the options record),
///  and `systemd_run_arguments` owns one argument per list position.
/// Why:
///  The launcher starts one unit per plan and prints each plan's words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type UnitPlan = {
///   readonly file: string;
///   readonly unit: string;
///   readonly logBase: string;
///   readonly tag: string;
///   readonly systemdRunArguments: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnitPlan {
    /// Source file this plan belongs to,
    /// in argument order.
    pub file: String,
    /// Systemd unit name without the `.service` suffix.
    pub unit: String,
    /// Log path prefix of this file's attempts.
    pub log_base: String,
    /// Image tag of this file's campaign.
    pub tag: String,
    /// Complete systemd-run argument list after the program name.
    pub systemd_run_arguments: Vec<String>,
}

/// What:
///  `claim_name` records one derived name or refuses a second file that took it.
///       `seen` borrows the map of taken names,
///  `&str` borrows the kind,
///  name and file text.
/// Why:
///  Two files with one unit name would share a unit,
///  so the launch must stop before starting either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function claimName({ seen, kind, name, file }) {
///   const holder = seen.get(name);
///   if (holder !== undefined) throw new CargoMutantsToolingError(...);
///   seen.set(name, file);
/// }
/// ```
fn claim_name(
    seen: &mut HashMap<String, String>,
    kind: &str,
    name: &str,
    file: &str,
) -> Result<(), CargoMutantsToolingError> {
    // What: Look up which earlier file took this name.
    // Why:  No entry means the name is free.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const holder = seen.get(name);
    // ```
    let holder: Option<&String> = seen.get(name);
    // What: Check whether an earlier file already took the name.
    // Why:  A collision refuses the whole launch before any unit starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (holder !== undefined) throw ...;
    // ```
    if let Some(earlier_file) = holder {
        // What: Quote both files and the shared name as JSON strings.
        // Why:  The captured sentence uses JSON.stringify around each value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // JSON.stringify(holder);
        // ```
        let quoted_holder: String = javascript_json_string(earlier_file);
        let quoted_file: String = javascript_json_string(file);
        let quoted_name: String = javascript_json_string(name);
        // What: Refuse the duplicate with the exact captured sentence.
        // Why:  The message names both files and the kind of shared name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new CargoMutantsToolingError(`${quoted_holder} and ${quoted_file} give the same ${kind} ${quoted_name}; rename one or run them in separate launches.`);
        // ```
        return Err(CargoMutantsToolingError::new(format!(
            "{quoted_holder} and {quoted_file} give the same {kind} {quoted_name}; rename one or run them in separate launches."
        )));
    }
    // What: Record the file as the first holder of this name.
    // Why:  A later file deriving the same name finds it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seen.set(name, file);
    // ```
    seen.insert(String::from(name), String::from(file));
    // What: Return success after recording the free name.
    // Why:  The planner continues to the next name or file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return;
    // ```
    return Ok(());
}

/// What:
///  `plan_units(options: &LauncherOptions) -> Result<Vec<UnitPlan>, CargoMutantsToolingError>`
///  plans one unit per file in argument order.
///       `&LauncherOptions` borrows the validated record and the result owns every plan field.
/// Why:
///  The parallel launcher gets names,
///  tags,
///  logs and capped unit arguments without launching anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// planUnits(options);
/// ```
pub fn plan_units(options: &LauncherOptions) -> Result<Vec<UnitPlan>, CargoMutantsToolingError> {
    // What: Create the map of unit names already taken.
    // Why:  Two files that collapse to one unit name must be refused.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = new Map<string, string>();
    // ```
    let mut units: HashMap<String, String> = HashMap::new();
    // What: Create the result list that keeps argument order.
    // Why:  Each file yields one plan in the order the caller listed it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plans = [];
    // ```
    let mut plans: Vec<UnitPlan> = Vec::new();
    // What: Track each file's zero-based position for the image tag.
    // Why:  The tag template's index is the file's position in the argument list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < options.files.length; index++) { ... }
    // ```
    let mut index: u64 = 0;
    while (index as usize) < options.files.len() {
        // What: Borrow this file's text.
        // Why:  Every derived name reads the file without taking it from options.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const file = options.files[index];
        // ```
        let file: &String = &options.files[index as usize];
        // What: Derive the systemd unit name of this file's campaign.
        // Why:  The unit name is checked for duplicates and names the unit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unit = buildUnitName({ prefix: options.unitPrefix, label: options.label, file });
        // ```
        let unit: String = build_unit_name(&options.unit_prefix, &options.label, file)?;
        // What: Derive the log path prefix of this file's attempts.
        // Why:  Every attempt appends its number to this base.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const logBase = buildLogBase({ directory: options.logDirectory, prefix: options.logPrefix, label: options.label, file });
        // ```
        let log_base: String = build_log_base(
            &options.log_directory,
            &options.log_prefix,
            &options.label,
            file,
        );
        // What: Claim the unit name and refuse a duplicate.
        // Why:  Two files with one unit name cannot run separate campaigns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // claimName({ seen: units, kind: 'unit name', name: unit, file });
        // ```
        claim_name(&mut units, "unit name", &unit, file)?;
        // What: Build the image tag of this file's campaign from its index.
        // Why:  Concurrent files never share an image tag.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tag = buildImageTag({ template: options.tagTemplate, label: options.label, index });
        // ```
        let tag: String = build_image_tag(&options.tag_template, &options.label, index)?;
        // What: Build the task arguments forwarded after `--`.
        // Why:  Timeout,
        //  optional build timeout and patterns,
        //  scope,
        //  limits and passes keep their captured order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const taskArguments = buildTaskArguments({ ... });
        // ```
        let task_arguments: Vec<String> = build_task_arguments(&TaskArgumentRequest {
            scope_flag: options.scope_flag.clone(),
            scope: format!("{}{}", options.scope_prefix, file),
            timeout_seconds: options.timeout_seconds,
            build_timeout_seconds: options.build_timeout_seconds,
            examine: options.examine.clone(),
            memory: options.memory.clone(),
            cpus: options.cpus.clone(),
            passes: options.passes,
        });
        // What: Build the shell body run inside the unit.
        // Why:  The body carries the quoted task command and retry loop.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const body = buildShellBody({ logBase, attempts: options.attempts, retryMarker: options.retryMarker, gateSlotPath: options.gateSlotPath, gateSlotArguments: options.gateSlotArguments, task: options.task, taskArguments });
        // ```
        let body: String = build_shell_body(&ShellBodyInput {
            log_base: &log_base,
            attempts: options.attempts as f64,
            retry_marker: &options.retry_marker,
            gate_slot_path: &options.gate_slot_path,
            gate_slot_arguments: &options.gate_slot_arguments,
            task: &options.task,
            task_arguments: &task_arguments,
        })?;
        // What: Build the unit's ordered environment entries.
        // Why:  The systemd arguments carry the same tag and launcher values.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const environment = buildUnitEnvironment({ options, tag });
        // ```
        let environment: Vec<String> = build_unit_environment(&UnitEnvironmentInput {
            options,
            tag: &tag,
        });
        // What: Build the capped systemd-run arguments for this unit.
        // Why:  The plan hands the launcher the complete argument list after the program name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const systemdRunArguments = buildSystemdRunArguments({ unit, memoryMax: options.unitMemoryMax, cpuQuota: options.unitCpuQuota, tasksMax: options.unitTasksMax, workingDirectory: options.root, environment, body });
        // ```
        let systemd_run_arguments: Vec<String> =
            build_systemd_run_arguments(&SystemdRunArgumentsInput {
                unit: &unit,
                memory_max: &options.unit_memory_max,
                cpu_quota: &options.unit_cpu_quota,
                tasks_max: options.unit_tasks_max,
                working_directory: &options.root,
                environment: &environment,
                body: &body,
            });
        // What: Push the completed plan for this file.
        // Why:  The caller receives plans in argument order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // plans.push({ file, unit, logBase, tag, systemdRunArguments });
        // ```
        plans.push(UnitPlan {
            file: file.clone(),
            unit,
            log_base,
            tag,
            systemd_run_arguments,
        });
        // What: Advance to the next file position.
        // Why:  The next file's tag uses the next zero-based index.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // index++;
        // ```
        index += 1;
    }
    // What: Return every planned unit or an earlier refusal.
    // Why:  No unit starts until every file has a unique plan.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return plans;
    // ```
    return Ok(plans);
}
