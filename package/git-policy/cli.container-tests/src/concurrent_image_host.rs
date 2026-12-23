//! What:
//!  The executable entry of the concurrent end-to-end image runner.
//! Why:
//!  It provides the Rust consumer the coordinator can select in place of
//!  `package/git-policy/cli/bin/e2e-native-container.ts`:
//!  `base`,
//!  `image` and `run` actions with the existing `--memory` and `--cpus` options,
//!  real host commands through the shared supervisor,
//!  and the consumer selected by the caller inside the suite container.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node bin/e2e-native-container.ts base|image|run [--memory <size>] [--cpus <count>]
//! ```

/// Import the ordered environment map.
///
/// What:
///     `BTreeMap` owns the complete child environment in key order;
///     its sibling `HashMap` has no stable iteration order.
/// Why:
///     the runner receives one environment record for tags and child processes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env
/// ```
use std::collections::BTreeMap;

/// Import path and exit status types.
///
/// What:
///     `PathBuf` owns the working directory and scratch base,
///     and `ExitCode` is the process exit status;
///     their siblings borrowed paths and bare integers would leave ownership or the status unnamed.
/// Why:
///     the entry resolves its own directory and returns an explicit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.cwd(); process.exitCode;
/// ```
use std::path::PathBuf;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` answers the image command's own status as the process status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// Import the actions request and callable runner.
///
/// What:
///     `ConcurrentImageRequest`,
///     `ConcurrentSuiteConsumer` and `run_concurrent_image_from_arguments` run one action;
///     their siblings duplicated dispatch in the binary would drift from the library.
/// Why:
///     the CLI is a thin binding over the tested callable function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // runConcurrentImageFromArguments(argv, request, layers, output)
/// ```
use crate::concurrent_image_actions::run_concurrent_image_from_arguments;
/// Import the typed request and consumer choice.
///
/// What:
///     `ConcurrentImageRequest` bundles environment,
///     working directory,
///     layout and consumer;
///     `ConcurrentSuiteConsumer` selects the existing TypeScript entry or a Rust one.
/// Why:
///     the binary binds the production request for the callable runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // request = { environment, workingDirectory, locations, consumer }
/// ```
use crate::concurrent_image_request::{
    ConcurrentImageRequest,
    ConcurrentSuiteConsumer,
};
/// Import the production monotonic clock.
///
/// What:
///     `SystemClock` reads monotonic milliseconds for the base action line;
///     its sibling a bare `Instant` would not satisfy the request's clock seam.
/// Why:
///     the CLI prints real elapsed seconds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// performance.now()
/// ```
use crate::concurrent_image_clock::SystemClock;

/// Import the production layer binding.
///
/// What:
///     `ProductionConcurrentImageLayers` runs commands through the shared supervisor
///     and creates disposable contexts;
///     its sibling a library-only stub would leave the binary refusing or faking work.
/// Why:
///     the coordinator swaps the TypeScript entry for this binary as a working consumer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const layers = { runCommand, createNativeContext, vendorLockedDependencies };
/// ```
use crate::concurrent_image_layers::ProductionConcurrentImageLayers;

/// Import the fixture location record.
///
/// What:
///     `TestBaseLocations` derives Containerfile,
///     lock and scratch paths from the repository root;
///     its sibling hardcoded repository paths would not follow a moved checkout.
/// Why:
///     base and image actions read the checkout's Containerfiles and lock files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // resolve(import.meta.dirname, ...)
/// ```
use crate::gate_checks_test_base_layers::TestBaseLocations;

/// Import the process environment and output sink implementations.
///
/// What:
///     `process_environment` copies this process's variables,
///     and `ProcessOutput` writes the runner's lines to this process's streams;
///     their siblings test buffers would hide output from a person.
/// Why:
///     the executable runs with the caller's environment and real standard streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env; console.log; console.warn;
/// ```
use crate::fuzz_command_output::ProcessOutput;

/// Resolve the repository root above one package directory.
///
/// What:
///  walks two parents from the package directory under `package/git-policy/cli`;
///  its sibling reading only the current directory would fail from another folder.
/// Why:
///  the binary can be started from any working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(packageDirectory, '..', '..', '..')
/// ```
fn repository_root_of(package_directory: &std::path::Path) -> PathBuf {
    // What: `root_option` is the third ancestor of the package directory.
    // Why:  The package folder sits three directories below the repository root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // resolve(packageDirectory, '../../..')
    // ```
    let root_option: Option<&std::path::Path> = package_directory.ancestors().nth(3);
    return match root_option {
        Some(root) => root.to_path_buf(),
        None => package_directory.to_path_buf(),
    };
}

/// Run the command and print one failure report on refusal.
///
/// What:
///  builds the production layer,
///  calls the callable runner with the process environment and current directory,
///  and prints `Name: message` to standard error with status one on failure.
/// Why:
///  the binary completes the host runner boundary without a stub success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runConcurrentImageFromArguments(process.argv.slice(2), request, layers, output);
/// ```
pub fn run_image_command(
    arguments: &[String],
    environment: BTreeMap<String, String>,
    consumer: ConcurrentSuiteConsumer,
) -> ExitCode {
    let working_directory: PathBuf = match std::env::current_dir() {
        Ok(found) => found,
        Err(error) => {
            eprintln!("Error: {error}");
            return ExitCode::from(1);
        }
    };
    let current_is_package: bool = working_directory
        .join("native-test-base.Containerfile")
        .is_file()
        && working_directory
            .join("e2e/concurrent-commits.Containerfile")
            .is_file();
    let package_directory: PathBuf = if current_is_package {
        working_directory.clone()
    } else {
        let crate_directory: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let root_option: Option<&std::path::Path> = crate_directory.ancestors().nth(3);
        let root: PathBuf = match root_option {
            Some(found) => found.to_path_buf(),
            None => crate_directory,
        };
        root.join("package/git-policy/cli")
    };
    let repository_root: PathBuf = repository_root_of(package_directory.as_path());
    let locations = TestBaseLocations {
        package_directory,
        repository_root,
    };
    let scratch_base: PathBuf = locations.build_context_base();
    let layers = ProductionConcurrentImageLayers::new(
        environment.clone(),
        working_directory.clone(),
        scratch_base,
    );
    let clock = SystemClock::new();
    let request = ConcurrentImageRequest {
        environment: &environment,
        working_directory: working_directory.as_path(),
        locations: &locations,
        consumer,
        clock: &clock,
    };
    let mut output = ProcessOutput;
    return match run_concurrent_image_from_arguments(
        arguments,
        &request,
        &layers,
        &mut output,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}", error.report());
            ExitCode::from(1)
        }
    };
}
