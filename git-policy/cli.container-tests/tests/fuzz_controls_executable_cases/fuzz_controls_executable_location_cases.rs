//! What:
//!  Direct controls for the fuzz controls executable's location resolution,
//!  argument collection,
//!  error reporting and buffered output binding.
//! Why:
//!  The process replay covers captured cases,
//!  while these tests name every exported module branch and keep failures focused.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // direct calls to resolve(import.meta.dirname, ...), process.cwd(), parse argv and report errors
//! ```

/// What:
///  `find_evidence_directory` checks the retained evidence folder from a runner refusal.
/// Why:
///  The top-level workflow creates evidence before copying inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { findEvidenceDirectory } from './fuzz_controls_executable_binary_run.rs';
/// ```
use crate::fuzz_controls_executable_binary_run::find_evidence_directory;
/// What:
///  `disposable`,
///  `NormalizationPaths`,
///  `normalize_text` and `path_text` build and normalize fixture roots.
/// Why:
///  Direct location and runner controls need disposable trees and placeholder paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as support from './fuzz_controls_executable_support';
/// ```
use crate::fuzz_controls_executable_support::{
    NormalizationPaths,
    disposable,
    normalize_text,
};
/// What:
///  `OWN_INPUTS`,
///  `wrapper_snapshot_entries` and `repository_root` supply expected counts and fallback root.
/// Why:
///  The direct copy refusal count and fallback location come from the tested tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OWN_INPUTS } from './fuzz_controls_planted_inputs.rs';
/// import { wrapper_snapshot_entries } from './fuzz_options_snapshot.rs';
/// import { repository_root } from './container_image_base_image_constants.rs';
/// ```
use git_policy_cli_container_tests::container_image_base_image_constants::repository_root;
/// What:
///  `BufferedOutput` collects both streams for direct runner assertions.
/// Why:
///  The process replay uses ProcessOutput while this test inspects the sink contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = { stdout: '', stderr: '' };
/// ```
use git_policy_cli_container_tests::fuzz_command_output::BufferedOutput;
/// What:
///  The clap-backed argument collector and program name.
/// Why:
///  The direct control shows hyphen-starting words are accepted and discarded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXECUTABLE_PROGRAM_NAME, accept_arguments } from './fuzz_controls_executable_arguments.rs';
/// ```
use git_policy_cli_container_tests::fuzz_controls_executable_arguments::{
    EXECUTABLE_PROGRAM_NAME,
    accept_arguments,
};
/// What:
///  Executable location and error types under direct test.
/// Why:
///  Each exported conversion and report branch stays covered without a child process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FuzzControlsExecutableError } from './fuzz_controls_executable_error.rs';
/// import { FuzzControlsExecutableLocationError, FUZZ_SIDECAR_FOLDER, resolveLocations, sourceRepositoryOf } from './fuzz_controls_executable_location.rs';
/// ```
use git_policy_cli_container_tests::fuzz_controls_executable_error::FuzzControlsExecutableError;
use git_policy_cli_container_tests::fuzz_controls_executable_location::{
    FUZZ_SIDECAR_FOLDER,
    FuzzControlsExecutableLocationError,
    FuzzControlsExecutableLocations,
    resolve_locations,
    source_repository_of,
};
/// What:
///  The runnable binding and its output sink.
/// Why:
///  One direct call proves the failure lines reach a buffered sink before the binary maps status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run_controls_executable } from './fuzz_controls_executable_run.rs';
/// ```
use git_policy_cli_container_tests::fuzz_controls_executable_run::run_controls_executable;
use git_policy_cli_container_tests::fuzz_controls_planted_inputs::OWN_INPUTS;
/// What:
///  `PlantedControlsError` and `SupervisedGeneratorControls` cover the planted refusal wrapper and controls runner.
/// Why:
///  The error test names the planted branch and the runner call takes the production runner type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PlantedControlsError, SupervisedGeneratorControls } from './fuzz_controls_planted_run.rs';
/// ```
use git_policy_cli_container_tests::fuzz_controls_planted_run::{
    PlantedControlsError,
    SupervisedGeneratorControls,
};
use git_policy_cli_container_tests::fuzz_options_snapshot::wrapper_snapshot_entries;
/// What:
///  `fs` creates disposable fixture folders and `Path` borrows paths.
/// Why:
///  Location controls create marker folders and pass borrowed paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs';
/// ```
use std::fs;
use std::path::Path;
/// What:
///  `Duration` bounds the unused controls runner in the direct copy refusal test.
/// Why:
///  The runner type requires a deadline even when the copy fails before controls start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const deadline = Duration.fromSeconds(1);
/// ```
use std::time::Duration;

