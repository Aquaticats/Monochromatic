//! Executable and production effects checks for the Git container campaign.
//!
//! What:
//!  Refuses an invalid option with a closed fake `PATH` before any campaign starts and checks production effects names.
//! Why:
//!  The executable keeps clap command ownership while the shared parser keeps its rejection sentences.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node bin/mutate-native-container.ts --memory many
//! ```

use monochromatic_empty_home as _;

/// Production effects and compiled planted identity.
use git_policy_cli_mutation::planted_guards_controls::planted_controls;
use git_policy_cli_mutation::planted_proof_identity::running_planted_harness_id;
use git_policy_cli_mutation::run_git_container_campaign_effects::{
    GitContainerCampaignEffects,
    NativeGitContainerCampaignEffects,
};
/// Import the JSON value type.
use serde_json::Value;
/// Import filesystem and process calls.
use std::fs;
use std::path::PathBuf;
use std::process::Command;

/// Load the captured workflow fixture.
fn load_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/run-git-container-campaign/workflow.json"
    ))
    .expect("the workflow fixture is JSON");
}

/// Read a required text field from a fixture object.
fn text<'text>(
    object: &'text Value,
    key: &str,
) -> &'text str {
    return object
        .get(key)
        .and_then(Value::as_str)
        .expect("fixture text field exists");
}

