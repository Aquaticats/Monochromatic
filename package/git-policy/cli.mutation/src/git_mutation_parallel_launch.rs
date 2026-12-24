//! What:
//!  Launch preparation of the native wrapper's parallel mutation launcher.
//! Why:
//!  The wrapper prepends the gate image options,
//!  parses the shared launcher options,
//!  prints lines in a fixed order and plans twice so the planted-controls environment reaches each unit.
//!  Planning,
//!  image checks,
//!  directory creation,
//!  planted controls and unit starting are typed integration points because their shared helpers are not ported yet.
//!  Captured from `package/git-policy/cli/bin/native-mutation-parallel.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { main } from './native-mutation-parallel.ts';
//! ```

/// Import the gate image input record this wrapper writes flags for.
use crate::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the compatibility conversion from detailed failures to tooling failures.
use crate::run_parallel_git_commands_launch_errors::launcher_error_to_tooling;
/// Re-export the concrete launcher type that binds the shared mutation adapters.
pub use crate::run_parallel_git_commands_shared_launcher::SharedGitMutationParallelLauncher;
/// Import the shared tooling error returned by every rejection.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_error::CargoMutantsToolingError;
/// Import the shared launcher option parser and its records.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::{
    Environment,
    LauncherOptions,
    LauncherOptionsError,
    LauncherParseInput,
};
/// Import the shared launcher option parser entry point.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_options::parse_launcher_options;
/// Import the shared planned unit record the concrete launcher binds.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_unit_plan::UnitPlan;
/// Import formatting for the launcher error display.
use std::fmt;
/// Import the write trait for stdout and stderr sinks.
use std::io::Write;

/// Exit status of a launch that a tooling error stopped.
const TOOLING_ERROR_EXIT_CODE: i32 = 1;

/// What:
///  The inputs one parallel launch reads.
/// Why:
///  The environment,
///  paths and gate image are explicit so tests never change process state or contact the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Input = { userArgv: readonly string[]; environment: NodeJS.ProcessEnv; gateImage: GateImage; home: string; packageDirectory: string; workingDirectory: string };
/// ```
#[derive(Debug, Clone, Copy)]
pub struct GitMutationParallelInput<'text> {
    /// Arguments after the script path.
    pub user_argv: &'text [String],
    /// Process environment the option parser reads.
    pub environment: &'text Environment,
    /// Gate image repository and tag the wrapper prepends.
    pub gate_image: &'text GitMutationGateImage<'text>,
    /// Current user's home directory.
    pub home: &'text str,
    /// Package directory used for default root and limiter paths.
    pub package_directory: &'text str,
    /// Directory relative paths resolve against.
    pub working_directory: &'text str,
}

/// What:
///  What the planted-controls step printed and what the next plan needs.
/// Why:
///  The campaign units receive the controls unit's environment and wait for its unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlantedLaunch = { lines: string[]; units: string[]; environment: string[] };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitMutationPlantedLaunch {
    /// Lines printed after the image lines.
    pub lines: Vec<String>,
    /// Names of the controls units that started.
    pub units: Vec<String>,
    /// `NAME=value` entries appended to every campaign unit.
    pub environment: Vec<String>,
}

/// What:
///  How starting the campaign units ended.
/// Why:
///  The launcher returns this exit code after printing the launch lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LaunchOutcome = { lines: string[]; exitCode: number };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitMutationLaunchOutcome {
    /// Lines printed after the planted-controls lines.
    pub lines: Vec<String>,
    /// Exit status of the launch.
    pub exit_code: i32,
}

/// What:
///  A launcher failure that either prints its message or propagates.
/// Why:
///  A tooling error is written to standard error with exit status one,
///  while an unexpected error keeps its own failure instead of being swallowed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LauncherError = { kind: 'tooling'; message: string } | { kind: 'unexpected'; message: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GitMutationLauncherError {
    /// A tooling error written for the person at the terminal.
    Tooling(
        /// What:
        /// `CargoMutantsToolingError` is the shared crate's typed refusal for launch options and inputs;
        /// its sibling `Unexpected` carries a plain failure text instead.
        /// Why:
        /// a tooling refusal prints only its own sentence with exit status one.
        CargoMutantsToolingError,
    ),
    /// A parser or host failure that keeps its failure.
    Unexpected {
        /// The failure text.
        message: String,
    },
    /// A host failure whose JavaScript error class is not plain `Error`.
    UnexpectedNamed {
        /// The JavaScript error class name.
        name: String,
        /// The failure text.
        message: String,
    },
}

