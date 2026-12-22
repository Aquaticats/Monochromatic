//! What:
//!  The assembled live gate entry point that drives one `test-native-container.ts` run.
//! Why:
//!  The wrapper's `pair` operation must keep the startup,
//!  arguments,
//!  container paths,
//!  process boundaries,
//!  exit handling,
//!  output and evidence of the TypeScript gate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // bin/test-native-container.ts top-level flow around runGateChecks
//! ```

use std::path::PathBuf;

use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;

use crate::container_image_gate_limits::{
    GateLimits,
    build_memory_line,
    gate_container_bounds,
};
use crate::gate_arguments_clippy_toolchain::{
    ClippyToolchain,
    gate_clippy_toolchain,
};
use crate::gate_checks_error::NativeVerificationError;
use crate::gate_checks_pair::GateChecksOptions;
use crate::gate_checks_test_base::ensure_test_base;
use crate::gate_checks_wrapper::PairRunRequest;
use crate::gate_child_run_containers::{
    GateChildRunContainers,
    gate_run_containers_of as child_containers_of,
};
use crate::gate_live_base::LiveBase;
use crate::gate_live_build_image_cleanup::local_gate_live_image_names;
use crate::gate_live_pair::{
    GateLivePairInputs,
    GateLivePairMemoryMeter,
    GateLivePairNaming,
    run_gate_live_pair,
};
use crate::gate_live_wrapper_arguments::parse_gate_run_arguments;
use crate::gate_live_wrapper_configuration::LiveWrapperConfiguration;
use crate::gate_live_wrapper_error::GateLiveWrapperError;
use crate::gate_live_wrapper_evidence::{
    create_evidence_directory,
    path_text,
    shared_container_limits,
};
use crate::gate_live_wrapper_image::{
    build_and_inspect_gate_image,
    prepare_gate_image_context,
};
use crate::gate_manifest::GateFixtureRoot;
use crate::gate_manifest_fixture_root::{
    gate_fixture_root,
    gate_fixture_root_mount_options,
};
use crate::gate_manifest_image_tag::{
    NATIVE_TEST_IMAGE_REPOSITORY,
    gate_image_tag_of,
};
use crate::gate_manifest_run_containers::gate_run_containers_of as manifest_containers_of;
use crate::gate_manifest_run_manifest::{
    GateRunManifest,
    GateRunManifestFields,
    gate_run_manifest_of,
};
use crate::gate_profile_podman_report::PlainPodmanSecurity;
use crate::gate_profile_syscall_profile::syscall_profile_for_the_gate_containers;
use crate::gate_proof_records::gate_passed_record;
use crate::image_retention_gate_identity::gate_run_line_of;
use crate::image_retention_scratch::NativeContext;
use crate::sidecar_locks_problems::{
    describe_problem,
    sidecar_lock_problems,
};

/// Everything the synchronous gate preparation hands to the asynchronous check pair.
struct PreparedGateRun {
    /// Keeps the disposable build context alive until the pair ends.
    context: NativeContext,
    /// The run's evidence directory.
    evidence: PathBuf,
    /// The run manifest whose IDs the pair records.
    manifest: GateRunManifest,
    /// The child runner run containers whose IDs the pair records.
    child_run: GateChildRunContainers,
    /// The locked Clippy toolchain.
    toolchain: ClippyToolchain,
    /// The inspected test image ID.
    image: String,
    /// The checked gate limits.
    limits: GateLimits,
    /// The optional suite test filter.
    filter: Option<String>,
    /// The shared container limit flags.
    shared_limits: Vec<String>,
}

