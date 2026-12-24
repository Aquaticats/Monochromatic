//! What:
//!  The concrete Git mutation parallel launcher over the shared mutation adapters.
//! Why:
//!  The wrapper binds the real planner,
//!  image preparation,
//!  directory creation,
//!  planted-controls decision,
//!  compiled proof identity and parallel unit launcher,
//!  while tests inject inert programs only through a closed fake `PATH`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-mutation-parallel.ts
//! // main(): options, planUnits, ensureUnitImages, mkdir, startPlantedControls, launchUnits
//! ```

/// Import the shared test image repository constant the image inspector names.
use crate::git_campaign_inputs_gate_image_tag::NATIVE_TEST_IMAGE_REPOSITORY;
/// Import the wrapper's launch records and error classification.
use crate::git_mutation_parallel_launch::{
    GitMutationLaunchOutcome,
    GitMutationLauncherError,
    GitMutationParallelInput,
    GitMutationPlantedLaunch,
    prepare_parallel_launch,
    print_lines,
};
/// Import the refusal carrier of the planted evidence layer.
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import the control record shape used for the compiled controls table.
use crate::planted_evidence_record::PlantedControl;
/// Import the complete planted controls table in captured order.
use crate::planted_guards_controls::planted_controls;
/// Import the compiled identity of the runner and judge.
use crate::planted_proof_identity::running_planted_harness_id;
/// Import the shared systemd unit state reader.
use crate::planted_units_control_unit::inspect_unit;
/// Import the planted-controls decision records and operation.
use crate::planted_units_parallel_start::{
    PlantedImageResolution,
    PlantedUnitStart,
    StartPlantedControlsCall,
    start_planted_controls as decide_planted_controls,
};
/// Import error conversions between the launcher and shared layers.
use crate::run_parallel_git_commands_launch_errors::{
    planted_error_to_launcher_error,
    units_error_to_launcher_error,
    units_error_to_planted_error,
};
/// Import the shared unit state record.
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import the shared operational tooling refusal.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the validated launcher options record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::LauncherOptions;
/// Import the Node-compatible recursive directory creator.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_directory::create_launcher_directory;
/// Import the shared unit planner and its record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_plan_unit_plan::{
    UnitPlan as PlannerUnitPlan,
    plan_units as plan_shared_units,
};
/// Import the shared command call and program-watching adapter.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::{
    CommandCall,
    CommandRunner,
    SharedCommandRunner,
};
/// Import the shared inspection environment and image reference builders.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_environment::{
    image_reference_of,
    inspection_environment,
};
/// Import the shared image preparation adapter and image ID check.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_images::{
    ensure_unit_images_with_shared_runner,
    is_content_addressed_id,
};
/// Import the shared concurrent unit launch adapter.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_launch::launch_units_with_shared_runner;
/// Import the shared transient unit start adapter.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_start::start_unit_with_shared_runner;
/// Import the shared JavaScript-compatible trim.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_text::javascript_trim;
/// Import the planned unit record shared by image preparation and launching.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_unit_plan::UnitPlan;
/// Import the sink trait for proof diagnostic output.
use std::io::Write;
/// Import the runtime that waits on the shared mutation futures.
use tokio::runtime::Runtime;

/// What:
///  The concrete launcher binding every shared mutation service adapter.
/// Why:
///  Planning is pure,
///  image preparation and launching wait on the repository runtime,
///  and the planted decision receives the compiled controls table and harness identity.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SharedGitMutationParallelLauncher {
///   // Holds the guest runtime plus the loaded controls and harness identity.
/// }
/// ```
pub struct SharedGitMutationParallelLauncher {
    /// Async runtime that waits on shared command and unit futures.
    runtime: Runtime,
    /// Compiled planted controls table used for proof lookups.
    controls: Vec<PlantedControl>,
    /// Compiled harness identity of the runner and judge.
    harness: String,
}

/// Helper methods of the concrete launcher.
impl SharedGitMutationParallelLauncher {
    /// What:
    ///  Build the concrete launcher with one runtime,
    ///  the compiled control table and the compiled harness identity.
    /// Why:
    ///  A runtime failure is an unexpected error while the identity is fixed at compile time.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new SharedGitMutationParallelLauncher()
    /// ```
    pub fn new() -> Result<SharedGitMutationParallelLauncher, GitMutationLauncherError> {
        // What: Build the multithreaded runtime the shared adapters await on.
        // Why:  The launch helpers use runtime tasks and pidfd waits.
        let runtime: Runtime = match Runtime::new() {
            Ok(running) => running,
            Err(error) => {
                return Err(GitMutationLauncherError::Unexpected {
                    message: format!("starting the launcher runtime: {error}"),
                });
            }
        };
        // What: Build the owned concrete launcher with both compiled inputs.
        // Why:  Proof lookup uses the controls table and the compiled identity on every image.
        return Ok(SharedGitMutationParallelLauncher {
            runtime,
            controls: planted_controls(),
            harness: running_planted_harness_id(),
        });
    }

