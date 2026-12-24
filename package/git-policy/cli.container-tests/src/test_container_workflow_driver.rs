//! What:
//!  The production binding of the gate test-container workflow to one checkout,
//!  working directory and process environment.
//! Why:
//!  The runnable `run_test_container` binary is a thin wrapper over this callable body,
//!  and tests drive the same body through the binary with a local environment and disposable repository roots.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/test-native-container.ts top-level script
//! ```

/// Import ordered environment and path types.
use std::collections::BTreeMap;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `BTreeMap` keeps the environment in deterministic order.
/// Why:
///     the driver reads the checkout and working directory as borrows and keeps owned paths for its own folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // readonly paths and a plain string map.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Import the process environment reader shared with the other CLI runners.
use crate::fuzz_command_environment::process_environment;
/// Import the gate check options.
use crate::gate_checks_pair::GateChecksOptions;
/// Import the workflow call and outcome.
use crate::test_container_workflow::{
    TestContainerWorkflowInput,
    TestContainerWorkflowOutcome,
    run_test_container_workflow,
};
/// Import the workflow's refusal type.
///
/// What:
///     `TestContainerWorkflowError` keeps the stage's own error class name and sentence;
///     its sibling a bare `String` would lose the class name captured refusals compare.
/// Why:
///     the driver reports the workflow's refusal as one typed error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TestContainerWorkflowError } from './test-container-workflow-error.ts';
/// ```
use crate::test_container_workflow_error::TestContainerWorkflowError;

/// Find the package directory holding the wrapper crate and sidecars.
///
/// What:
///  uses the working directory when it holds the gate base Containerfile,
///  otherwise locates the checkout from this crate's compile-time directory.
/// Why:
///  A production call from any directory reaches the checkout's package,
///  and a replay call from a disposable package directory uses that fixture tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const subjectDirectory = resolve(import.meta.dirname, '..');
/// ```
fn subject_directory_of(working_directory: &Path) -> PathBuf {
    if working_directory
        .join("native-test-base.Containerfile")
        .is_file()
    {
        return working_directory.to_path_buf();
    }
    let manifest_directory = Path::new(env!("CARGO_MANIFEST_DIR"));
    let root: &Path = match manifest_directory.ancestors().nth(3) {
        Some(found) => found,
        None => manifest_directory,
    };
    return root.join("package/git-policy/cli");
}

/// Run the gate test-container workflow against the process environment.
///
/// What:
///  reads this process's environment,
///  derives the subject package,
///  package and repository roots from the working directory or checkout,
///  and calls the public workflow with the production program words and default check bounds.
/// Why:
///  The binary and any production caller share one binding without a stub.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function runCli(argv, cwd, out, err): Promise<WorkflowOutcome>
/// ```
pub fn run_test_container_workflow_cli(
    arguments: &[String],
    working_directory: &Path,
    print: &mut dyn FnMut(&str),
    print_error: &mut dyn FnMut(&str),
) -> Result<TestContainerWorkflowOutcome, TestContainerWorkflowError> {
    let environment: BTreeMap<String, String> = process_environment();
    let subject_directory: PathBuf = subject_directory_of(working_directory);
    let repository_root: PathBuf = match subject_directory.ancestors().nth(3) {
        Some(found) => found.to_path_buf(),
        None => subject_directory.clone(),
    };
    let package_root: PathBuf = repository_root.join("package");
    let context_parent: PathBuf = subject_directory.join("node_modules/.monochromatic");
    let cargo_program: PathBuf = PathBuf::from("cargo");
    let input = TestContainerWorkflowInput {
        arguments,
        environment: &environment,
        working_directory,
        subject_directory: subject_directory.as_path(),
        package_root: package_root.as_path(),
        repository_root: repository_root.as_path(),
        context_parent: context_parent.as_path(),
        cargo_program: cargo_program.as_path(),
        podman_program: "podman",
        check_options: GateChecksOptions::default(),
    };
    return run_test_container_workflow(&input, print, print_error);
}