/// Prepare every synchronous step of the gate run on a blocking thread.
fn prepare_gate_run(
    configuration: &LiveWrapperConfiguration,
    gate_arguments: &[String],
    lines: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> Result<PreparedGateRun, GateLiveWrapperError> {
    let arguments = parse_gate_run_arguments(gate_arguments)?;
    if let Some(raised) = arguments.limits.raised.as_deref() {
        lines.push(raised.to_owned());
    }
    lines.push(build_memory_line(
        &arguments.limits.limits,
        &arguments.limits.clippy_limits,
        &arguments.limits.build_limits,
    ));
    let package_directory = configuration.locations.package_directory.as_path();
    let problems = sidecar_lock_problems(package_directory)?;
    if !problems.is_empty() {
        let mut reports: Vec<String> = Vec::new();
        for problem in &problems {
            reports.push(describe_problem(problem, package_directory)?);
        }
        return Err(GateLiveWrapperError::Verification(
            NativeVerificationError::new(reports.join("\n")),
        ));
    }
    let image_tag: String = gate_image_tag_of(&configuration.environment);
    let test_image: String = format!("{NATIVE_TEST_IMAGE_REPOSITORY}:{image_tag}");
    let names_before = local_gate_live_image_names(
        configuration.podman_program.as_str(),
        Some(&configuration.environment),
    )?;
    let evidence = create_evidence_directory(configuration)?;
    let evidence_text: String = path_text(evidence.as_path());
    let naming = GateLivePairNaming;
    let child_run = child_containers_of(evidence_text.as_str(), &naming);
    let manifest_run = manifest_containers_of(evidence_text.as_str());
    let environment_pairs = configuration.environment_pairs();
    let reporter = PlainPodmanSecurity::with_program(configuration.podman_program.as_str());
    let profile = syscall_profile_for_the_gate_containers(
        evidence_text.as_str(),
        &reporter,
        Some(environment_pairs.as_slice()),
    )?;
    lines.extend(profile.lines.iter().cloned());
    lines.push(gate_run_line_of(child_run.run_id.as_str()));
    let base_layers = LiveBase::with_context_base(configuration.context_base());
    let mut warn = |line: &str| {
        warnings.push(line.to_owned());
    };
    let test_base = ensure_test_base(
        &arguments.limits.limits,
        None,
        &configuration.locations,
        &base_layers,
        &mut warn,
    )?;
    let context = prepare_gate_image_context(
        configuration,
        test_base.id.as_str(),
        &arguments.limits.limits,
    )?;
    let mut capture_line = |line: &str| {
        lines.push(line.to_owned());
    };
    let image: String = build_and_inspect_gate_image(
        configuration,
        &base_layers,
        &context,
        &arguments.limits.build_limits,
        test_image.as_str(),
        names_before.as_slice(),
        &mut capture_line,
    )?;
    let shared_limits: Vec<String> = shared_container_limits(&profile);
    let mut disk_options = DiskWeightOptions {
        environment: Some(&configuration.environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    let bounds = gate_container_bounds(
        shared_limits.as_slice(),
        &arguments.limits.limits,
        &arguments.limits.clippy_limits,
        &mut disk_options,
    );
    let manifest_fields = GateRunManifestFields {
        evidence_directory: evidence_text.clone(),
        base: test_base.id.clone(),
        base_tag: test_base.tag.clone(),
        cachyos_image: test_base.cachyos_image.clone(),
        cachyos_image_id: test_base.cachyos_image_id.clone(),
        image: image.clone(),
        fixture_root: GateFixtureRoot {
            path: gate_fixture_root(),
            mount: gate_fixture_root_mount_options(),
        },
        limits: bounds.suite.clone(),
        clippy_limits: bounds.clippy.clone(),
        run: manifest_run,
        user: String::from("1000:1000"),
    };
    let manifest = gate_run_manifest_of(manifest_fields);
    manifest.write_manifest()?;
    lines.push(format!("Native wrapper verification evidence: {evidence_text}"));
    let toolchain = gate_clippy_toolchain(
        path_text(package_directory).as_str(),
        Some(&configuration.environment),
    )?;
    lines.push(format!(
        "The Clippy step runs the repository's locked Rust toolchain {}: {}",
        toolchain.toolchain, toolchain.sysroot
    ));
    return Ok(PreparedGateRun {
        context,
        evidence,
        manifest,
        child_run,
        toolchain,
        image,
        limits: arguments.limits,
        filter: arguments.filter,
        shared_limits,
    });
}

/// Run one assembled live gate run from its parsed task arguments through its evidence.
pub async fn run_live_gate_pair(
    configuration: &LiveWrapperConfiguration,
    request: &PairRunRequest<'_>,
    print_out: &mut dyn FnMut(&str),
    print_error: &mut dyn FnMut(&str),
) -> Result<(), GateLiveWrapperError> {
    let owned_configuration: LiveWrapperConfiguration = configuration.clone();
    let owned_arguments: Vec<String> = request.gate_arguments.to_vec();
    let stage = tokio::task::spawn_blocking(move || {
        let mut lines: Vec<String> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();
        let result: Result<PreparedGateRun, GateLiveWrapperError> =
            prepare_gate_run(&owned_configuration, owned_arguments.as_slice(), &mut lines, &mut warnings);
        return (lines, warnings, result);
    })
    .await
    .map_err(|error| {
        return GateLiveWrapperError::io(format!("gate preparation thread failed: {error}"));
    })?;
    let (lines, warnings, result) = stage;
    for line in lines {
        print_out(line.as_str());
    }
    for line in warnings {
        print_error(line.as_str());
    }
    let prepared: PreparedGateRun = result?;
    let _context_guard: &NativeContext = &prepared.context;
    let naming = GateLivePairNaming;
    let memory = GateLivePairMemoryMeter;
    let mut disk_options = DiskWeightOptions {
        environment: Some(&configuration.environment),
        control_group_root: None,
        user_id: None,
        rootful: None,
        stderr: None,
    };
    let inputs = GateLivePairInputs {
        image: prepared.image.as_str(),
        toolchain: &prepared.toolchain,
        filter: prepared.filter.as_deref(),
        limits: &prepared.limits,
        shared: prepared.shared_limits.as_slice(),
        run: &prepared.child_run,
        manifest: &prepared.manifest,
        environment: Some(&configuration.environment),
        naming: &naming,
        memory: &memory,
    };
    let options = GateChecksOptions {
        deadline_milliseconds: request.deadline_milliseconds,
        stop_grace_milliseconds: request.stop_grace_milliseconds,
    };
    let pair_result = run_gate_live_pair(&inputs, &mut disk_options, options, print_out)
        .await
        .map_err(GateLiveWrapperError::Verification);
    if let Err(error) = pair_result {
        prepared.manifest.write_manifest()?;
        return Err(error);
    }
    let passed_text: String = match serde_json::to_string(&gate_passed_record(prepared.image.as_str())) {
        Ok(serialized) => format!("{serialized}\n"),
        Err(error) => {
            let _written: Result<(), _> = prepared.manifest.write_manifest();
            return Err(GateLiveWrapperError::Manifest(
                crate::gate_manifest::GateManifestError::Serialize(error),
            ));
        }
    };
    std::fs::write(prepared.evidence.join("passed.json"), passed_text.as_bytes())?;
    prepared.manifest.write_manifest()?;
    return Ok(());
}
