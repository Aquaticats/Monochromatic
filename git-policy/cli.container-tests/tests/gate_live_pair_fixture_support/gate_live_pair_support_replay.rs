//! What:
//!  Replays one captured live gate pair case through the Rust call and sibling modules.
//! Why:
//!  Each case materializes one disposable root,
//!  writes the native stand-in and compares the observed result with the TS corpus.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await runGateChecks({ testRun, clippyRun });
//! ```

/// Import the ordered child environment map.
use std::collections::BTreeMap;
/// Import filesystem operations for fixture setup and result reads.
use std::fs;
/// Import path types.
use std::path::{
    Path,
    PathBuf,
};
/// Import duration and instant for timing.
use std::time::{
    Duration,
    Instant,
};

/// Import JSON map and value types.
use serde_json::{
    Map,
    Value,
};

/// Import the shared disk weight environment constants.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::{
    DISK_WEIGHT_OFF,
    DISK_WEIGHT_SWITCH,
};
/// Import the shared disk weight options type.
use monochromatic_mutation_test_cli_cargo_mutants::container_options_disk_weight::DiskWeightOptions;

/// Import the checked gate limits builder.
use git_policy_cli_container_tests::container_image_gate_limits::GateLimits;
/// Import the Clippy toolchain record.
use git_policy_cli_container_tests::gate_arguments_clippy_toolchain::ClippyToolchain;
/// Import the check pair options.
use git_policy_cli_container_tests::gate_checks_pair::GateChecksOptions;
/// Import the child run container builder.
use git_policy_cli_container_tests::gate_child_run_containers::{
    GateChildRunContainers,
    gate_run_containers_of as child_run_containers_of,
};
/// Import the public live pair contract and production naming adapter.
use git_policy_cli_container_tests::gate_live_pair::{
    GateLivePairInputs,
    GateLivePairNaming,
    run_gate_live_pair,
};
/// Import the manifest records and run container builder.
use git_policy_cli_container_tests::gate_manifest::GateFixtureRoot;
use git_policy_cli_container_tests::gate_manifest_fixture_root::{
    gate_fixture_root,
    gate_fixture_root_mount_options,
};
use git_policy_cli_container_tests::gate_manifest_run_containers::gate_run_containers_of as manifest_run_containers_of;
use git_policy_cli_container_tests::gate_manifest_run_manifest::{
    GateRunManifestFields,
    gate_run_manifest_of,
};

/// Import the shared support helpers.
use super::gate_live_pair_support_common::{
    InertMemoryMeter,
    ReplayOutput,
    bounds_from_input,
    disabled_disk_weight_options,
    error_value,
    insert_environment,
    limits_from_input,
    materialize_root,
    normalize_root,
    printed_value,
    recorded_calls,
    run_records_value,
    scratch_dir,
    string_at,
    strings_at,
};