/// What:
///  Render one launcher failure for the executable boundary.
/// Why:
///  Tooling refusals print only their sentence,
///  plain unexpected failures print `Error:`,
///  and named unexpected failures print their class name.
impl GitMutationLauncherError {
    /// What:
    ///  Return the complete line the executable writes for this failure.
    /// Why:
    ///  The binary uses one rendering without reclassifying the failure.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// error instanceof CargoMutantsToolingError ? error.message : `${error.name}: ${error.message}`
    /// ```
    pub fn process_report(&self) -> String {
        return match self {
            GitMutationLauncherError::Tooling(error) => String::from(error.message()),
            GitMutationLauncherError::Unexpected {
                message,
            } => format!("Error: {message}"),
            GitMutationLauncherError::UnexpectedNamed {
                name,
                message,
            } => format!("{name}: {message}"),
        };
    }
}

/// Render the launcher error as its sentence.
impl fmt::Display for GitMutationLauncherError {
    /// Write the stored message.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return match self {
            GitMutationLauncherError::Tooling(error) => formatter.write_str(error.message()),
            GitMutationLauncherError::Unexpected {
                message,
            } => formatter.write_str(message.as_str()),
            GitMutationLauncherError::UnexpectedNamed {
                name,
                message,
            } => write!(formatter, "{name}: {message}"),
        };
    }
}

/// Mark the launcher error as a standard error.
impl std::error::Error for GitMutationLauncherError {}

/// What:
///  Typed integration point for the effects the parallel launcher calls.
/// Why:
///  Unit planning,
///  image checks,
///  directory creation,
///  planted controls and launching belong to shared or sibling helpers that are not ported here.
///  The launcher's own order and argument preparation stay testable through this trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface ParallelEffects {
///   planUnits(options: LauncherOptions): UnitPlan[];
///   ensureUnitImages(input): Promise<string[]>;
///   mkdirDirectories(options: LauncherOptions): Promise<void>;
///   startPlantedControls(input): Promise<PlantedLaunch>;
///   launchUnits(input): Promise<LaunchOutcome>;
/// }
/// ```
pub trait GitMutationParallelLauncher {
    /// Planned campaign units,
    /// kept opaque because the planner's record is another port's.
    type UnitPlans;

    /// Plan one unit per file.
    fn plan_units(
        &self,
        options: &LauncherOptions,
    ) -> Result<Self::UnitPlans, CargoMutantsToolingError>;

    /// Make or check every unit's image tag.
    fn ensure_unit_images(
        &self,
        options: &LauncherOptions,
        plans: &Self::UnitPlans,
        runtime_directory: Option<&str>,
    ) -> Result<Vec<String>, CargoMutantsToolingError>;

    /// Create the log and temporary directories.
    fn make_directories(
        &self,
        options: &LauncherOptions,
    ) -> Result<(), String>;

    /// Start one controls unit per unproved image.
    fn start_planted_controls(
        &self,
        options: &LauncherOptions,
        plans: &Self::UnitPlans,
    ) -> Result<GitMutationPlantedLaunch, CargoMutantsToolingError>;

    /// Start one controls unit per unproved image with the launcher runtime directory.
    ///
    /// What:
    ///  A default wrapper over `start_planted_controls` so existing stand-ins keep their implementation.
    /// Why:
    ///  The concrete adapter needs the runtime directory that image inspection must see.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// startPlantedControls({ options, plans, inspectImage })
    /// ```
    fn start_planted_controls_with_runtime(
        &self,
        options: &LauncherOptions,
        plans: &Self::UnitPlans,
        _runtime_directory: Option<&str>,
    ) -> Result<GitMutationPlantedLaunch, CargoMutantsToolingError> {
        return self.start_planted_controls(options, plans);
    }

    /// Start the planned campaign units.
    fn launch_units(
        &self,
        plans: &Self::UnitPlans,
        also_wait_for: &[String],
    ) -> Result<GitMutationLaunchOutcome, CargoMutantsToolingError>;
}

/// Write each line to a sink with one newline.
pub(crate) fn print_lines(
    sink: &mut dyn Write,
    lines: &[String],
) {
    for line in lines {
        let _written: std::io::Result<()> = writeln!(sink, "{line}");
    }
}