/// What:
///  `fuzz_controls_executable_source_repository_resolves_from_the_executable_path` checks the ancestor marker rule.
/// Why:
///  A copied binary must resolve its repository root from its own location like `import.meta.dirname`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(resolve(executable, '../../../..'), fixtureRepository);
/// ```
#[test]
fn fuzz_controls_executable_source_repository_resolves_from_the_executable_path() {
    let root = disposable("fuzz-controls-executable-location-");
    // What: `marker` is the sidecar folder that marks a repository root.
    // Why:  Location resolution walks ancestors until it finds this folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = join(root, 'package/git-policy/cli.fuzz');
    // ```
    let marker: std::path::PathBuf = root.path().join(FUZZ_SIDECAR_FOLDER);
    if let Err(error) = fs::create_dir_all(marker.as_path()) {
        panic!("create sidecar marker {}: {error}", marker.display());
    }
    // What: `copied_executable` sits in the sidecar bin folder like the TypeScript script.
    // Why:  Its four ancestors reach the fixture repository root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const copiedExecutable = join(marker, 'bin/run_fuzz_controls');
    // ```
    let copied_executable: std::path::PathBuf = marker.join("bin").join("run_fuzz_controls");
    assert_eq!(
        source_repository_of(copied_executable.as_path()),
        root.path().to_path_buf(),
        "sidecar bin executable resolves the fixture repository"
    );
    // What: `nested_executable` sits under a build target folder inside the same fixture.
    // Why:  A development build path also finds the repository marker above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const nestedExecutable = join(root, 'package/git-policy/cli.container-tests/target/debug/run_fuzz_controls');
    // ```
    let nested_executable: std::path::PathBuf = root
        .path()
        .join("package/git-policy/cli.container-tests/target/debug/run_fuzz_controls");
    assert_eq!(
        source_repository_of(nested_executable.as_path()),
        root.path().to_path_buf(),
        "nested target executable resolves the fixture repository"
    );
}

/// What:
///  `fuzz_controls_executable_source_repository_falls_back_to_the_checkout` checks the no-marker fallback.
/// Why:
///  A binary outside any recognizable repository still uses the compile-time checkout root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outside = '/nonexistent-fuzz-controls-executable/bin/run_fuzz_controls';
/// assert.equal(sourceRepositoryOf(outside), repositoryRoot());
/// ```
#[test]
fn fuzz_controls_executable_source_repository_falls_back_to_the_checkout() {
    // What: `outside` is an executable path with no sidecar marker in any ancestor.
    // Why:  Exercises the fallback branch to the crate's compile-time checkout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const outside = '/nonexistent-fuzz-controls-executable/bin/run_fuzz_controls';
    // ```
    let outside: &Path = Path::new("/nonexistent-fuzz-controls-executable/bin/run_fuzz_controls");
    assert_eq!(
        source_repository_of(outside),
        repository_root(),
        "no marker falls back to the checkout root"
    );
}

/// What:
///  `fuzz_controls_executable_locations_keep_source_and_working_directory_apart` checks both resolved roots.
/// Why:
///  Source copies come from the repository while evidence stays under the caller's working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.deepEqual(resolveLocations(executable, working), { repository, workingDirectory: working });
/// ```
#[test]
fn fuzz_controls_executable_locations_keep_source_and_working_directory_apart() {
    let root = disposable("fuzz-controls-executable-separate-");
    // What: `repository` is the disposable repository root.
    // Why:  The sidecar marker inside it marks this root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = root;
    // ```
    let repository: &Path = root.path();
    // What: `marker` is the sidecar folder below the repository.
    // Why:  Creating it makes the repository recognizable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marker = join(repository, FUZZ_SIDECAR_FOLDER);
    // ```
    let marker: std::path::PathBuf = repository.join(FUZZ_SIDECAR_FOLDER);
    if let Err(error) = fs::create_dir_all(marker.as_path()) {
        panic!("create sidecar marker {}: {error}", marker.display());
    }
    // What: `working_directory` is a sibling folder used as the caller's cwd.
    // Why:  Keeping it outside the repository proves separate resolution.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingDirectory = join(root, 'working');
    // ```
    let working_directory: std::path::PathBuf = root.path().join("working");
    if let Err(error) = fs::create_dir_all(working_directory.as_path()) {
        panic!(
            "create working directory {}: {error}",
            working_directory.display()
        );
    }
    // What: `executable` is the sidecar bin path whose ancestors resolve the repository.
    // Why:  The location builder pairs that repository with the borrowed cwd.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executable = join(marker, 'bin/run_fuzz_controls');
    // ```
    let executable: std::path::PathBuf = marker.join("bin").join("run_fuzz_controls");
    let locations = resolve_locations(executable.as_path(), working_directory.as_path());
    assert_eq!(locations.repository, root.path().to_path_buf());
    assert_eq!(locations.working_directory, working_directory);
    assert_ne!(locations.repository, locations.working_directory);
}

