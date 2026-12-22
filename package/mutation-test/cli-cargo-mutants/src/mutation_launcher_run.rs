//! What:
//!  The parallel mutation launcher flow:
//!  parse options,
//!  plan units,
//!  prepare image tags,
//!  print image lines,
//!  create the log and temporary directories,
//!  launch the units,
//!  print launch lines and return the exit status.
//! Why:
//!  The executable entry point holds no logic beyond reading process state and printing,
//!  so the exact TypeScript order stays in one testable function with injected effects.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! async function main(): Promise<number> { ... }
//! ```

/// Import the launcher option input record.
use crate::mutation_arguments_launcher_options::LauncherParseInput;
/// Import the validated launcher options record.
use crate::mutation_arguments_launcher_options::{
    Environment,
    LauncherOptions,
};
/// Import the fallible launcher command-line parser.
use crate::mutation_arguments_options::parse_launcher_options;
/// Import the flow failure type.
use crate::mutation_launcher_error::LauncherRunError;
/// Import the pure unit planner and its plan record.
use crate::mutation_plan_unit_plan::{
    UnitPlan as PlannerUnitPlan,
    plan_units,
};
/// Import the injected command runner seam.
use crate::mutation_units_command::CommandRunner;
/// Import the typed mutation unit failure carrier.
use crate::mutation_units_failure::MutationUnitsError;
/// Import the image preparation helper.
use crate::mutation_units_images::ensure_unit_images;
/// Import the concurrent unit launcher and its outcome record.
use crate::mutation_units_launch::{
    LaunchOutcome,
    UnitStarter,
    launch_units,
};
/// Import the planned unit record the image and launch helpers read.
use crate::mutation_units_unit_plan::UnitPlan;

/// What:
///  `RUNTIME_DIRECTORY_ENVIRONMENT_VARIABLE` is the environment variable whose value is handed to
///  image inspection while the launcher runs,
///  matching the runtime directory a systemd user manager gives a unit.
/// Why:
///  Rootless Podman needs the same runtime directory to find container storage.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.XDG_RUNTIME_DIR;
/// ```
const RUNTIME_DIRECTORY_ENVIRONMENT_VARIABLE: &str = "XDG_RUNTIME_DIR";

/// What:
///  `LauncherRunInput` holds the injected inputs of one launcher run.
///  The argv slice and paths are borrowed `&str` values (sibling owned `String` would consume the
///  process values before the run),
///  and the environment is borrowed as the shared sorted map.
/// Why:
///  The real executable supplies process state while tests supply fixed values without changing the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherRunInput = {
///   argv: readonly string[];
///   environment: Environment;
///   home: string;
///   package_directory: string;
///   working_directory: string;
/// };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct LauncherRunInput<'text> {
    /// Arguments after the program name.
    pub argv: &'text [String],
    /// Process environment seen by the launcher.
    pub environment: &'text Environment,
    /// Current user's home directory.
    pub home: &'text str,
    /// Package directory used for default paths.
    pub package_directory: &'text str,
    /// Directory relative paths resolve against.
    pub working_directory: &'text str,
}

/// What:
///  `LauncherRunEffects` holds every effect the launcher flow performs outside pure calls.
///  `runner` and `create_directory` are mutable references because image preparation mutates its runner
///  and directory creation reports a failure,
///  while `starter` is shared across concurrent unit starts.
/// Why:
///  Tests inject inert stand-ins and recording callbacks without starting Podman or systemd units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherRunEffects = {
///   runner: CommandRunner;
///   starter: UnitStarter;
///   createDirectory: (path: string) => void;
///   printLine: (line: string) => void;
/// };
/// ```
pub struct LauncherRunEffects<'state> {
    /// Runner used for image inspection and tagging.
    pub runner: &'state mut dyn CommandRunner,
    /// Starter used for each planned unit.
    pub starter: &'state dyn UnitStarter,
    /// Directory creator for the log and temporary directories.
    pub create_directory: &'state mut dyn FnMut(&str) -> Result<(), LauncherRunError>,
    /// Prints one output line,
    /// such as an image or unit line.
    pub print_line: &'state mut dyn FnMut(&str),
}

