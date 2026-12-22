//! The planted task and controls-unit plan of a parallel launch.
//!
//! What:
//!  Names the planted controls task and skip entry,
//!  lists launcher-owned variables,
//!  reads the controls-only image option and builds one capped controls unit.
//! Why:
//!  The launcher starts the controls of each image beside the campaign units,
//!  never through the campaign units themselves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-parallel.ts: plantedTask, skipPlantedEntry,
//! // authoritativeVariables, imageOptionOf, planControlsUnit
//! ```

/// Import the shared mutation-argument tooling error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CargoMutantsToolingError } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the shared launcher options record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { LauncherOptions } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions;
/// Import JavaScript-compatible string quoting for name refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(name);
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_json_text::javascript_json_string;
/// Import the shared unit name and log path builders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildLogBase, buildUnitName } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_names::{
    build_log_base,
    build_unit_name,
};
/// Import the compact JSON writer for option refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(options);
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json::JsValue;
/// Import the compact JSON serializer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(options);
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_json_write::stringify_compact;
/// Import the shared systemd-run argument builder input and builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildSystemdRunArguments } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_systemd_run::{
    SystemdRunArgumentsInput,
    build_systemd_run_arguments,
};
/// Import the shared unit environment builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildUnitEnvironment } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_environment::build_unit_environment;
/// Import the shared full image ID check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isContentAddressedId } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_images::is_content_addressed_id;
/// Import the shared shell body request and builder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { buildShellBody } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_shell_body::{
    ShellBodyRequest,
    build_shell_body,
};
/// Import the coordination variable name beside the tag variable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// plantedUnitsEnvironmentVariable
/// ```
use crate::planted_units_control_units::PLANTED_UNITS_ENVIRONMENT_VARIABLE;

/// Mise task that runs only the planted controls over one image and records their pass.
///
/// What:
///  A static borrowed task target because this launcher and the launcher main name the same task.
/// Why:
///  The controls unit runs only the planted controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const plantedTask = '//package/git-policy/cli:native:mutation:planted';
/// ```
pub const PLANTED_TASK: &str = "//package/git-policy/cli:native:mutation:planted";

/// Environment entry a person may pass to skip the planted controls without proof.
///
/// What:
///  A static borrowed exact `NAME=value` entry.
/// Why:
///  The launch checks this entry verbatim and otherwise runs the controls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const skipPlantedEntry = 'NATIVE_MUTATION_SKIP_PLANTED=1';
/// ```
pub const SKIP_PLANTED_ENTRY: &str = "NATIVE_MUTATION_SKIP_PLANTED=1";

/// Characters of the image ID that name its controls unit.
///
/// What:
///  A `usize` count because it indexes the image text.
/// Why:
///  The controls unit is per image and its name carries the image prefix.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const imageNameLength = 12;
/// ```
const IMAGE_NAME_LENGTH: usize = 12;

/// List the environment variables the launcher owns that a `--setenv` must not replace.
///
/// What:
///  Returns the tag variable first and the coordination variable second.
/// Why:
///  The tag decides which image a unit runs and the coordination variable holds the proof unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// authoritativeVariables(options): readonly string[]
/// ```
pub fn authoritative_variables(options: &LauncherOptions) -> Vec<String> {
    // What: Build the two owned variable names in the captured order.
    // Why: Refusal messages list them in that order.
    return vec![
        options.tag_environment_variable.clone(),
        PLANTED_UNITS_ENVIRONMENT_VARIABLE.to_string(),
    ];
}

/// Read the `--image <full image ID>` option the launcher gives the controls-only task.
///
/// What:
///  Returns the image ID,
///  no element when no option is given,
///  and a tooling refusal for every other shape.
/// Why:
///  The controls-only task accepts one full content-addressed image ID.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// imageOptionOf(options): readonly string[]
/// ```
pub fn image_option_of(options: &[String]) -> Result<Vec<String>, CargoMutantsToolingError> {
    // What: Return no image when the task received no unrecognized arguments.
    // Why: A hand-run task resolves the gate tag itself.
    if options.is_empty() {
        return Ok(Vec::new());
    }
    // What: Match exactly two elements with `--image` first and a full ID second.
    // Why: Surplus arguments or a short ID refuse the task.
    if options.len() == 2
        && options[0] == "--image"
        && is_content_addressed_id(options[1].as_str())
    {
        // What: Return the accepted full image ID as the only element.
        // Why: TypeScript returns a one-element array.
        return Ok(vec![options[1].clone()]);
    }
    // What: Render the rejected option list as compact JSON.
    // Why: The refusal quotes the exact arguments the task received.
    let shown: String = stringify_compact(&JsValue::strings(options));
    return Err(CargoMutantsToolingError::new(format!(
        "The controls-only task takes --memory, --cpus, --pids-limit and one --image <full image ID>, got {shown}."
    )));
}