/// What:
///  `fuzz_controls_executable_arguments_are_accepted_and_ignored` checks clap collection of arbitrary words.
/// Why:
///  The TypeScript script ignores every argument word,
///  including help-like flags.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(acceptArguments('run_fuzz_controls', ['--help', 'extra']), undefined);
/// ```
#[test]
fn fuzz_controls_executable_arguments_are_accepted_and_ignored() {
    // What: `empty` is a word list with no arguments.
    // Why:  The no-argument invocation is the script's normal run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const empty: string[] = [];
    // ```
    let empty: Vec<String> = Vec::<String>::new();
    assert_eq!(
        accept_arguments(EXECUTABLE_PROGRAM_NAME, empty.as_slice()),
        Ok(())
    );
    // What: `words` holds help-like and unknown flags like the capture's ignored-arguments case.
    // Why:  Clap must accept every word as a trailing ignored value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = ['--help', 'extra', '--unknown=1', '--', 'tail'];
    // ```
    let words: Vec<String> = vec![
        String::from("--help"),
        String::from("extra"),
        String::from("--unknown=1"),
        String::from("--"),
        String::from("tail"),
    ];
    assert_eq!(
        accept_arguments(EXECUTABLE_PROGRAM_NAME, words.as_slice()),
        Ok(())
    );
}

/// What:
///  `fuzz_controls_executable_error_reports_each_branch` covers the executable error wrapper and location error display.
/// Why:
///  Every refusal variant keeps its TypeScript class name and one stderr sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(new NativeVerificationError('x').name, 'NativeVerificationError');
/// ```
#[test]
fn fuzz_controls_executable_error_reports_each_branch() {
    // What: `arguments_error` carries clap's diagnostic with the plain Error class.
    // Why:  Covers the Arguments branch name, report and display.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argumentsError = FuzzControlsExecutableError.arguments('bad words');
    // ```
    let arguments_error: FuzzControlsExecutableError =
        FuzzControlsExecutableError::arguments(String::from("bad words"));
    assert_eq!(arguments_error.name(), "Error");
    assert_eq!(arguments_error.to_string(), "bad words");
    assert_eq!(arguments_error.report(), "Error: bad words");
    // What: `executable_error` carries a current executable read failure.
    // Why:  Covers the location error CurrentExecutable display and name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const executableError = new FuzzControlsExecutableLocationError.CurrentExecutable('no exe');
    // ```
    let executable_error: FuzzControlsExecutableLocationError =
        FuzzControlsExecutableLocationError::CurrentExecutable {
            message: String::from("no exe"),
        };
    assert_eq!(executable_error.name(), "Error");
    assert_eq!(executable_error.to_string(), "no exe");
    let wrapped_executable = FuzzControlsExecutableError::from(executable_error);
    assert_eq!(wrapped_executable.name(), "Error");
    assert_eq!(wrapped_executable.report(), "Error: no exe");
    // What: `directory_error` carries a working directory read failure.
    // Why:  Covers the CurrentDirectory display and its wrapped report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directoryError = new FuzzControlsExecutableLocationError.CurrentDirectory('no cwd');
    // ```
    let directory_error: FuzzControlsExecutableLocationError =
        FuzzControlsExecutableLocationError::CurrentDirectory {
            message: String::from("no cwd"),
        };
    assert_eq!(directory_error.name(), "Error");
    assert_eq!(directory_error.to_string(), "no cwd");
    let wrapped_directory = FuzzControlsExecutableError::from(directory_error);
    assert_eq!(wrapped_directory.name(), "Error");
    assert_eq!(wrapped_directory.to_string(), "no cwd");
    assert_eq!(wrapped_directory.report(), "Error: no cwd");
    // What: `planted_error` carries a workflow refusal with its NativeVerificationError name.
    // Why:  Covers the Planted wrapper display, name and report.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const plantedError = new FuzzControlsExecutableError(new PlantedControlsError('...'));
    // ```
    let planted_error: FuzzControlsExecutableError =
        FuzzControlsExecutableError::from(PlantedControlsError::Unnoticed {
            names: vec![String::from("first"), String::from("second")],
        });
    assert_eq!(planted_error.name(), "NativeVerificationError");
    assert_eq!(
        planted_error.to_string(),
        "Planted defects were not noticed: first; second."
    );
    assert_eq!(
        planted_error.report(),
        "NativeVerificationError: Planted defects were not noticed: first; second."
    );
}