/// Replay one captured live pair case and answer its observed JSON and timing.
pub async fn replay_case(case: &Value) -> ReplayOutput {
    let name: String = string_at(case, "name");
    let input: &Value = &case["input"];
    let directory = scratch_dir(name.as_str());
    let root: &Path = directory.path();
    let bin_dir: PathBuf = root.join("bin");
    let home_dir: PathBuf = root.join("home");
    let run_dir: PathBuf = root.join("run");
    let seq_dir: PathBuf = root.join("seq");
    for folder in [&bin_dir, &home_dir, &run_dir, &seq_dir] {
        fs::create_dir_all(folder).expect("fixture directory exists");
    }
    let log_path: PathBuf = root.join("podman-calls.jsonl");
    fs::write(log_path.as_path(), b"").expect("argument log starts empty");
    let link: PathBuf = bin_dir.join("podman");
    std::os::unix::fs::symlink(
        PathBuf::from(env!("CARGO_BIN_EXE_gate_live_pair_stand_in")),
        link.as_path(),
    )
    .expect("stand-in podman link is made");
    let evidence: String = materialize_root(
        input["evidenceDirectory"]
            .as_str()
            .expect("evidenceDirectory is a string"),
        root,
    );
    fs::create_dir_all(evidence.as_str()).expect("evidence directory exists");
    let manifest_path: String = Path::new(evidence.as_str())
        .join("manifest.json")
        .to_string_lossy()
        .into_owned();
    let suite_id: String = string_at(input, "suiteId");
    let clippy_id: String = string_at(input, "clippyId");
    let scenario_text: String =
        serde_json::to_string(&input["scenario"]).expect("scenario serializes as JSON");
    let mut environment: BTreeMap<String, String> = BTreeMap::new();
    insert_environment(&mut environment, "PATH", bin_dir.to_string_lossy().as_ref());
    insert_environment(
        &mut environment,
        "HOME",
        home_dir.to_string_lossy().as_ref(),
    );
    insert_environment(
        &mut environment,
        "XDG_RUNTIME_DIR",
        run_dir.to_string_lossy().as_ref(),
    );
    insert_environment(
        &mut environment,
        "CONTAINER_LIMIT_DISK_WEIGHT",
        DISK_WEIGHT_OFF,
    );
    insert_environment(
        &mut environment,
        "LIVE_PAIR_LOG",
        log_path.to_string_lossy().as_ref(),
    );
    insert_environment(
        &mut environment,
        "LIVE_PAIR_SEQ",
        seq_dir.to_string_lossy().as_ref(),
    );
    insert_environment(
        &mut environment,
        "LIVE_PAIR_MANIFEST",
        manifest_path.as_str(),
    );
    insert_environment(&mut environment, "LIVE_PAIR_SUITE_ID", suite_id.as_str());
    insert_environment(&mut environment, "LIVE_PAIR_CLIPPY_ID", clippy_id.as_str());
    insert_environment(
        &mut environment,
        "LIVE_PAIR_SCENARIO",
        scenario_text.as_str(),
    );

    let toolchain_value = &input["toolchain"];
    let toolchain = ClippyToolchain {
        toolchain: string_at(toolchain_value, "toolchain"),
        sysroot: string_at(toolchain_value, "sysroot"),
    };
    let image: String = string_at(input, "image");
    let filter_owned: Option<String> = input["filter"].as_str().map(str::to_string);
    let limits: GateLimits = limits_from_input(input);
    let shared: Vec<String> = strings_at(&input["shared"]);
    let disk_environment: BTreeMap<String, String> =
        BTreeMap::from([(DISK_WEIGHT_SWITCH.to_string(), DISK_WEIGHT_OFF.to_string())]);
    let mut disk_options: DiskWeightOptions<'_> = disabled_disk_weight_options(&disk_environment);
    let bounds = bounds_from_input(shared.as_slice(), &limits);
    let naming = GateLivePairNaming;
    let run: GateChildRunContainers = child_run_containers_of(evidence.as_str(), &naming);
    let manifest_run = manifest_run_containers_of(evidence.as_str());
    let manifest_fields_value = &input["manifestFields"];
    let manifest = gate_run_manifest_of(GateRunManifestFields {
        evidence_directory: evidence.clone(),
        base: string_at(manifest_fields_value, "base"),
        base_tag: string_at(manifest_fields_value, "baseTag"),
        cachyos_image: string_at(manifest_fields_value, "cachyosImage"),
        cachyos_image_id: string_at(manifest_fields_value, "cachyosImageId"),
        image: image.clone(),
        fixture_root: GateFixtureRoot {
            path: gate_fixture_root(),
            mount: gate_fixture_root_mount_options(),
        },
        limits: bounds.suite.clone(),
        clippy_limits: bounds.clippy.clone(),
        run: manifest_run,
        user: string_at(manifest_fields_value, "user"),
    });
    manifest
        .write_manifest()
        .expect("initial manifest is written");
    let mut options = GateChecksOptions::default();
    if let Some(deadline) = input.get("deadlineMilliseconds").and_then(Value::as_u64) {
        options.deadline_milliseconds = deadline;
    }
    if let Some(grace) = input.get("stopGraceMilliseconds").and_then(Value::as_u64) {
        options.stop_grace_milliseconds = grace;
    }
    let memory = InertMemoryMeter;
    let inputs = GateLivePairInputs {
        image: image.as_str(),
        toolchain: &toolchain,
        filter: filter_owned.as_deref(),
        limits: &limits,
        shared: shared.as_slice(),
        run: &run,
        manifest: &manifest,
        environment: Some(&environment),
        naming: &naming,
        memory: &memory,
    };
    let mut printed: Vec<String> = Vec::new();
    let mut print = |line: &str| {
        printed.push(line.to_string());
    };
    let started: Instant = Instant::now();
    let answer = run_gate_live_pair(&inputs, &mut disk_options, options, &mut print).await;
    let elapsed: Duration = started.elapsed();
    drop(print);
    manifest
        .write_manifest()
        .expect("final manifest is written");
    let mut actual = Map::new();
    match answer {
        Ok(()) => {
            actual.insert("caught".to_string(), Value::Bool(false));
        }
        Err(error) => {
            actual.insert("caught".to_string(), Value::Bool(true));
            actual.insert("error".to_string(), error_value(&error, root));
        }
    }
    actual.insert(
        "printed".to_string(),
        printed_value(printed.as_slice(), root),
    );
    actual.insert(
        "calls".to_string(),
        recorded_calls(log_path.as_path(), root),
    );
    let manifest_text: String =
        fs::read_to_string(manifest_path.as_str()).expect("final manifest is readable");
    actual.insert(
        "manifestText".to_string(),
        Value::String(normalize_root(manifest_text.as_str(), root)),
    );
    actual.insert("runRecords".to_string(), run_records_value(&run, root));
    return ReplayOutput {
        actual: Value::Object(actual),
        elapsed,
    };
}