/// One planned controls unit with its log path and systemd-run arguments.
///
/// What:
///  `unit` and `log` own their paths and `systemd_run_arguments` owns the argument list,
///  because the launcher starts the unit after planning returns.
/// Why:
///  The launcher records the unit name and log path in the campaign environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Planned = {
///   readonly unit: string;
///   readonly log: string;
///   readonly systemdRunArguments: readonly string[];
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedControlsUnit {
    /// Systemd unit name of the controls unit.
    pub unit: String,
    /// Path of the unit's first attempt log.
    pub log: String,
    /// Arguments passed after the `systemd-run` program name.
    pub systemd_run_arguments: Vec<String>,
}

/// Plan one capped controls unit for an image.
///
/// What:
///  Derives the unique unit name and log base,
///  refuses a name a campaign unit already has,
///  and builds the environment,
///  shell body and systemd-run arguments,
///  passing the inspected image ID rather than its tag.
/// Why:
///  The unit runs the planted controls over that exact image when a gate slot frees.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// planControlsUnit({ options, image, tag, taken, launchToken }): Planned
/// ```
pub fn plan_controls_unit(
    options: &LauncherOptions,
    image: &str,
    tag: &str,
    taken: &[String],
    launch_token: &str,
) -> Result<PlannedControlsUnit, CargoMutantsToolingError> {
    // What: Take the leading image characters that name the controls unit.
    // Why: The controls are per image rather than per source file.
    let image_name: String = image.chars().take(IMAGE_NAME_LENGTH).collect();
    // What: Build the stand-in file name from the image prefix and launch token.
    // Why: A unique token makes another launch's unit of the same image unmistakable.
    let name: String = format!("planted-{image_name}-{launch_token}");
    // What: Build the sanitized systemd unit name through the shared builder.
    // Why: Hostile characters are hyphenated and the systemd length limit is checked.
    let unit: String = build_unit_name(
        options.unit_prefix.as_str(),
        options.label.as_str(),
        name.as_str(),
    )?;
    // What: Refuse a unit name equal to a campaign unit's name.
    // Why: The controls unit must never be taken for a campaign unit.
    if taken.iter().any(|entry| return entry == &unit) {
        let shown: String = javascript_json_string(unit.as_str());
        return Err(CargoMutantsToolingError::new(format!(
            "The planted-controls unit name {shown} equals a campaign unit's; rename the label or the prefix."
        )));
    }
    // What: Build the log path prefix with the shared log base builder.
    // Why: The controls unit runs once, so its log is the first attempt's.
    let log_base: String = build_log_base(
        options.log_directory.as_str(),
        options.log_prefix.as_str(),
        options.label.as_str(),
        name.as_str(),
    );
    // What: Append the first attempt number to the log base.
    // Why: The log ends in `.1`, as the launcher prints it and the tests expect.
    let log: String = format!("{log_base}.1");
    // What: Build the planted task arguments starting with the inspected image ID.
    // Why: The unit runs that image ID even if its tag moves while it waits.
    let mut task_arguments: Vec<String> = vec![
        String::from("--image"),
        String::from(image),
    ];
    // What: Include the launcher memory and CPU options when present.
    // Why: The controls run under the campaign's container limits.
    if let Some(memory) = options.memory.as_ref() {
        task_arguments.push(String::from("--memory"));
        task_arguments.push(memory.clone());
    }
    if let Some(cpus) = options.cpus.as_ref() {
        task_arguments.push(String::from("--cpus"));
        task_arguments.push(cpus.clone());
    }
    // What: Build the ordered unit environment entries.
    // Why: The tag variable names the image for the log while the task runs the full ID.
    let environment: Vec<String> = build_unit_environment(options, tag);
    // What: Build the quoted shell body that runs the planted task through a gate slot.
    // Why: The body runs once and contains no NUL argument.
    let body_request: ShellBodyRequest = ShellBodyRequest {
        log_base: log_base.clone(),
        attempts: 1,
        retry_marker: options.retry_marker.clone(),
        gate_slot_path: options.gate_slot_path.clone(),
        gate_slot_arguments: options.gate_slot_arguments.clone(),
        task: PLANTED_TASK.to_string(),
        task_arguments,
    };
    let body: String = build_shell_body(&body_request)?;
    // What: Build the complete systemd-run argument list.
    // Why: The unit receives its caps,
    //  working directory,
    //  environment and shell body as separate arguments.
    let arguments_input: SystemdRunArgumentsInput<'_> = SystemdRunArgumentsInput {
        unit: unit.as_str(),
        memory_max: options.unit_memory_max.as_str(),
        cpu_quota: options.unit_cpu_quota.as_str(),
        tasks_max: options.unit_tasks_max,
        working_directory: options.root.as_str(),
        environment: environment.as_slice(),
        body: body.as_str(),
    };
    let systemd_run_arguments: Vec<String> = build_systemd_run_arguments(&arguments_input);
    return Ok(PlannedControlsUnit {
        unit,
        log,
        systemd_run_arguments,
    });
}
