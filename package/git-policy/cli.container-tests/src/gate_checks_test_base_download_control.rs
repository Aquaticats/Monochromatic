//! What:
//!  Run the control of the gate base image's download step and report its answer.
//! Why:
//!  The control runs in an image layered over the gate base with no network,
//!  the runner prints the control's own lines and exits with its status,
//!  and its options are checked before an image or container is reached.
//!  Captured from `package/git-policy/cli/bin/native-test-base-download-control.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-test-base-download-control.ts';
//! ```

/// Import formatting for the error's sentence.
use std::fmt;

/// Import ordered maps for the child environment and disk-weight options.
use std::collections::BTreeMap;
/// Import path buffer for Containerfile and context words.
use std::path::PathBuf;

/// Import the container limits and their argument builders.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;
/// Import the container limit parser and its refusal type.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_errors::CargoMutantsToolingError as LimitOptionError;
/// Import the shared container limit parser and its input type.
///
/// What:
///     `parse_container_limit_options` reads the limit flags (`--cpus`,
///     `--memory`,
///     `--pids-limit`) into `ContainerLimits`,
///     and `ParseContainerLimitOptionsInput` is what it takes (the words and the accepted flag list);
///     their sibling `ContainerLimits` is what it answers.
/// Why:
///     the download control checks its limit options with the same parser every other runner uses,
///     so its refusals match the captured ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseContainerLimitOptions({ options, acceptPidsLimit: false });
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    parse_container_limit_options,
};
/// Import the shared container limits and their podman argument builders.
///
/// What:
///     `ContainerLimits` is the parsed bounds record,
///     `build_limit_arguments` writes the build-time memory and CPU flags,
///     and `run_limit_arguments` writes the started-container flags;
///     their siblings in the same catalog are the disk weight options imported above.
/// Why:
///     the control builds and runs its container with the same bounds the gate's own image build uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { buildLimitArguments, runLimitArguments } from './container-limits.ts';
/// ```
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    build_limit_arguments,
    run_limit_arguments,
};

/// Import the verification refusal type.
use crate::gate_checks_error::NativeVerificationError;
/// Import the test base entry point and its refusal type.
use crate::gate_checks_test_base::ensure_test_base;
/// Import the test base layer seam,
/// its request and its error type.
///
/// What:
///     `TestBaseLayers` is the trait that runs a base image command and creates a build context,
///     `TestBaseCommandRequest` is one command request,
///     `TestBaseError` is a verification refusal or a filesystem failure,
///     `TestBaseLocations` are the paths a layer is built from,
///     and `run_command_checked` runs a request and answers the outcome;
///     their sibling is the production layer implementing the trait.
/// Why:
///     `run_download_control` takes the trait so the control can run over a scripted layer in tests
///     and over podman in production.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { TestBaseLayers } from './gate-checks-test-base-layers.ts';
/// ```
use crate::gate_checks_test_base_layers::{
    TestBaseCommandRequest,
    TestBaseError,
    TestBaseLayers,
    TestBaseLocations,
    run_command_checked,
};
/// Import the command outcome type.
use crate::gate_checks_test_base_layers::TestBaseCommandOutcome;
/// Import JavaScript whitespace trimming for printed line checks.
use crate::installation_javascript_text::javascript_trimmed;
/// Import trailing JavaScript whitespace trimming for printed lines.
use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::text_time_and_records_written_like_javascript::text_operations_like_javascript::trim_javascript_end;

/// Option that names an existing gate base image instead of asking for one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const baseImageOptionName = '--base-image';
/// ```
pub const BASE_IMAGE_OPTION_NAME: &str = "--base-image";

/// Milliseconds the control's container may run before it is stopped.
///
/// What:
///  `u64` holds the ten-minute bound;
///  `u32` would still fit but the command request uses `u64`.
/// Why:
///  room for three 60-second step cases,
///  a body over its limit and the container start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controlDeadlineMilliseconds = 600_000;
/// ```
pub const CONTROL_DEADLINE_MILLISECONDS: u64 = 600_000;

/// Repository and tag of the control's image.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const controlImageTag = 'localhost/git-policy-native-test-base-control:latest';
/// ```
pub const CONTROL_IMAGE_TAG: &str = "localhost/git-policy-native-test-base-control:latest";

/// What the download control's options parsed into.
///
/// What:
///  `DownloadControlOptions` holds the container limits and the optional named base image;
///  its sibling a positional tuple would hide which value is optional.
/// Why:
///  the runner needs both before planning the build and run arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const { limits: containerLimits, rest: remaining } = parseContainerLimitOptions(...);
/// // const [firstRemaining, secondRemaining, ...moreRemaining] = remaining;
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct DownloadControlOptions {
    /// Container limits parsed from the option words.
    pub limits: ContainerLimits,
    /// Existing base image reference when `--base-image` was given.
    pub base_image: Option<String>,
}