/// What:
///  `unit_plan_for_launch(planned)` converts one planner record into the launch record.
///  The planner and the image and launch helpers each define the same five fields,
///  so the conversion moves every owned field without copying.
/// Why:
///  The existing ports keep separate record types while sharing one plan shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const plan = { file, unit, logBase, tag, systemdRunArguments };
/// ```
fn unit_plan_for_launch(planned: PlannerUnitPlan) -> UnitPlan {
    // What: Destructure the planner record into its five owned fields.
    // Why: Moving each field keeps the conversion allocation free.
    let PlannerUnitPlan {
        file,
        unit,
        log_base,
        tag,
        systemd_run_arguments,
    } = planned;
    // What: Build the shared launch record with the same field values.
    // Why: Image preparation and launching accept this record shape.
    return UnitPlan {
        file,
        unit,
        log_base,
        tag,
        systemd_run_arguments,
    };
}

/// What:
///  Run the launcher flow with the given inputs and injected effects.
/// Why:
///  Every validation and image check finishes before any directory is created or unit starts,
///  and the returned status is the launch outcome status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = parseLauncherOptions({ argv, environment, home, packageDirectory });
/// const plans = planUnits(options);
/// const imageLines = await ensureUnitImages({ options, plans, runtimeDirectory });
/// for (const line of imageLines) console.log(line);
/// await mkdir(options.logDirectory, { recursive: true });
/// await mkdir(options.temporaryDirectory, { recursive: true });
/// const launch = await launchUnits({ plans });
/// for (const line of launch.lines) console.log(line);
/// return launch.exitCode;
/// ```
pub async fn run_launcher(
    input: &LauncherRunInput<'_>,
    effects: &mut LauncherRunEffects<'_>,
) -> Result<i32, LauncherRunError> {
    // What: Build the parser input from the injected launcher inputs.
    // Why: Parsing is pure and reads the working directory and environment from one record.
    let parse_input: LauncherParseInput<'_> = LauncherParseInput {
        argv: input.argv,
        environment: input.environment,
        home: input.home,
        package_directory: input.package_directory,
        working_directory: input.working_directory,
    };
    // What: Parse and validate the launcher command line.
    // Why: A rejected option stops the launch before planning or starting anything.
    let options: LauncherOptions = parse_launcher_options(&parse_input)?;
    // What: Plan one capped unit per file in argument order.
    // Why: A duplicate unit name or bad tag template refuses the whole launch before images or directories.
    let planned: Vec<PlannerUnitPlan> = match plan_units(&options) {
        Ok(value) => value,
        Err(error) => return Err(LauncherRunError::units(MutationUnitsError::Tooling(error))),
    };
    // What: Convert each planner record into the launch record.
    // Why: Image preparation and launching read the shared launch record type.
    let plans: Vec<UnitPlan> = planned.into_iter().map(unit_plan_for_launch).collect();
    // What: Read the runtime directory from the launcher environment when present.
    // Why: Inspection calls pass the same runtime directory a user manager gives a unit.
    let runtime_directory: Option<&str> = input
        .environment
        .get(RUNTIME_DIRECTORY_ENVIRONMENT_VARIABLE)
        .map(String::as_str);
    // What: Make or check every unit image tag before anything is printed or created.
    // Why: A missing or wrong tag refuses the whole launch with an operator-facing message.
    let image_lines: Vec<String> = {
        let runner: &mut dyn CommandRunner = &mut *effects.runner;
        ensure_unit_images(&options, plans.as_slice(), runtime_directory, runner).await?
    };
    // What: Print every image preparation line in order.
    // Why: The person sees which tags exist or were made before directories are created.
    {
        let print_line: &mut dyn FnMut(&str) = &mut *effects.print_line;
        for line in &image_lines {
            print_line(line.as_str());
        }
    }
    // What: Create the log directory recursively.
    // Why: The launcher creates it before the units and stops here on failure.
    {
        let create_directory: &mut dyn FnMut(&str) -> Result<(), LauncherRunError> =
            &mut *effects.create_directory;
        create_directory(options.log_directory.as_str())?;
        // What: Create the temporary directory recursively after the log directory.
        // Why: The units' TMPDIR must exist before they start, and a log failure skips this call.
        create_directory(options.temporary_directory.as_str())?;
    }
    // What: Start every planned unit together through the injected starter.
    // Why: Independent units keep running even when one refuses to start.
    let outcome: LaunchOutcome = {
        let starter: &dyn UnitStarter = &*effects.starter;
        launch_units(plans.as_slice(), starter, &[]).await?
    };
    // What: Print every unit and summary line in plan order.
    // Why: The launcher reports started and refused units after all starts finish.
    {
        let print_line: &mut dyn FnMut(&str) = &mut *effects.print_line;
        for line in &outcome.lines {
            print_line(line.as_str());
        }
    }
    // What: Return the launch exit status.
    // Why: Zero means every unit started and one means some unit did not.
    return Ok(outcome.exit_code);
}