    /// What:
    ///  Plan the campaign units through the shared planner.
    /// Why:
    ///  The shared planner owns names,
    ///  tags,
    ///  logs and capped unit arguments while this launcher maps its record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// planUnits(options)
    /// ```
    pub fn plan_units(
        &self,
        options: &LauncherOptions,
    ) -> Result<Vec<UnitPlan>, CargoMutantsToolingError> {
        // What: Ask the shared planner for one record per file.
        // Why:  Duplicate names and malformed tags are refused before any effect.
        let planned: Vec<PlannerUnitPlan> = plan_shared_units(options)?;
        let mut plans: Vec<UnitPlan> = Vec::with_capacity(planned.len());
        for plan in planned {
            // What: Destructure the planner record into its five owned fields.
            // Why:  The launch record has the same fields in a distinct type.
            let PlannerUnitPlan {
                file,
                unit,
                log_base,
                tag,
                systemd_run_arguments,
            } = plan;
            // What: Build the shared launch record from the same values.
            // Why:  Image preparation and launching read this type.
            plans.push(UnitPlan {
                file,
                unit,
                log_base,
                tag,
                systemd_run_arguments,
            });
        }
        return Ok(plans);
    }

    /// What:
    ///  Make or check every unit image tag through the shared adapter.
    /// Why:
    ///  A missing or moved unit tag stops the launch before any directory or unit starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await ensureUnitImages({ options, plans, runtimeDirectory })
    /// ```
    pub fn ensure_unit_images(
        &self,
        options: &LauncherOptions,
        plans: &[UnitPlan],
        runtime_directory: Option<&str>,
    ) -> Result<Vec<String>, GitMutationLauncherError> {
        // What: Await the shared image adapter inside the launcher runtime.
        // Why:  Podman inspection and tagging run through the shared program supervisor.
        let outcome = self.runtime.block_on(ensure_unit_images_with_shared_runner(
            options,
            plans,
            runtime_directory,
        ));
        return outcome.map_err(units_error_to_launcher_error);
    }

    /// What:
    ///  Create the log and temporary directories through the shared directory creator.
    /// Why:
    ///  Node-compatible directory refusals must keep their captured message.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await mkdir(options.logDirectory, { recursive: true });
    /// await mkdir(options.temporaryDirectory, { recursive: true });
    /// ```
    pub fn make_directories(
        &self,
        options: &LauncherOptions,
    ) -> Result<(), String> {
        // What: Create the log directory first.
        // Why:  A failed log directory must skip the temporary directory as TypeScript does.
        create_launcher_directory(options.log_directory.as_str())
            .map_err(|error| return error.message().to_string())?;
        // What: Create the temporary directory second.
        // Why:  The units' TMPDIR must exist before any unit starts.
        create_launcher_directory(options.temporary_directory.as_str())
            .map_err(|error| return error.message().to_string())?;
        return Ok(());
    }

