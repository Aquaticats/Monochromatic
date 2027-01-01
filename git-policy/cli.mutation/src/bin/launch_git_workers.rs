//! What:
//!  The executable for the native wrapper's parallel mutation launch.
//! Why:
//!  It binds process state to the concrete shared launcher,
//!  preserves the TypeScript CLI flags,
//!  prints tooling refusals plainly and keeps unexpected failures visible.
//!  Captured from `package/git-policy/cli/bin/native-mutation-parallel.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // process.exitCode = await runLauncherMain({ main });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the clap derive macro for the raw passthrough arguments.
///
/// What:
///  `Parser` builds a command that holds every argument word for the shared parser.
/// Why:
///  The crate bans direct environment argument reads and the shared parser owns the option grammar.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
/// Import the gate image repository and tag reader.
///
/// What:
///  `gate_image_of` builds the repository and environment tag record.
/// Why:
///  The wrapper prepends those two flags before every caller argument.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gateImageTagOf, nativeTestImageRepository } from './native-gate-image-tag.ts';
/// ```
use git_policy_cli_mutation::git_campaign_inputs_gate_image_tag::gate_image_of;
/// Import the gate image input record.
///
/// What:
///  `GitMutationGateImage` borrows the repository and tag used to build leading flags.
/// Why:
///  The launch input names those two texts explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateImage = { repository: string; fromTag: string };
/// ```
use git_policy_cli_mutation::git_mutation_gate_image_arguments::GitMutationGateImage;
/// Import the launcher input record and error boundary.
///
/// What:
///  `GitMutationParallelInput` carries argv,
///  environment,
///  gate image and paths,
///  and `launcher_exit_with` turns tooling failures into status one.
/// Why:
///  The executable holds no duplication of the launch flow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runLauncherMain } from '@monochromatic-dev/mutation-test-cli-cargo-mutants/ts';
/// ```
use git_policy_cli_mutation::git_mutation_parallel_launch::{
    GitMutationLauncherError,
    GitMutationParallelInput,
    launcher_exit_with,
};
/// Import the concrete launcher and its detailed flow.
///
/// What:
///  `SharedGitMutationParallelLauncher` binds the shared adapters,
///  and `run_shared_parallel_launch_with` keeps tooling and unexpected failures apart.
/// Why:
///  The binary tests this concrete path rather than an injected recording stand-in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { main } from './native-mutation-parallel.ts';
/// ```
use git_policy_cli_mutation::run_parallel_git_commands_shared_launcher::{
    SharedGitMutationParallelLauncher,
    run_shared_parallel_launch_with,
};
/// Import the sorted environment map type.
///
/// What:
///  `Environment` is the sorted map of process variable names to values.
/// Why:
///  The option parser reads injected environment values and never process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::Environment;
/// Import standard input-output traits and errors.
///
/// What:
///  `Write` and `io` provide `writeln!` and stream flushing.
/// Why:
///  The executable owns the stdout and stderr sinks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(line); console.error(line);
/// ```
use std::io::{
    self,
    Write,
};
/// Import path construction for the build-time mutation package folder.
///
/// What:
///  `Path` borrows the manifest directory before joining relative package segments.
/// Why:
///  The default limiter and root paths derive from the shared package directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolve } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the typed process exit status.
///
/// What:
///  `ExitCode` returns the status after buffered sinks flush.
/// Why:
///  Every refusal still exits with a status scripts can read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// What:
///  The raw passthrough words after the executable name.
/// Why:
///  The shared parser owns every launcher flag,
///  so the clap declaration only captures the whole word list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const words: string[] = process.argv.slice(2);
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "launch_git_workers",
    disable_help_flag = true,
    disable_version_flag = true
)]
struct LaunchGitWorkersCli {
    /// Caller arguments passed after the prepended gate image flags.
    #[arg(
        trailing_var_arg = true,
        allow_hyphen_values = true,
        value_name = "WORDS"
    )]
    words: Vec<String>,
}