/// What:
///  `fuzz_controls_executable_runner_prints_copy_refusal_through_buffered_output` checks the direct runner sink.
/// Why:
///  The executable body prints report lines and refusal lines to its supplied output before returning the error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const output = new BufferedOutput();
/// const result = runControlsExecutable(arguments, locations, controls, output);
/// assert.equal(result.ok, false);
/// ```
#[test]
fn fuzz_controls_executable_runner_prints_copy_refusal_through_buffered_output() {
    let root = disposable("fuzz-controls-executable-runner-");
    // What: `repository` is an empty folder with no copied entries.
    // Why:  The workflow refuses during input copying before any controls run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const repository = join(root, 'repository');
    // ```
    let repository: std::path::PathBuf = root.path().join("repository");
    // What: `working_directory` is the caller cwd whose verification folder receives evidence.
    // Why:  The top-level workflow creates evidence before copying inputs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const workingDirectory = join(root, 'working');
    // ```
    let working_directory: std::path::PathBuf = root.path().join("working");
    for directory in [repository.as_path(), working_directory.as_path()] {
        // What: Create the fixture root directories.
        // Why:  Both locations must exist before the workflow starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // mkdirSync(directory, { recursive: true });
        // ```
        if let Err(error) = fs::create_dir_all(directory) {
            panic!("create runner fixture {}: {error}", directory.display());
        }
    }
    let locations = FuzzControlsExecutableLocations {
        repository: repository.clone(),
        working_directory: working_directory.clone(),
    };
    // What: `controls` is a runner whose program is never started because copying refuses first.
    // Why:
    //  The direct test needs the production controls type without starting cargo.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controls = SupervisedGeneratorControls.program('missing-cargo', Duration.fromSeconds(1));
    // ```
    let controls: SupervisedGeneratorControls =
        SupervisedGeneratorControls::program("missing-cargo", Duration::from_secs(1));
    let arguments: Vec<String> = Vec::<String>::new();
    let mut output: BufferedOutput = BufferedOutput::default();
    let result = run_controls_executable(arguments.as_slice(), &locations, &controls, &mut output);
    // What: `error` is the typed refusal the runner returned.
    // Why:  The copy stage returns the workflow refusal wrapped as the planted branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let error; if (!result.ok) error = result.error;
    // ```
    let error: FuzzControlsExecutableError = match result {
        Ok(()) => panic!("empty repository must refuse input copying"),
        Err(caught) => caught,
    };
    assert_eq!(error.name(), "NativeVerificationError");
    assert!(matches!(error, FuzzControlsExecutableError::Planted { .. }));
    assert!(
        output.stdout.is_empty(),
        "no stdout line before copy succeeds"
    );
    // What: `expected_count` is the number of wrapper snapshot entries plus own cli.fuzz inputs.
    // Why:  An older source-only caller lacking verification inputs keeps the former refusal count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const expectedCount = wrapperSnapshotEntries({ context: repository }).length + ownInputs.length;
    // ```
    let expected_count: usize = {
        let dummy_context: std::path::PathBuf = root.path().join("context");
        let wrapper = wrapper_snapshot_entries(
            repository.join("package").as_path(),
            dummy_context.as_path(),
        );
        wrapper.len() + OWN_INPUTS.len()
    };
    // What: `evidence` is the retained evidence folder created before copying inputs.
    // Why:  Its path is normalized and its presence is part of the workflow contract.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const evidence = findEvidenceDirectory(workingDirectory);
    // ```
    let evidence: Option<std::path::PathBuf> = find_evidence_directory(working_directory.as_path());
    let paths = NormalizationPaths {
        repository: repository.as_path(),
        working_directory: working_directory.as_path(),
        evidence: evidence.as_deref(),
    };
    let expected_stderr: String = format!(
        "NativeVerificationError: Copying {expected_count} snapshot entries into <root> failed.\n"
    );
    assert_eq!(
        normalize_text(output.stderr.as_str(), &paths),
        expected_stderr,
        "buffered stderr carries the copy refusal line"
    );
    assert!(
        evidence.is_some(),
        "evidence directory exists after copy refusal"
    );
}
