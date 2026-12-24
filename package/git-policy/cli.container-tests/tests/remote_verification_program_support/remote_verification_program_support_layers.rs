//! Layer fixture builder for the remote verification program reference tests.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;
use std::rc::Rc;

use git_policy_cli_container_tests::gate_profile_podman_report::PlainPodmanSecurity;
use git_policy_cli_container_tests::remote_prepare_gate_command::PlainGateCommands;
use git_policy_cli_container_tests::remote_verdict_production_program::SystemProgramOperations;
use git_policy_cli_container_tests::remote_verification_program_layers::{
    ProgramLayerParts,
    RemoteVerificationProgramLayers,
};

use crate::runner_support::{
    environment_map,
    recording_lines,
    recording_warnings,
};

/// Built layers and the recordings they produce.
pub struct LayerFixture {
    /// The adapters under test.
    pub operations: SystemProgramOperations,
    /// Printed stage and control lines.
    pub lines: Rc<RefCell<Vec<String>>>,
    /// Written pull warnings.
    pub warnings: Rc<RefCell<Vec<u8>>>,
}

/// Build layers whose commands all run the native stand-in links in one case bin folder.
pub fn build_layers(
    bin_dir: &Path,
    repo_root: &Path,
    crate_dir: &Path,
    environment_pairs: &[(String, String)],
    rustup_environment: Option<BTreeMap<String, String>>,
    _log_cwd: bool,
) -> LayerFixture {
    let (lines_printer, lines) = recording_lines();
    let (warning_writer, warnings) = recording_warnings();
    let security_program: String = bin_dir.join("podman").to_string_lossy().into_owned();
    let parts: ProgramLayerParts = ProgramLayerParts {
        commands: Box::new(PlainGateCommands::with_environment(
            environment_pairs.to_vec(),
            Vec::new(),
        )),
        pid_runner: Box::new(PlainGateCommands::with_environment(
            environment_pairs.to_vec(),
            Vec::new(),
        )),
        security: Box::new(PlainPodmanSecurity::with_program(security_program.as_str())),
        security_environment: Some(environment_pairs.to_vec()),
        repository_root: repo_root.to_path_buf(),
        crate_directory: crate_dir.to_string_lossy().into_owned(),
        build_log_folder: crate_dir.to_path_buf(),
        run_as_root: false,
        rustup_environment: rustup_environment.or_else(|| {
            return Some(environment_map(environment_pairs));
        }),
        command_environment: Some(environment_pairs.to_vec()),
        lines: lines_printer,
        warnings: warning_writer,
    };
    return LayerFixture {
        operations: SystemProgramOperations::with_layers(
            RemoteVerificationProgramLayers::from_parts(parts),
        ),
        lines,
        warnings,
    };
}
