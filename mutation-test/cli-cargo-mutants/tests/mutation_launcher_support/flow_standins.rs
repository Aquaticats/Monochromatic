//! What:
//!  Inert stand-ins and fixed inputs shared by the launcher flow controls.
//! Why:
//!  Both the success flow and the failure branches need the same recording starter,
//!  argument builder and scripted inspection result without starting host programs.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const starter = async (call) => ({ unit: call.unit, started: true, line: `${call.unit}: started` });
//! ```

/// Import the launcher environment map type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_arguments_launcher_options::Environment;
/// Import the launcher flow input type.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_launcher_run::LauncherRunInput;
/// Import the captured result record for image inspection.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_command::CapturedResult;
/// Import the mutation unit failure carrier.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_failure::MutationUnitsError;
/// Import the starter seam and its call record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_launch::{
    UnitStartCall,
    UnitStarter,
};
/// Import the started unit record.
use monochromatic_mutation_test_cli_cargo_mutants::mutation_units_start::StartedUnit;
/// Import interior mutability for recording start calls through a shared reference.
use std::cell::RefCell;
/// Import the sorted environment map.
use std::collections::BTreeMap;
/// Import the boxed future type of the starter seam.
use std::future::Future;
/// Import the pinned box for the object-safe starter result.
use std::pin::Pin;

/// What:
///  `FIXED_PACKAGE_DIRECTORY` is the package path used by the flow controls.
/// Why:
///  The parser resolves default paths from it and tests keep that path fixed.
const FIXED_PACKAGE_DIRECTORY: &str = "/repo/package/mutation-test/cli-cargo-mutants";

/// What:
///  `FIXED_HOME` is the home directory used by the flow controls.
/// Why:
///  Default log and temporary paths read it without touching the host home.
const FIXED_HOME: &str = "/h";

/// What:
///  `FIXED_WORKING_DIRECTORY` is the working directory used by the flow controls.
/// Why:
///  Relative option paths resolve against this fixed directory.
const FIXED_WORKING_DIRECTORY: &str = "/";

/// What:
///  `RecordingStarter` records each start call synchronously and accepts the unit or fails once.
///  Its `RefCell<Vec<UnitStartCall>>` stores calls because the starter is shared by reference;
///  `bool` records whether the scripted failure branch is active.
/// Why:
///  The launcher flow starts units through the shared trait and the test observes the calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RecordingStarter = { calls: UnitStartCall[]; fail: boolean };
/// ```
pub struct RecordingStarter {
    /// Unit start calls in order.
    pub calls: RefCell<Vec<UnitStartCall>>,
    /// Whether starting returns an unexpected failure instead of acceptance.
    pub fail: bool,
}

/// What:
///  The inert starter observes each call synchronously and answers without spawning.
/// Why:
///  Launching calls the starter in plan order and waits for the returned future.
impl UnitStarter for RecordingStarter {
    fn start(
        &self,
        call: UnitStartCall,
    ) -> Pin<Box<dyn Future<Output = Result<StartedUnit, MutationUnitsError>> + Send>> {
        // What: Record the call before building the answer.
        // Why: The test compares the asked unit and systemd-run arguments.
        self.calls.borrow_mut().push(call.clone());
        // What: Build either the scripted failure or an accepted start outcome.
        // Why: The failure path proves starter errors propagate as unexpected failures.
        let outcome = if self.fail {
            Err(MutationUnitsError::unexpected("Error", "starter failed"))
        } else {
            Ok(StartedUnit {
                unit: call.unit.clone(),
                started: true,
                line: format!("{}: started", call.unit),
            })
        };
        return Box::pin(async move {
            return outcome;
        });
    }
}

/// What:
///  Build the required launcher arguments for one flow test with fixed paths.
/// Why:
///  Tests vary only the label,
///  files and extra options while keeping all required flags valid.
pub fn launcher_argv(
    extra: &[&str],
    label: &str,
    files: &[&str],
) -> Vec<String> {
    // What: Start with the fixed required flags and explicit paths.
    // Why: The working tree, log, temporary directory and limiter path stay out of the host.
    let mut arguments: Vec<String> = vec![
        String::from("--task"),
        String::from("//p:t"),
        String::from("--tag-env"),
        String::from("IMG_TAG"),
        String::from("--image-repository"),
        String::from("localhost/product-test"),
        String::from("--root"),
        String::from("/w"),
        String::from("--log-dir"),
        String::from("/logs"),
        String::from("--tmp-dir"),
        String::from("/tmp-dir"),
        String::from("--gate-slot"),
        String::from("/g.ts"),
    ];
    for argument in extra {
        arguments.push(String::from(*argument));
    }
    arguments.push(String::from(label));
    for file in files {
        arguments.push(String::from(*file));
    }
    return arguments;
}

/// What:
///  Build the fixed injected environment for one flow test.
/// Why:
///  Parsing and inspection read only this map and never the host environment.
pub fn launcher_environment(extra: &[(&str, &str)]) -> Environment {
    // What: Create the sorted environment map.
    // Why: The launcher parser and runtime inspect entries from this map.
    let mut environment: Environment = BTreeMap::<String, String>::new();
    environment.insert(String::from("PATH"), String::from("/bin"));
    environment.insert(
        String::from("MUTATION_LAUNCHER_PROBE"),
        String::from("launcher-only"),
    );
    for (name, value) in extra {
        environment.insert(String::from(*name), String::from(*value));
    }
    return environment;
}

/// What:
///  Build one valid scripted image inspection response for a unit tag.
/// Why:
///  A full content-addressed ID makes the image check pass.
pub fn inspected_image() -> CapturedResult {
    // What: Build the 64 lowercase hex image ID from a repeated digit.
    // Why: Tests avoid hardcoded digest strings and get a valid full ID.
    let image_id: String = "a".repeat(64);
    return CapturedResult {
        status: 0,
        signal: String::new(),
        stdout: format!("{image_id}\n"),
        stderr: String::new(),
    };
}

/// What:
///  Build the launcher flow input over borrowed arguments and environment.
/// Why:
///  Every flow test shares the same fixed home,
///  package directory and working directory.
pub fn flow_input<'text>(
    argv: &'text [String],
    environment: &'text Environment,
) -> LauncherRunInput<'text> {
    return LauncherRunInput {
        argv,
        environment,
        home: FIXED_HOME,
        package_directory: FIXED_PACKAGE_DIRECTORY,
        working_directory: FIXED_WORKING_DIRECTORY,
    };
}