    /// What:
    ///  Decide and start the planted controls units with the compiled identity.
    /// Why:
    ///  Proof records are checked against the compiled controls table and harness identity,
    ///  and proof diagnostics go to the chosen stdout sink.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await startPlantedControls({ options, plans, inspectImage, start: startUnit, inspectUnit })
    /// ```
    pub fn start_planted_controls(
        &self,
        options: &LauncherOptions,
        plans: &[UnitPlan],
        runtime_directory: Option<&str>,
        stdout: &mut dyn Write,
    ) -> Result<GitMutationPlantedLaunch, GitMutationLauncherError> {
        // What: Build the inert-or-production image inspector callback.
        // Why:  The planted decision asks one tag at a time through shared Podman calls.
        let mut inspect_image =
            |tag: &str| -> Result<PlantedImageResolution, PlantedEvidenceError> {
                return self.inspect_image(options, tag, runtime_directory);
            };
        // What: Build the unit starter callback over the shared systemd-run adapter.
        // Why:  A refused start becomes one reported line and leaves campaign units to plant controls.
        let mut start_unit =
            |unit: &str, arguments: &[String]| -> Result<PlantedUnitStart, PlantedEvidenceError> {
                return self.start_unit(unit, arguments);
            };
        // What: Build the unit inspection callback over the shared systemctl reader.
        // Why:  Campaign units only defer to the exact invocation that still runs, and a failed inspection is refused.
        let mut inspect_started_unit = |unit: &str| -> Result<UnitState, PlantedEvidenceError> {
            return inspect_unit(unit);
        };
        // What: Assemble the planted decision call with compiled controls and harness.
        // Why:  The decision layer owns the proof lookup and controls-unit planning.
        let mut call: StartPlantedControlsCall<'_> = StartPlantedControlsCall {
            options,
            plans,
            controls: self.controls.as_slice(),
            harness: self.harness.as_str(),
            launch_token: None,
            inspect_image: &mut inspect_image,
            start_unit: &mut start_unit,
            inspect_unit: &mut inspect_started_unit,
            stdout,
        };
        // What: Run the planted-controls decision.
        // Why:  Its lines,
        //  started unit names and environment entry feed the campaign launch.
        let planted =
            decide_planted_controls(&mut call).map_err(planted_error_to_launcher_error)?;
        return Ok(GitMutationPlantedLaunch {
            lines: planted.lines,
            units: planted.units,
            environment: planted.environment,
        });
    }

    /// What:
    ///  Start every planned campaign unit through the shared launcher adapter.
    /// Why:
    ///  The shared launcher starts units together and prints the refusal summary and exit status.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await launchUnits({ plans, alsoWaitFor })
    /// ```
    pub fn launch_units(
        &self,
        plans: &[UnitPlan],
        also_wait_for: &[String],
    ) -> Result<GitMutationLaunchOutcome, GitMutationLauncherError> {
        // What: Await the shared concurrent unit launcher inside the runtime.
        // Why:  One refused unit must not stop the others and all outputs keep plan order.
        let outcome = self
            .runtime
            .block_on(launch_units_with_shared_runner(plans, also_wait_for))
            .map_err(units_error_to_launcher_error)?;
        return Ok(GitMutationLaunchOutcome {
            lines: outcome.lines,
            exit_code: outcome.exit_code,
        });
    }

    /// What:
    ///  Resolve one tag to its image ID through the shared command adapter.
    /// Why:
    ///  The planted controls unit receives the full inspected image ID rather than the mutable tag.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const inspected = await runCaptured({ program: 'podman', args: ['image', 'inspect', reference, '--format', '{{.Id}}'], environment });
    /// ```
    fn inspect_image(
        &self,
        options: &LauncherOptions,
        tag: &str,
        runtime_directory: Option<&str>,
    ) -> Result<PlantedImageResolution, PlantedEvidenceError> {
        // What: Build the full reference from the gate repository constant and this tag.
        // Why:  The TypeScript launcher inspects the tested gate repository rather than a caller override.
        let reference: String = image_reference_of(NATIVE_TEST_IMAGE_REPOSITORY, tag);
        // What: Build the complete environment the unit of this tag receives.
        // Why:  Inspection must see the same container storage as the unit.
        let environment = inspection_environment(options, tag, runtime_directory);
        // What: Describe the captured Podman inspect call without a shell.
        // Why:  Every argument and environment entry is passed explicitly.
        let call: CommandCall = CommandCall {
            program: String::from("podman"),
            args: vec![
                String::from("image"),
                String::from("inspect"),
                reference,
                String::from("--format"),
                String::from("{{.Id}}"),
            ],
            capture: true,
            environment: Some(environment),
        };
        // What: Start the shared program runner and await the inspection.
        // Why:  A refused start becomes a planted evidence error instead of a silent absence.
        let mut runner: SharedCommandRunner = SharedCommandRunner;
        let inspected = self
            .runtime
            .block_on(runner.run(call))
            .map_err(units_error_to_planted_error)?;
        // What: Trim the printed ID as JavaScript did.
        // Why:  Podman adds one newline and the ID check needs the bare text.
        let image: String = String::from(javascript_trim(inspected.stdout.as_str()));
        // What: Accept only status zero with one full content-addressed ID.
        // Why:  A short answer leaves this tag unresolved for the campaign unit.
        if inspected.status == 0 && is_content_addressed_id(image.as_str()) {
            return Ok(PlantedImageResolution::Image(image));
        }
        // What: Trim Podman's standard error for the failure sentence.
        // Why:  The captured unresolved line names the trimmed refusal directly.
        let trimmed_stderr: &str = javascript_trim(inspected.stderr.as_str());
        if !trimmed_stderr.is_empty() {
            return Ok(PlantedImageResolution::Failure(String::from(
                trimmed_stderr,
            )));
        }
        // What: Fall back to the status sentence when Podman wrote nothing.
        // Why:  The unresolved line still states how the inspection ended.
        return Ok(PlantedImageResolution::Failure(format!(
            "status {}",
            inspected.status
        )));
    }

    /// What:
    ///  Start one transient controls unit through the shared unit starter.
    /// Why:
    ///  A refusal keeps the shared start-line text while dropping the extra started-unit fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// await startUnit({ unit, systemdRunArguments })
    /// ```
    fn start_unit(
        &self,
        unit: &str,
        arguments: &[String],
    ) -> Result<PlantedUnitStart, PlantedEvidenceError> {
        // What: Await the shared systemd-run adapter inside the launcher runtime.
        // Why:  The shared adapter runs systemd-run through the program watcher.
        let started = self
            .runtime
            .block_on(start_unit_with_shared_runner(unit, arguments))
            .map_err(units_error_to_planted_error)?;
        return Ok(PlantedUnitStart {
            started: started.started,
            line: started.line,
        });
    }
}