/// What the download control may fail with.
///
/// What:
///  `DownloadControlError` keeps the limit parser's tooling error,
///  a verification refusal and a test base error apart;
///  its sibling one error type would lose the error class each path reports.
/// Why:
///  the script's refusals carry different TypeScript error names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throws NativeVerificationError, CargoMutantsToolingError or a raw Error from ensureTestBase.
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DownloadControlError {
    /// A verification refusal from the control runner.
    Verification(
        /// The refusal with its class name and sentence.
        NativeVerificationError,
    ),
    /// A limit option refusal whose class name is `CargoMutantsToolingError`.
    Tooling {
        /// The parser's sentence.
        message: String,
    },
    /// A failure from ensuring the gate base image.
    TestBase(
        /// The base image refusal,
        /// which keeps a verification refusal apart from a filesystem error.
        TestBaseError,
    ),
}

/// Methods that name and read one control failure.
impl DownloadControlError {
    /// Answer the TypeScript-style error class name.
    pub fn name(&self) -> &'static str {
        return match self {
            Self::Verification(_) => "NativeVerificationError",
            Self::Tooling {
                ..
            } => "CargoMutantsToolingError",
            Self::TestBase(error) => error.name(),
        };
    }

    /// Answer the error message text.
    pub fn message(&self) -> String {
        return match self {
            Self::Verification(error) => String::from(error.message()),
            Self::Tooling {
                message,
            } => message.clone(),
            Self::TestBase(error) => error.message(),
        };
    }
}

/// Render the control error as its sentence.
impl fmt::Display for DownloadControlError {
    /// Write the error's sentence into the formatter.
    fn fmt(
        &self,
        formatter: &mut fmt::Formatter<'_>,
    ) -> fmt::Result {
        return formatter.write_str(self.message().as_str());
    }
}

/// Mark the control error as a standard error value.
impl std::error::Error for DownloadControlError {}

/// Convert a verification refusal into the control error.
impl From<NativeVerificationError> for DownloadControlError {
    /// Wrap the refusal unchanged.
    fn from(error: NativeVerificationError) -> Self {
        return Self::Verification(error);
    }
}

/// Convert a test base error into the control error.
impl From<TestBaseError> for DownloadControlError {
    /// Wrap the test base error unchanged.
    fn from(error: TestBaseError) -> Self {
        return Self::TestBase(error);
    }
}

/// Convert one limit parser refusal into the control error.
fn tooling_error(error: LimitOptionError) -> DownloadControlError {
    return DownloadControlError::Tooling {
        message: error.to_string(),
    };
}

/// Parse the control's command line words,
/// refusing anything but the named base image and limit options.
///
/// What:
///  parses container limits,
///  then checks the remaining words are an optional `--base-image <reference>`,
///  and refuses missing or extra values with the script's sentences.
/// Why:
///  every bad option is refused before `ensureTestBase` or Podman is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { limits, rest } = parseContainerLimitOptions({ options: process.argv.slice(2), acceptPidsLimit: true });
/// // check remaining words ...
/// ```
pub fn parse_download_control_arguments(
    arguments: &[String]
) -> Result<DownloadControlOptions, DownloadControlError> {
    let parser_input = ParseContainerLimitOptionsInput {
        options: arguments,
        accept_pids_limit: true,
        valueless_flags: &[],
    };
    let parsed = match parse_container_limit_options(&parser_input) {
        Ok(value) => value,
        Err(error) => {
            return Err(tooling_error(error));
        }
    };
    let remaining: Vec<String> = parsed.rest;
    let first: Option<&String> = remaining.first();
    let second: Option<&String> = remaining.get(1);
    let has_more: bool = remaining.len() > 2;
    let first_is_named: bool =
        matches!(first, Some(value) if value.as_str() != BASE_IMAGE_OPTION_NAME);
    if has_more || first_is_named {
        return Err(DownloadControlError::Verification(
            NativeVerificationError::new(format!(
                "Only --base-image <reference>, --memory <size>, --cpus <count> and --pids-limit <count> are accepted, got {}.",
                remaining.join(" ")
            )),
        ));
    }
    let names_base: bool = matches!(first, Some(value) if value.as_str() == BASE_IMAGE_OPTION_NAME);
    if names_base {
        let missing_value: bool = match second {
            Some(value) => value.is_empty(),
            None => true,
        };
        if missing_value {
            return Err(DownloadControlError::Verification(
                NativeVerificationError::new("--base-image needs an image reference."),
            ));
        }
    }
    let base_image: Option<String> = match (names_base, second) {
        (true, Some(value)) => Some(value.clone()),
        _ => None,
    };
    return Ok(DownloadControlOptions {
        limits: parsed.limits,
        base_image,
    });
}

