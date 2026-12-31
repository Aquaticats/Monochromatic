//! The production adapter for the controls-only planted controls command.
//!
//! What:
//!  Parses the command line and environment,
//!  resolves the tested image,
//!  creates the evidence directory and disposable context,
//!  and delegates the skip or run decision to the planted-evidence layer.
//! Why:
//!  The command keeps the captured TypeScript flags,
//!  refusal text,
//!  exit statuses and artifacts while using the shared Rust plumbing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/native-planted-controls-only.ts
//! ```

/// Import the command host seam and context trait.
use crate::planted_controls_command_host::{
    PlantedControlsCommandError,
    PlantedControlsCommandHost,
    PlantedControlsContext,
};
/// Import the planted-evidence decision and its records.
use crate::planted_evidence_ensure::{
    EnsurePlantedControlsCall,
    PlantedControlSetting,
    PlantedDecision,
    ensure_planted_controls,
};
/// Import the planted-evidence refusal shape.
use crate::planted_evidence_error::PlantedEvidenceError;
/// Import one planted control record.
use crate::planted_evidence_record::PlantedControl;
/// Import the complete planted control table.
use crate::planted_guards_controls::planted_controls;
/// Import the compiled harness identity.
use crate::planted_proof_identity::running_planted_harness_id;
/// Import the controls-only image option reader.
use crate::planted_units_parallel_plan::image_option_of;
/// Import the shared captured command outcome.
use git_policy_cli_container_tests::base_image_command_process::CommandOutcome;
/// Import the shared gate image repository constant,
/// tag variable name and tag reader.
use git_policy_cli_container_tests::gate_manifest_image_tag::{
    GATE_IMAGE_TAG_VARIABLE,
    NATIVE_TEST_IMAGE_REPOSITORY,
    gate_image_tag_of,
};
/// Import the shared campaign evidence directory prefix.
use git_policy_cli_container_tests::gate_proof::CAMPAIGN_PREFIX;
/// Import the shared unit state record for the unused beside-unit callback.
use git_policy_cli_container_tests::gate_verdict_unit_running::UnitState;
/// Import JavaScript-compatible whitespace trimming.
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;
/// Import Node-compatible path joining.
use monochromatic_mutation_test_cli_cargo_mutants::campaign_record_path::join_path;
/// Import the shared container disk-weight options.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight_types::DiskWeightOptions;
/// Import the shared container-limit parser and its records.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limit_options::{
    ParseContainerLimitOptionsInput,
    ParsedContainerLimitOptions,
    parse_container_limit_options,
};
/// Import the shared limits record and started-container limit builder.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_limits::{
    ContainerLimits,
    run_limit_arguments,
};
/// Import shared interior mutability for two output closures.
use std::cell::RefCell;
/// Import ordered environment maps.
use std::collections::BTreeMap;
/// Import directory creation.
use std::fs;
/// Import stream writing.
use std::io::Write;
/// Import borrowed path types.
use std::path::Path;
/// Import the disposable evidence directory builder.
use tempfile::Builder;

/// Prefix of the disposable build context created by the command.
///
/// What:
///  A static borrowed prefix because the context helper and the TypeScript command share it.
/// Why:
///  The captured context directory name starts with these words.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'monochromatic-git-policy-cli-planted-'
/// ```
pub const CONTEXT_PREFIX: &str = "monochromatic-git-policy-cli-planted-";

/// Format argument of the Podman image inspection call.
///
/// What:
///  A static borrowed format text because the captured call passes it unchanged.
/// Why:
///  Podman prints the full image ID with this template.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '{{.Id}}'
/// ```
pub const IMAGE_INSPECT_FORMAT: &str = "{{.Id}}";

/// Suffix of the random evidence directory after the campaign prefix.
///
/// What:
///  A static borrowed suffix because campaigns look for the combined prefix.
/// Why:
///  The evidence directory name starts with `native-mutation-planted-`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${campaignPrefix}planted-`
/// ```
const EVIDENCE_DIRECTORY_SUFFIX: &str = "planted-";

/// Inputs the command adapter reads from its process boundary.
///
/// What:
///  Holds the raw arguments,
///  environment map and working directory as explicit borrowed values.
/// Why:
///  Tests hand in isolated values while the binary supplies process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Input = { argv: readonly string[]; environment: NodeJS.ProcessEnv; workingDirectory: string };
/// ```
pub struct CheckPlantedControlsInput<'input> {
    /// Arguments after the program name.
    pub argv: &'input [String],
    /// Process environment values the command reads.
    pub environment: &'input BTreeMap<String, String>,
    /// Directory whose `target/verification` receives evidence.
    pub working_directory: &'input str,
}