/// What:
///  Build the launcher arguments and parse them with the shared parser.
/// Why:
///  The gate image options go first so the caller's later options override them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseLauncherOptions({ argv: [...launcherImageArguments(process.env), ...process.argv.slice(2)], environment, home, packageDirectory });
/// ```
pub fn prepare_parallel_launch(
    input: &GitMutationParallelInput<'_>
) -> Result<LauncherOptions, GitMutationLauncherError> {
    let mut argv: Vec<String> = input.gate_image.launcher_arguments();
    argv.extend(input.user_argv.iter().cloned());
    let parse_input: LauncherParseInput<'_> = LauncherParseInput {
        argv: &argv,
        environment: input.environment,
        home: input.home,
        package_directory: input.package_directory,
        working_directory: input.working_directory,
    };
    let parsed: Result<LauncherOptions, LauncherOptionsError> =
        parse_launcher_options(&parse_input);
    return match parsed {
        Ok(options) => Ok(options),
        Err(LauncherOptionsError::Tooling(error)) => Err(GitMutationLauncherError::Tooling(error)),
        Err(LauncherOptionsError::Parser {
            message,
        }) => Err(GitMutationLauncherError::Unexpected {
            message,
        }),
    };
}

/// What:
///  Run the parallel launch through injected effects.
/// Why:
///  The order of printing,
///  planning and directory creation is the wrapper's own behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const options = parseLauncherOptions({ argv: [...launcherImageArguments(process.env), ...args], ... });
/// const plans = planUnits(options);
/// for (const line of await ensureUnitImages({ options, plans })) console.log(line);
/// await mkdir(options.logDirectory, { recursive: true });
/// const planted = await startPlantedControls({ options, plans, ... });
/// const launch = await launchUnits({ plans: planUnits({ ...options, extraEnvironment: [...options.extraEnvironment, ...planted.environment] }), alsoWaitFor: planted.units });
/// ```
pub fn run_parallel_launch_with<Launcher: GitMutationParallelLauncher>(
    launcher: &Launcher,
    input: &GitMutationParallelInput<'_>,
    stdout: &mut dyn Write,
) -> Result<i32, GitMutationLauncherError> {
    let options: LauncherOptions = prepare_parallel_launch(input)?;
    let plans: Launcher::UnitPlans = launcher
        .plan_units(&options)
        .map_err(GitMutationLauncherError::Tooling)?;
    let runtime_directory: Option<&str> =
        input.environment.get("XDG_RUNTIME_DIR").map(String::as_str);
    let image_lines: Vec<String> = launcher
        .ensure_unit_images(&options, &plans, runtime_directory)
        .map_err(GitMutationLauncherError::Tooling)?;
    print_lines(stdout, &image_lines);
    launcher.make_directories(&options).map_err(|message| {
        return GitMutationLauncherError::Unexpected {
            message,
        };
    })?;
    let planted: GitMutationPlantedLaunch = launcher
        .start_planted_controls_with_runtime(&options, &plans, runtime_directory)
        .map_err(GitMutationLauncherError::Tooling)?;
    print_lines(stdout, &planted.lines);
    let mut updated_options: LauncherOptions = options.clone();
    updated_options
        .extra_environment
        .extend(planted.environment.iter().cloned());
    let launch_plans: Launcher::UnitPlans = launcher
        .plan_units(&updated_options)
        .map_err(GitMutationLauncherError::Tooling)?;
    let launch: GitMutationLaunchOutcome = launcher
        .launch_units(&launch_plans, &planted.units)
        .map_err(GitMutationLauncherError::Tooling)?;
    print_lines(stdout, &launch.lines);
    return Ok(launch.exit_code);
}

/// What:
///  Turn the launcher result into the exit status `runLauncherMain` returns.
/// Why:
///  A tooling error prints only its message and exits one,
///  while an unexpected error is propagated to the caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { return await main(); } catch (error) { if (!(error instanceof CargoMutantsToolingError)) throw error; console.error(error.message); return 1; }
/// ```
pub fn launcher_exit_with(
    result: Result<i32, GitMutationLauncherError>,
    stderr: &mut dyn Write,
) -> Result<i32, GitMutationLauncherError> {
    return match result {
        Ok(exit_code) => Ok(exit_code),
        Err(GitMutationLauncherError::Tooling(error)) => {
            let _written: std::io::Result<()> = writeln!(stderr, "{}", error.message());
            Ok(TOOLING_ERROR_EXIT_CODE)
        }
        Err(error) => Err(error),
    };
}

