//! What:
//!  The parallel mutation launcher executable.
//!  It reads process arguments,
//!  environment,
//!  home and working directory,
//!  runs the shared launcher flow through the repository program-watching library,
//!  and prints tooling refusals plainly or other failures with their class name.
//! Why:
//!  The executable keeps the existing command line and outcomes while holding no launcher logic itself.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bin/mutation-parallel.ts
//! process.exitCode = await runLauncherMain({ main });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the validated launcher environment map type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::Environment;
/// Import the directory creation helper with Node-compatible failures.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_directory::create_launcher_directory;
/// Import the launcher flow failure record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_error::LauncherRunError;
/// Import the launcher flow effect record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_run::LauncherRunEffects;
/// Import the launcher flow input record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_run::LauncherRunInput;
/// Import the shared launcher flow function.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_run::run_launcher;
/// Import the shared captured-command runner for Podman image calls.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::SharedCommandRunner;
/// Import the typed mutation unit failure carrier.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;
/// Import the production systemd-run unit starter.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_launch::SystemdRunStarter;
/// Import the launcher main boundary that prints only tooling messages.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_launcher_main::run_launcher_main;

/// What:
///  `run_main` reads process state and runs the launcher flow with production effects.
/// Why:
///  One async function builds every input and effect before the main boundary classifies failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<number> {
///   const options = parseLauncherOptions({ argv: process.argv.slice(2), environment: process.env, home: homedir(), packageDirectory: resolve(import.meta.dirname, '..') });
///   // ... plan, images, mkdir, launch ...
///   return launch.exitCode;
/// }
/// ```
async fn run_main() -> Result<i32, LauncherRunError> {
    // What: Read the arguments after the program name.
    // Why: The option parser expects the caller's words without the executable name.
    let argv: Vec<String> = std::env::args().skip(1).collect();
    // What: Copy the process environment into the sorted map the parser reads.
    // Why: The parser and the launcher flow take environment values as injected input.
    let environment: Environment = std::env::vars().collect();
    // What: Read the home directory from HOME with a root fallback.
    // Why: Default log and temporary directories live under home.
    let home: String = match std::env::var("HOME") {
        Ok(value) => value,
        Err(_) => String::from("/"),
    };
    // What: Read the current working directory and make it text.
    // Why: Relative command-line paths resolve against this directory as Node's `path.resolve` does.
    let working_directory_text: String = match std::env::current_dir() {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(error) => {
            // What: Turn a failed working directory read into an unexpected launcher failure.
            // Why: The launcher cannot resolve paths and reports a host error rather than tooling advice.
            return Err(LauncherRunError::units(MutationUnitsError::unexpected(
                "Error",
                format!("reading the working directory: {error}"),
            )));
        }
    };
    // What: Use the package root recorded at build time for default paths.
    // Why: The binary stands beside the package sources and knows the package directory without guessing.
    let package_directory: String = String::from(env!("CARGO_MANIFEST_DIR"));
    // What: Build the injected launcher input record.
    // Why: The shared flow borrows every process value for the length of the launch.
    let input: LauncherRunInput<'_> = LauncherRunInput {
        argv: argv.as_slice(),
        environment: &environment,
        home: home.as_str(),
        package_directory: package_directory.as_str(),
        working_directory: working_directory_text.as_str(),
    };
    // What: Create the production command runner for image calls.
    // Why: Podman runs through the shared program-watching library.
    let mut runner: SharedCommandRunner = SharedCommandRunner;
    // What: Create the production unit starter.
    // Why: Each planned unit starts through the shared systemd-run starter.
    let starter: SystemdRunStarter = SystemdRunStarter;
    // What: Build the directory creation callback.
    // Why: Each directory failure returns the Node-compatible error branch.
    let mut create_directory = |path: &str| -> Result<(), LauncherRunError> {
        return create_launcher_directory(path);
    };
    // What: Build the standard-output line callback.
    // Why: Image and unit lines print in the exact order the flow reports them.
    let mut print_line = |line: &str| {
        println!("{line}");
    };
    // What: Assemble the effect record with the production implementations.
    // Why: The flow has one shape for production and inert test stand-ins.
    let mut effects: LauncherRunEffects<'_> = LauncherRunEffects {
        runner: &mut runner,
        starter: &starter,
        create_directory: &mut create_directory,
        print_line: &mut print_line,
    };
    // What: Run the shared launcher flow.
    // Why: Its result is the launch exit status or a typed failure for the main boundary.
    return run_launcher(&input, &mut effects).await;
}

/// What:
///  Runs the launcher and exits with its status or a printed failure.
/// Why:
///  Tooling messages print alone with status one,
///  while parser and unexpected failures print their class name and still exit nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runLauncherMain({ main });
/// ```
#[tokio::main]
async fn main() {
    // What: Build the error reporter that writes each message to standard error.
    // Why: Tooling refusals are printed without a class prefix or stack trace.
    let mut report = |text: &str| {
        eprintln!("{text}");
    };
    // What: Run the main boundary and classify its outcome.
    // Why: Only tooling refusals become plain printed advice with status one.
    match run_launcher_main(run_main(), &mut report).await {
        Ok(status) => std::process::exit(status),
        Err(error) => {
            // What: Print the class name and message of a non-tooling failure.
            // Why: A parser or host failure stays visibly distinct from operator advice.
            eprintln!("{}: {}", error.name(), error.message());
            std::process::exit(1);
        }
    }
}