/// Create the random evidence directory under the evidence root.
///
/// What:
///  Uses the shared temporary directory builder with the campaign prefix and keeps the path.
/// Why:
///  A unique directory keeps campaigns from reading another run's record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtemp(join(evidenceRoot, `${campaignPrefix}planted-`))
/// ```
fn create_evidence_directory(evidence_root: &str) -> Result<String, PlantedEvidenceError> {
    let prefix: String = format!("{CAMPAIGN_PREFIX}{EVIDENCE_DIRECTORY_SUFFIX}");
    let directory = match Builder::new()
        .prefix(prefix.as_str())
        .tempdir_in(Path::new(evidence_root))
    {
        Ok(created) => created,
        Err(error) => return Err(PlantedEvidenceError::from_io(&error)),
    };
    let kept = directory.keep();
    return Ok(kept.to_string_lossy().into_owned());
}

/// Build the container limit arguments the controls run under.
///
/// What:
///  Starts with the init and no-network options and appends the shared limit arguments.
/// Why:
///  The captured run always gives every control container those bounds and no disk weight
///  when the environment switch or cgroup inspection says so.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ['--init', '--network=none', ...runLimitArguments({ limits, withPidsLimit: true })]
/// ```
fn setting_limits(
    limits: &ContainerLimits,
    environment: &BTreeMap<String, String>,
    stderr: &mut dyn Write,
) -> Vec<String> {
    let mut options: DiskWeightOptions<'_> = DiskWeightOptions {
        environment: Some(environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: Some(stderr),
    };
    let mut arguments: Vec<String> = vec![String::from("--init"), String::from("--network=none")];
    arguments.extend(run_limit_arguments(limits, true, &mut options));
    return arguments;
}

/// Forwards proof diagnostic bytes to the command's shared output cell.
///
/// What:
///  A writer over the shared cell holding the supplied standard output sink.
/// Why:
///  Proof diagnostics and decision lines must reach the same chosen stream in write order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const proofStdout = stdout;
/// ```
struct SharedOutputWriter<'cell, 'sink> {
    /// Cell holding the command's chosen standard output writer.
    cell: &'cell RefCell<&'sink mut dyn Write>,
}

/// Implement writing through the shared output cell.
impl std::io::Write for SharedOutputWriter<'_, '_> {
    /// Borrow the chosen sink and write the bytes.
    fn write(
        &mut self,
        bytes: &[u8],
    ) -> std::io::Result<usize> {
        let mut sink = self.cell.borrow_mut();
        return (**sink).write(bytes);
    }

    /// Borrow the chosen sink and flush it.
    fn flush(&mut self) -> std::io::Result<()> {
        let mut sink = self.cell.borrow_mut();
        return (**sink).flush();
    }
}