/// What:
///  Run the parallel launch with the concrete launcher and a chosen stdout sink.
/// Why:
///  The executable preserves tooling refusals and unexpected failures apart while printing proof diagnostics in order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = parseLauncherOptions({ ... });
/// const plans = planUnits(options);
/// for (const line of await ensureUnitImages(...)) console.log(line);
/// await mkdir(options.logDirectory, ...); await mkdir(options.temporaryDirectory, ...);
/// const planted = await startPlantedControls(...);
/// for (const line of planted.lines) console.log(line);
/// const launch = await launchUnits({ plans: planUnits({ ...options, extraEnvironment: [...options.extraEnvironment, ...planted.environment] }), alsoWaitFor: planted.units });
/// for (const line of launch.lines) console.log(line);
/// return launch.exitCode;
/// ```
pub fn run_shared_parallel_launch_with(
    launcher: &SharedGitMutationParallelLauncher,
    input: &GitMutationParallelInput<'_>,
    stdout: &mut dyn Write,
) -> Result<i32, GitMutationLauncherError> {
    // What: Parse the prepended gate image flags plus the caller's arguments.
    // Why:  A malformed option refuses before planning or any child runs.
    let options: LauncherOptions = prepare_parallel_launch(input)?;
    // What: Plan the campaign units before any effect starts.
    // Why:  A bad unit name or tag stops the whole launch first.
    let plans: Vec<UnitPlan> = launcher
        .plan_units(&options)
        .map_err(GitMutationLauncherError::Tooling)?;
    // What: Read the optional runtime directory from the injected environment.
    // Why:  Rootless Podman inspection must see the same runtime directory as the units.
    let runtime_directory: Option<&str> =
        input.environment.get("XDG_RUNTIME_DIR").map(String::as_str);
    // What: Make or check every unit image tag and print its lines.
    // Why:  A missing or moved tag refuses before directories or units start.
    let image_lines: Vec<String> =
        launcher.ensure_unit_images(&options, plans.as_slice(), runtime_directory)?;
    print_lines(stdout, image_lines.as_slice());
    // What: Create the log and temporary directories in TypeScript order.
    // Why:  A directory failure propagates as an unexpected error after the image lines.
    launcher.make_directories(&options).map_err(|message| {
        return GitMutationLauncherError::Unexpected {
            message,
        };
    })?;
    // What: Decide and start the planted controls units and print their lines.
    // Why:  Proof diagnostics go into the same stdout stream before the decision lines.
    let planted: GitMutationPlantedLaunch =
        launcher.start_planted_controls(&options, plans.as_slice(), runtime_directory, stdout)?;
    print_lines(stdout, planted.lines.as_slice());
    // What: Append the controls coordination entry to the options before planning again.
    // Why:  Campaign units are planned a second time with the started controls unit in their environment.
    let mut updated_options: LauncherOptions = options.clone();
    updated_options
        .extra_environment
        .extend(planted.environment.iter().cloned());
    let launch_plans: Vec<UnitPlan> = launcher
        .plan_units(&updated_options)
        .map_err(GitMutationLauncherError::Tooling)?;
    // What: Start every campaign unit and print its startup report.
    // Why:  The campaign units also wait for started controls units.
    let launch: GitMutationLaunchOutcome =
        launcher.launch_units(launch_plans.as_slice(), planted.units.as_slice())?;
    print_lines(stdout, launch.lines.as_slice());
    return Ok(launch.exit_code);
}