/// The Containerfile and context folder of the control image.
fn control_paths(locations: &TestBaseLocations) -> (String, String) {
    let containerfile: PathBuf = locations
        .package_directory
        .join("native-test-base/control.Containerfile");
    let context: PathBuf = locations.package_directory.join("native-test-base");
    return (
        containerfile.to_string_lossy().into_owned(),
        context.to_string_lossy().into_owned(),
    );
}

/// Print one line when its trimmed text is nonempty,
/// removing trailing whitespace only.
///
/// What:
///  mirrors `if (text.trim() !== '') print(text.trimEnd())`.
/// Why:
///  an empty control stream prints no line while a stream with text keeps its leading spaces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (text.trim() !== '') console.log(text.trimEnd());
/// ```
fn print_if_nonempty(
    text: &str,
    print: &mut dyn FnMut(&str),
) {
    if !javascript_trimmed(text).is_empty() {
        print(trim_javascript_end(text));
    }
}

/// Run the download control with an injected test base layer.
///
/// What:
///  parses options,
///  ensures the gate base when no `--base-image` was named,
///  builds the control image,
///  runs its container with no network,
///  prints its lines and returns its exit status,
///  reporting a failed control sentence and status when nonzero.
/// Why:
///  a person reads the control's own verdict and the runner exits with it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level script body in native-test-base-download-control.ts
/// ```
pub fn run_download_control<L: TestBaseLayers + ?Sized>(
    arguments: &[String],
    environment: &BTreeMap<String, String>,
    locations: &TestBaseLocations,
    layers: &L,
    print_out: &mut dyn FnMut(&str),
    print_error: &mut dyn FnMut(&str),
) -> Result<i32, DownloadControlError> {
    let options: DownloadControlOptions = parse_download_control_arguments(arguments)?;
    // The base image reference the control's image starts from.
    let base_image: String = match options.base_image.as_ref() {
        Some(named) => named.clone(),
        None => {
            let mut warn = |line: &str| {
                print_error(line);
            };
            let built = ensure_test_base(&options.limits, None, locations, layers, &mut warn)?;
            print_out(
                format!(
                    "Found or built the gate base {} ({}) on {} ({}).",
                    built.tag, built.id, built.cachyos_image, built.cachyos_image_id
                )
                .as_str(),
            );
            built.id
        }
    };
    let (control_containerfile, control_context) = control_paths(locations);
    // The control image built on the gate base image.
    let mut build_words: Vec<String> = vec![
        String::from("build"),
        String::from("--pull=never"),
        String::from("--build-arg"),
        format!("CONTROL_BASE_IMAGE={base_image}"),
    ];
    build_words.extend(build_limit_arguments(&options.limits));
    build_words.push(String::from("--tag"));
    build_words.push(String::from(CONTROL_IMAGE_TAG));
    build_words.push(String::from("--file"));
    build_words.push(control_containerfile);
    build_words.push(control_context);
    let build_request = TestBaseCommandRequest {
        program: String::from("podman"),
        args: build_words,
        capture: false,
        environment: Some(environment.clone()),
        deadline_milliseconds: None,
    };
    let _built: TestBaseCommandOutcome = run_command_checked(layers, &build_request, false)?;
    // The container run arguments, including the disk-weight options the environment decides.
    let mut disk_options = DiskWeightOptions {
        environment: Some(environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    let mut run_words: Vec<String> = vec![
        String::from("run"),
        String::from("--rm"),
        String::from("--init"),
        String::from("--network=none"),
    ];
    run_words.extend(run_limit_arguments(
        &options.limits,
        true,
        &mut disk_options,
    ));
    run_words.push(String::from(CONTROL_IMAGE_TAG));
    let run_request = TestBaseCommandRequest {
        program: String::from("podman"),
        args: run_words,
        capture: true,
        environment: Some(environment.clone()),
        deadline_milliseconds: Some(CONTROL_DEADLINE_MILLISECONDS),
    };
    let control: TestBaseCommandOutcome = run_command_checked(layers, &run_request, true)?;
    print_if_nonempty(control.stdout.as_str(), print_out);
    print_if_nonempty(control.stderr.as_str(), print_error);
    if control.status != Some(0) {
        let status_text: String = match control.status {
            Some(code) => code.to_string(),
            None => String::from("none"),
        };
        let signal_text: String = match control.signal.as_deref() {
            Some(word) => String::from(word),
            None => String::from("none"),
        };
        print_error(format!(
            "The control of the gate base image's download step refused what the step did (status {status_text}, signal {signal_text})."
        ).as_str());
        let exit_status: i32 = match control.status {
            Some(code) => code,
            None => 1,
        };
        return Ok(exit_status);
    }
    return Ok(0);
}

/// Sidecar controls for the captured download control cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // download-control cases in test-base.json.
/// ```
#[cfg(test)]
#[path = "gate_checks_test_base_download_control_tests.rs"]
mod tests;