/// Run the controls-only command and return its process exit status.
///
/// What:
///  Parses arguments,
///  resolves the image,
///  creates the evidence directory,
///  runs the decision step,
///  making the build context only when that step runs the controls,
///  printing a caught failure line and returning one on failure.
/// Why:
///  The binary and fixture replay share one operation over injected streams and effects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const { limits, rest } = parseContainerLimitOptions({ options: process.argv.slice(2), acceptPidsLimit: true });
/// const [givenImage] = imageOptionOf(rest);
/// // resolve image, mkdir, mkdtemp, ensurePlantedControls(run: () => createNativeContext() and run the controls)
/// ```
pub fn check_planted_controls_into(
    input: &CheckPlantedControlsInput<'_>,
    host: &mut dyn PlantedControlsCommandHost,
    stdout: &mut dyn Write,
    stderr: &mut dyn Write,
) -> Result<i32, PlantedControlsCommandError> {
    let no_valueless: Vec<String> = Vec::new();
    let parsed: ParsedContainerLimitOptions =
        match parse_container_limit_options(&ParseContainerLimitOptionsInput {
            options: input.argv,
            accept_pids_limit: true,
            valueless_flags: no_valueless.as_slice(),
        }) {
            Ok(found) => found,
            Err(error) => return Err(PlantedControlsCommandError::ContainerLimits(error)),
        };
    let image_words: Vec<String> = match image_option_of(parsed.rest.as_slice()) {
        Ok(found) => found,
        Err(error) => return Err(PlantedControlsCommandError::MutationArguments(error)),
    };
    let image_tag: &str = gate_image_tag_of(
        input
            .environment
            .get(GATE_IMAGE_TAG_VARIABLE)
            .map(String::as_str),
    );
    let image_reference: String = format!("{NATIVE_TEST_IMAGE_REPOSITORY}:{image_tag}");
    let resolved_image: String = match image_words.first() {
        Some(given) => given.clone(),
        None => {
            let inspect_args: Vec<String> = vec![
                String::from("image"),
                String::from("inspect"),
                image_reference,
                String::from("--format"),
                String::from(IMAGE_INSPECT_FORMAT),
            ];
            let inspected: CommandOutcome = match host.run_podman(inspect_args.as_slice()) {
                Ok(outcome) => outcome,
                Err(error) => return Err(PlantedControlsCommandError::Evidence(error)),
            };
            String::from(javascript_trimmed(inspected.stdout.as_str()))
        }
    };
    let target_root: String = join_path(input.working_directory, "target");
    let evidence_root_text: String = join_path(target_root.as_str(), "verification");
    let root_created = fs::create_dir_all(Path::new(evidence_root_text.as_str()));
    if let Err(error) = root_created {
        return Err(PlantedControlsCommandError::Evidence(
            PlantedEvidenceError::from_io(&error),
        ));
    }
    let evidence_directory: String = match create_evidence_directory(evidence_root_text.as_str()) {
        Ok(found) => found,
        Err(error) => return Err(PlantedControlsCommandError::Evidence(error)),
    };
    let control_limits: Vec<String> = setting_limits(&parsed.limits, input.environment, stderr);
    let setting: PlantedControlSetting = PlantedControlSetting {
        base: resolved_image.clone(),
        limits: control_limits,
        // Empty until the controls run: the closure below makes the build context and fills this in.
        context: String::new(),
        evidence: evidence_directory,
    };
    let controls_table: Vec<PlantedControl> = planted_controls();
    let harness_identity: String = running_planted_harness_id();
    let stdout_cell: RefCell<&mut dyn Write> = RefCell::new(stdout);
    let stderr_cell: RefCell<&mut dyn Write> = RefCell::new(stderr);
    let mut proof_stdout: SharedOutputWriter<'_, '_> = SharedOutputWriter {
        cell: &stdout_cell,
    };
    let ensure_result: Result<PlantedDecision, PlantedEvidenceError> = {
        let mut log_line = |message: &str| {
            let mut sink = stdout_cell.borrow_mut();
            let _written: std::io::Result<()> = writeln!(&mut **sink, "{message}");
        };
        let mut error_line = |message: &str| {
            let mut sink = stderr_cell.borrow_mut();
            let _written: std::io::Result<()> = writeln!(&mut **sink, "{message}");
        };
        let mut inspect_unit = |_unit: &str| -> Result<UnitState, PlantedEvidenceError> {
            return Ok(UnitState {
                state: String::new(),
                invocation: String::new(),
            });
        };
        let mut run_controls =
            |run_setting: &PlantedControlSetting| -> Result<(), PlantedEvidenceError> {
                // What:     `host.create_context(..)?` makes a new folder for the image build. The trailing `?`
                //           returns the error from this closure at once, and otherwise hands on the folder.
                //           `Box<dyn PlantedControlsContext>` is an owned value of any type with that interface
                //           (not `Rc` or `Arc`, which are for several owners). Dropping it removes the folder.
                // Why:      The context lives in a folder of the checkout that every run shares. Only a run of
                //           the controls uses it, so a run that skips on proof must not fail when it cannot be used.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // using context = createContext(prefix);
                // ```
                let context_guard: Box<dyn PlantedControlsContext> =
                    host.create_context(CONTEXT_PREFIX)?;
                // `clone()` copies the borrowed setting, so the copy can carry the new folder.
                let mut built_setting: PlantedControlSetting = run_setting.clone();
                built_setting.context = context_guard.path().to_string_lossy().into_owned();
                let mut sink = stdout_cell.borrow_mut();
                return host.run_planted_controls(&built_setting, &mut **sink);
            };
        let mut call = EnsurePlantedControlsCall {
            setting,
            evidence_root: evidence_root_text.as_str(),
            evidence_prefix: CAMPAIGN_PREFIX,
            skip_requested: false,
            beside: None,
            run: &mut run_controls,
            controls: controls_table.as_slice(),
            log: &mut log_line,
            proof_stdout: &mut proof_stdout,
            harness: harness_identity.as_str(),
            inspect: &mut inspect_unit,
            require_published: true,
            error_log: &mut error_line,
        };
        ensure_planted_controls(&mut call)
    };
    return match ensure_result {
        Ok(_decision) => Ok(0),
        Err(error) => {
            let detail: String = match &error {
                PlantedEvidenceError::Verification {
                    message,
                } => message.clone(),
                other => other.js_string(),
            };
            let mut stderr_sink = stderr_cell.borrow_mut();
            let _written: std::io::Result<()> = writeln!(
                &mut **stderr_sink,
                "Planted controls FAILED over image {resolved_image}: {detail}"
            );
            Ok(1)
        }
    };
}