/// Replay the captured invalid memory refusal through the real executable.
#[test]
fn run_git_container_campaign_binary_refuses_invalid_memory_with_closed_fake_path() {
    let fixture = load_fixture();
    let cases = fixture["cases"]
        .as_array()
        .expect("fixture cases are an array");
    let case = cases
        .iter()
        .find(|entry| return text(entry, "id") == "invalid memory refuses")
        .expect("invalid memory case exists");
    let expected = &case["expected"]["error"];
    let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("run-git-container-campaign-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("binary test scratch exists");
    let folder = tempfile::Builder::new()
        .prefix("run-git-container-campaign-binary-")
        .tempdir_in(base.as_path())
        .expect("binary case folder is created");
    let fake_bin: PathBuf = folder.path().join("empty-bin");
    fs::create_dir_all(fake_bin.as_path()).expect("fake PATH folder is created");
    let home: PathBuf = folder.path().join("home");
    fs::create_dir_all(home.as_path()).expect("isolated home is created");
    let runtime: PathBuf = folder.path().join("runtime");
    fs::create_dir_all(runtime.as_path()).expect("isolated runtime is created");
    let output = Command::new(env!("CARGO_BIN_EXE_run_git_container_campaign"))
        .arg("--memory")
        .arg("many")
        .current_dir(folder.path())
        .env_clear()
        .env("PATH", fake_bin.as_path())
        .env("HOME", home.as_path())
        .env("XDG_RUNTIME_DIR", runtime.as_path())
        .output()
        .expect("the campaign executable runs");
    assert!(!output.status.success(), "invalid memory must fail");
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    let expected_line: String = format!(
        "{}: {}\n",
        text(expected, "name"),
        text(expected, "message")
    );
    assert_eq!(stderr, expected_line);
}

/// Check that production effects bind the compiled harness identity and planted control table.
#[test]
fn run_git_container_campaign_native_effects_use_the_compiled_harness_and_controls() {
    let effects = NativeGitContainerCampaignEffects;
    assert_eq!(effects.harness(), running_planted_harness_id());
    assert_eq!(effects.controls(), planted_controls());
}

/// Environment variable selecting the production-effects unit inspection probe.
const UNIT_INSPECTION_PROBE: &str = "GIT_CAMPAIGN_UNIT_INSPECTION_PROBE";
/// Marker the child prints only after its selected probe ran.
const UNIT_INSPECTION_PROBE_MARKER: &str = "GIT CAMPAIGN UNIT INSPECTION PROBE RAN";

/// Write one executable stand-in named systemctl under a disposable bin folder.
fn install_probe_systemctl(
    bin_directory: &std::path::Path,
    script: &str,
) {
    use std::os::unix::fs::PermissionsExt;
    fs::create_dir_all(bin_directory).expect("probe bin directory is made");
    let script_path = bin_directory.join("systemctl");
    fs::write(&script_path, script).expect("probe systemctl is written");
    let mut permissions = fs::metadata(&script_path)
        .expect("probe systemctl metadata reads")
        .permissions();
    permissions.set_mode(0o755);
    fs::set_permissions(&script_path, permissions).expect("probe systemctl is executable");
}

/// Make one disposable scratch folder under the package target directory.
fn probe_folder(prefix: &str) -> tempfile::TempDir {
    let base: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("run-git-container-campaign-fixture-tests");
    fs::create_dir_all(base.as_path()).expect("probe scratch base exists");
    return tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(base.as_path())
        .expect("probe folder is created");
}

/// Run one selected child probe with only the given directory on `PATH`.
fn run_inspection_probe(
    root: &std::path::Path,
    fake_bin: &std::path::Path,
    scenario: &str,
) -> std::process::Output {
    return Command::new(std::env::current_exe().expect("test executable path reads"))
        .args([
            "--exact",
            "native_effects_inspect_unit_child_probe",
            "--nocapture",
        ])
        .current_dir(root)
        .env_clear()
        .env("PATH", fake_bin)
        .env("HOME", root)
        // What:
        //  `MONOCHROMATIC_REAL_HOME` tells `monochromatic_empty_home` this child was handed its home on purpose.
        // Why:
        //  the child starts with a cleared environment,
        //  so the harness would otherwise replace its stand-in home with an empty one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // // process.env.MONOCHROMATIC_REAL_HOME = root;
        // ```
        .env("MONOCHROMATIC_REAL_HOME", root)
        .env("XDG_RUNTIME_DIR", root.join("runtime"))
        .env(UNIT_INSPECTION_PROBE, scenario)
        .output()
        .expect("unit inspection probe exists");
}

/// Child body that asks the production effects about one unit in the sealed `PATH`.
#[test]
fn native_effects_inspect_unit_child_probe() {
    let Ok(scenario) = std::env::var(UNIT_INSPECTION_PROBE) else {
        return;
    };
    let effects = NativeGitContainerCampaignEffects;
    match scenario.as_str() {
        "missing" => {
            let error = effects
                .inspect_unit("probe-unit")
                .expect_err("a missing systemctl is refused");
            assert_eq!(error.name(), "Error");
            assert_eq!(error.code(), Some("ENOENT"));
            assert!(
                error
                    .message()
                    .contains("could not inspect user unit probe-unit"),
                "error names the unit: {}",
                error.message()
            );
            assert!(
                error.message().contains("spawn systemctl ENOENT"),
                "error names the failed start: {}",
                error.message()
            );
        }
        "absent" => {
            let state = effects
                .inspect_unit("probe-unit")
                .expect("a successful empty answer is the absent unit");
            assert_eq!(state.state, "");
            assert_eq!(state.invocation, "");
        }
        "active" => {
            let state = effects
                .inspect_unit("probe-unit")
                .expect("an active unit is read");
            assert_eq!(state.state, "active");
            assert_eq!(state.invocation, "inv-123");
        }
        "failed" => {
            let error = effects
                .inspect_unit("probe-unit")
                .expect_err("a failed systemctl is refused");
            assert_eq!(error.name(), "Error");
            assert_eq!(error.code(), None);
            assert!(
                error.message().contains("systemctl show failed"),
                "error names the failed execution: {}",
                error.message()
            );
            assert_eq!(
                error
                    .message()
                    .matches("distinct-systemctl-refusal")
                    .count(),
                1,
                "the child's stderr is shown once: {}",
                error.message()
            );
        }
        other => panic!("unknown unit inspection probe scenario {other}"),
    }
    eprintln!("{UNIT_INSPECTION_PROBE_MARKER}: {scenario}");
}

/// Assert that one selected child probe ran the expected scenario and passed.
fn assert_probe_ran(
    root: &std::path::Path,
    fake_bin: &std::path::Path,
    scenario: &str,
) {
    let output = run_inspection_probe(root, fake_bin, scenario);
    let stdout: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
    assert!(
        output.status.success(),
        "scenario {scenario} failed: {stdout}\n{stderr}"
    );
    assert!(
        stdout.contains("1 passed"),
        "scenario {scenario} ran one passing test: {stdout}"
    );
    assert!(
        stderr.contains(&format!("{UNIT_INSPECTION_PROBE_MARKER}: {scenario}")),
        "scenario {scenario} printed its marker: {stderr}"
    );
}

/// Production effects report a missing systemctl as an actionable error,
/// not a panic.
#[test]
fn native_effects_inspect_unit_refuses_missing_systemctl_in_sealed_path() {
    let folder = probe_folder("inspect-missing-");
    let fake_bin = folder.path().join("empty-bin");
    fs::create_dir_all(fake_bin.as_path()).expect("empty fake bin directory is made");
    assert_probe_ran(folder.path(), fake_bin.as_path(), "missing");
}

/// Production effects read absent and active identity from stdout and ignore stderr on success.
#[test]
fn native_effects_inspect_unit_reads_absent_and_active_identity() {
    let absent = probe_folder("inspect-absent-");
    let absent_bin = absent.path().join("fake-bin");
    install_probe_systemctl(
        absent_bin.as_path(),
        "#!/bin/sh\nprintf 'ActiveState=\\nInvocationID=\\n'\nprintf 'warning on stderr\\n' >&2\n",
    );
    assert_probe_ran(absent.path(), absent_bin.as_path(), "absent");
    let active = probe_folder("inspect-active-");
    let active_bin = active.path().join("fake-bin");
    install_probe_systemctl(
        active_bin.as_path(),
        "#!/bin/sh\nprintf 'ActiveState=active\\nInvocationID=inv-123\\n'\nprintf 'warning on stderr\\n' >&2\n",
    );
    assert_probe_ran(active.path(), active_bin.as_path(), "active");
}

/// Production effects refuse a failed systemctl with its stderr once and never as an absent unit.
#[test]
fn native_effects_inspect_unit_reports_failed_execution_with_stderr_once() {
    let folder = probe_folder("inspect-failed-");
    let fake_bin = folder.path().join("fake-bin");
    install_probe_systemctl(
        fake_bin.as_path(),
        "#!/bin/sh\nprintf 'ActiveState=active\\nInvocationID=inv-123\\n'\nprintf 'distinct-systemctl-refusal\\n' >&2\nexit 1\n",
    );
    assert_probe_ran(folder.path(), fake_bin.as_path(), "failed");
}
