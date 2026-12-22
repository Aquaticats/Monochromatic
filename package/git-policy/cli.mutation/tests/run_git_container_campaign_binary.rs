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
    let cases = fixture["cases"].as_array().expect("fixture cases are an array");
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