/// What:
///  Resolve the package directory that holds the shared mutation launcher.
/// Why:
///  Default root and gate-slot paths derive from this checked-out package folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '..', '..', '..', 'mutation-test', 'cli-cargo-mutants')
/// ```
fn mutation_package_directory() -> Result<String, GitMutationLauncherError> {
    // What: Join the crate manifest folder with the shared package relative path.
    // Why:  The path is fixed at build time while the executable runs from the checkout.
    let candidate: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join("..")
        .join("mutation-test")
        .join("cli-cargo-mutants");
    // What: Canonicalize the joined path to collapse its parent segments.
    // Why:  TypeScript resolve returns the normalized absolute directory text.
    let resolved: PathBuf = match std::fs::canonicalize(candidate.as_path()) {
        Ok(found) => found,
        Err(error) => {
            return Err(GitMutationLauncherError::Unexpected {
                message: format!("resolving the mutation package directory: {error}"),
            });
        }
    };
    return Ok(resolved.to_string_lossy().into_owned());
}

/// What:
///  Read process state and run the concrete parallel launcher.
/// Why:
///  One function owns input collection while the shared launcher owns every effect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function main(): Promise<number> { ... }
/// ```
fn run() -> Result<i32, GitMutationLauncherError> {
    // What: Capture every caller word through clap without interpreting shared options.
    // Why:  The shared parser validates the complete wrapper command line.
    let cli: LaunchGitWorkersCli = LaunchGitWorkersCli::parse();
    // What: Copy process variables into the sorted environment map.
    // Why:  The option parser and image inspection take injected environment values.
    let environment: Environment = std::env::vars().collect();
    // What: Read HOME with the root fallback used by the shared executable.
    // Why:  Default log and temporary directories live below home.
    let home: String = match std::env::var("HOME") {
        Ok(value) => value,
        Err(_) => String::from("/"),
    };
    // What: Read and textify the current working directory.
    // Why:  Relative caller paths resolve against this directory.
    let working_directory_text: String = match std::env::current_dir() {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(error) => {
            return Err(GitMutationLauncherError::Unexpected {
                message: format!("reading the working directory: {error}"),
            });
        }
    };
    // What: Resolve the shared mutation package directory for default paths.
    // Why:  Default gate-slot path and root come from this package.
    let package_directory: String = mutation_package_directory()?;
    // What: Build the gate image record from the injected environment.
    // Why:  The launch input prepends its two flags before the caller's words.
    let gate_image: GitMutationGateImage<'_> = gate_image_of(&environment);
    // What: Assemble the typed launch input borrowing every process value.
    // Why:  The shared flow reads no direct process state.
    let input: GitMutationParallelInput<'_> = GitMutationParallelInput {
        user_argv: cli.words.as_slice(),
        environment: &environment,
        gate_image: &gate_image,
        home: home.as_str(),
        package_directory: package_directory.as_str(),
        working_directory: working_directory_text.as_str(),
    };
    // What: Build the concrete launcher with compiled controls and harness identity.
    // Why:  Planning,
    //  inspection,
    //  control starts and campaign starts bind the real shared adapters.
    let launcher: SharedGitMutationParallelLauncher = SharedGitMutationParallelLauncher::new()?;
    // What: Lock standard output for the whole run and pass it into the launch flow.
    // Why:  Image,
    //  proof diagnostic,
    //  planted and campaign lines keep one order on one stream.
    let stdout_handle: io::Stdout = io::stdout();
    let mut stdout = stdout_handle.lock();
    let outcome: Result<i32, GitMutationLauncherError> =
        run_shared_parallel_launch_with(&launcher, &input, &mut stdout);
    let _flushed: io::Result<()> = stdout.flush();
    return outcome;
}

/// What:
///  Run the launcher and classify its failure for the process boundary.
/// Why:
///  Tooling refusals print one plain sentence with status one while unexpected failures keep their class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runLauncherMain({ main });
/// ```
fn main() -> ExitCode {
    // What: Run the launch and let the shared boundary print tooling refusals.
    // Why:  Unexpected failures return for class-prefixed reporting here.
    let result: Result<i32, GitMutationLauncherError> = run();
    let stderr_handle: io::Stderr = io::stderr();
    let mut stderr = stderr_handle.lock();
    let classified: Result<i32, GitMutationLauncherError> = launcher_exit_with(result, &mut stderr);
    let exit_code: ExitCode = match classified {
        Ok(status) => {
            if status == 0 {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(error) => {
            let _written: io::Result<()> = writeln!(stderr, "{}", error.process_report());
            ExitCode::FAILURE
        }
    };
    let _flushed: io::Result<()> = stderr.flush();
    return exit_code;
}