/// What:
///  Run the parallel launcher as its executable main function does.
/// Why:
///  The caller gets the tooling exit status or the unexpected failure that must stay visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runLauncherMain({ main });
/// ```
pub fn main_with<Launcher: GitMutationParallelLauncher>(
    launcher: &Launcher,
    input: &GitMutationParallelInput<'_>,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<i32, GitMutationLauncherError> {
    let result: Result<i32, GitMutationLauncherError> =
        run_parallel_launch_with(launcher, input, stdout);
    return launcher_exit_with(result, stderr);
}

/// What:
///  The concrete launcher as the existing synchronous integration point.
/// Why:
///  Existing fixture stand-ins and callers use this trait while the executable uses the detailed route.
impl GitMutationParallelLauncher for SharedGitMutationParallelLauncher {
    /// Planned campaign units owned by the shared planner record.
    type UnitPlans = Vec<UnitPlan>;

    /// Plan one unit per file through the shared planner.
    fn plan_units(
        &self,
        options: &LauncherOptions,
    ) -> Result<Vec<UnitPlan>, CargoMutantsToolingError> {
        return SharedGitMutationParallelLauncher::plan_units(self, options);
    }

    /// Make or check every unit image tag through the shared adapter.
    fn ensure_unit_images(
        &self,
        options: &LauncherOptions,
        plans: &Vec<UnitPlan>,
        runtime_directory: Option<&str>,
    ) -> Result<Vec<String>, CargoMutantsToolingError> {
        return SharedGitMutationParallelLauncher::ensure_unit_images(
            self,
            options,
            plans.as_slice(),
            runtime_directory,
        )
        .map_err(launcher_error_to_tooling);
    }

    /// Create both launcher directories through the shared directory creator.
    fn make_directories(
        &self,
        options: &LauncherOptions,
    ) -> Result<(), String> {
        return SharedGitMutationParallelLauncher::make_directories(self, options);
    }

    /// Decide and start planted controls without a runtime directory argument.
    fn start_planted_controls(
        &self,
        options: &LauncherOptions,
        plans: &Vec<UnitPlan>,
    ) -> Result<GitMutationPlantedLaunch, CargoMutantsToolingError> {
        return planted_launch_capturing_diagnostics(self, options, plans.as_slice(), None);
    }

    /// Decide and start planted controls with the launcher runtime directory.
    fn start_planted_controls_with_runtime(
        &self,
        options: &LauncherOptions,
        plans: &Vec<UnitPlan>,
        runtime_directory: Option<&str>,
    ) -> Result<GitMutationPlantedLaunch, CargoMutantsToolingError> {
        return planted_launch_capturing_diagnostics(
            self,
            options,
            plans.as_slice(),
            runtime_directory,
        );
    }

    /// Start every planned unit through the shared concurrent adapter.
    fn launch_units(
        &self,
        plans: &Vec<UnitPlan>,
        also_wait_for: &[String],
    ) -> Result<GitMutationLaunchOutcome, CargoMutantsToolingError> {
        return SharedGitMutationParallelLauncher::launch_units(
            self,
            plans.as_slice(),
            also_wait_for,
        )
        .map_err(launcher_error_to_tooling);
    }
}

/// What:
///  Run the concrete planted decision and prepend its proof diagnostics to the printed lines.
/// Why:
///  The synchronous integration point has no diagnostic sink,
///  so captured diagnostics must print before the decision lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(diagnostic); // passingPlantedControls writes before returning decision lines
/// ```
fn planted_launch_capturing_diagnostics(
    launcher: &SharedGitMutationParallelLauncher,
    options: &LauncherOptions,
    plans: &[UnitPlan],
    runtime_directory: Option<&str>,
) -> Result<GitMutationPlantedLaunch, CargoMutantsToolingError> {
    let mut diagnostics: Vec<u8> = Vec::new();
    let mut planted: GitMutationPlantedLaunch =
        SharedGitMutationParallelLauncher::start_planted_controls(
            launcher,
            options,
            plans,
            runtime_directory,
            &mut diagnostics,
        )
        .map_err(launcher_error_to_tooling)?;
    let diagnostic_text: String = String::from_utf8_lossy(diagnostics.as_slice()).into_owned();
    let mut combined_lines: Vec<String> = Vec::new();
    for line in diagnostic_text.lines() {
        combined_lines.push(String::from(line));
    }
    combined_lines.extend(planted.lines);
    planted.lines = combined_lines;
    return Ok(planted);
}
