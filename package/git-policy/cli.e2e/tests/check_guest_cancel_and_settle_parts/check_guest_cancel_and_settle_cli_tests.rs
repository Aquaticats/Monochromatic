//! What:
//!  Caller tests for the real guest cancel-and-settle executable.
//! Why:
//!  They exercise clap parsing,
//!  the shared supervisor's visible step,
//!  exit statuses,
//!  exact refusal lines,
//!  CHECK_HOME folders and the absence of commands after validation refusals.
use crate::cli_fixture::CliFixture;
use crate::support::object_of;
use git_policy_cli_e2e::check_guest_cancel_and_settle::{
    guest_recipe_driver_path,
    package_root_from_manifest,
};
use git_policy_cli_e2e::guest_check_home::THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE;
use serde_json::Value;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Output;

/// The exact missing-backend refusal sentence.
pub fn missing_backend_message() -> String {
    // Build the shared backend refusal sentence with the five kinds.
    return String::from(
        "no backend named: a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those",
    );
}

#[test]
fn cli_visible_create_runs_through_the_shared_supervisor() {
    // Prepare one node recipe answer with output on both streams.
    let fixture: CliFixture = CliFixture::new();
    fixture.write_answers(object_of(vec![
        (
            "node",
            Value::Array(vec![object_of(vec![
                ("status", Value::from(0)),
                ("stdout", Value::String(String::from("recipe create\n"))),
                ("stderr", Value::String(String::from("recipe stderr\n"))),
            ])]),
        ),
        ("tar", Value::Array(Vec::new())),
        ("mvm", Value::Array(Vec::new())),
    ]));
    let log_dir: PathBuf = fixture.log_dir();
    let args: Vec<String> = vec![
        String::from("create"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("--name"),
        String::from("guest-a"),
        String::from("--log-dir"),
        log_dir.to_string_lossy().into_owned(),
    ];
    let output: Output = fixture.run(args.as_slice(), &[]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        String::from_utf8_lossy(output.stdout.as_slice()),
        "recipe create\n"
    );
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        "recipe stderr\n"
    );
    let calls: Vec<Value> = fixture.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0]["program"], "node");
    let package_root: PathBuf = package_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("manifest package ancestor");
    let recipe: String = guest_recipe_driver_path(package_root.as_path())
        .to_string_lossy()
        .into_owned();
    assert_eq!(
        calls[0]["args"],
        Value::Array(vec![
            Value::String(recipe),
            Value::String(String::from("create")),
            Value::String(String::from("--backend")),
            Value::String(String::from("libvirt")),
            Value::String(String::from("--name")),
            Value::String(String::from("guest-a")),
            Value::String(String::from("--log-dir")),
            Value::String(log_dir.to_string_lossy().into_owned()),
            Value::String(String::from("--needs-vm")),
            Value::String(String::from("kernel-modules")),
        ])
    );
    assert_eq!(
        fs::metadata(log_dir.as_path())
            .expect("log folder metadata")
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
}

#[test]
fn cli_check_home_runs_with_disposable_child_folders() {
    // Run create with CHECK_HOME naming a disposable folder.
    let fixture: CliFixture = CliFixture::new();
    fixture.write_answers(object_of(vec![
        (
            "node",
            Value::Array(vec![object_of(vec![("status", Value::from(0))])]),
        ),
        ("tar", Value::Array(Vec::new())),
        ("mvm", Value::Array(Vec::new())),
    ]));
    let check_home: PathBuf = fixture.case_dir.join("check-home");
    let check_home_text: String = check_home.to_string_lossy().into_owned();
    let log_dir: PathBuf = fixture.log_dir();
    let args: Vec<String> = vec![
        String::from("create"),
        String::from("--backend"),
        String::from("libvirt"),
        String::from("--name"),
        String::from("guest-a"),
        String::from("--log-dir"),
        log_dir.to_string_lossy().into_owned(),
    ];
    let output: Output = fixture.run(
        args.as_slice(),
        &[(
            THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE,
            check_home_text.as_str(),
        )],
    );
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(fixture.calls().len(), 1);
    assert!(check_home.join("home").is_dir());
    assert_eq!(
        fs::metadata(check_home.join("runtime"))
            .expect("runtime metadata")
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
}

#[test]
fn cli_refuses_missing_and_unknown_backend_and_unknown_step() {
    // Missing backend refuses before creating the log folder.
    let fixture: CliFixture = CliFixture::new();
    let log_dir: PathBuf = fixture.log_dir();
    let args: Vec<String> = vec![
        String::from("create"),
        String::from("--name"),
        String::from("guest-a"),
        String::from("--log-dir"),
        log_dir.to_string_lossy().into_owned(),
    ];
    let output: Output = fixture.run(args.as_slice(), &[]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(output.stderr.as_slice()),
        format!("Error: {}\n", missing_backend_message())
    );
    assert!(!log_dir.exists());
    assert!(fixture.calls().is_empty());
    // Unknown backend from MVM_BACKEND refuses with the same class name.
    let unknown_env: Output = fixture.run(args.as_slice(), &[("MVM_BACKEND", "hetzner")]);
    assert_eq!(unknown_env.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(unknown_env.stderr.as_slice()),
        "Error: unknown backend 'hetzner': a guest driver drives libvirt, beam, ovh, gcloud, local-beam-gcloud, and MVM_BACKEND or --backend must name one of those\n"
    );
    assert!(!log_dir.exists());
    // Unknown step is checked after a valid backend and before log-folder creation.
    let unknown_step: Output = fixture.run(
        &[
            String::from("bogus"),
            String::from("--backend"),
            String::from("libvirt"),
            String::from("--log-dir"),
            log_dir.to_string_lossy().into_owned(),
        ],
        &[],
    );
    assert_eq!(unknown_step.status.code(), Some(1));
    assert_eq!(
        String::from_utf8_lossy(unknown_step.stderr.as_slice()),
        "GuestDriverError: unknown step 'bogus'; use create, prepare, run, destroy, all\n"
    );
    assert!(!log_dir.exists());
    assert!(fixture.calls().is_empty());
}

#[test]
fn cli_clap_rejects_malformed_arguments_with_usage_status() {
    // Each malformed command line exits 2 with clap's diagnostic and no stand-in call.
    let fixture: CliFixture = CliFixture::new();
    let cases: Vec<(Vec<&str>, &str)> = vec![
        (vec!["create", "--backend", "hetzner"], "hetzner"),
        (vec!["run", "--no-such-flag"], "no-such-flag"),
        (vec!["run", "--name"], "--name"),
        (vec!["run", "extra"], "extra"),
    ];
    for (words, needle) in cases {
        // Convert borrowed argument words into the owned array the runner reads.
        let args: Vec<String> = words
            .into_iter()
            .map(|word| return word.to_owned())
            .collect();
        let output: Output = fixture.run(args.as_slice(), &[]);
        assert_eq!(output.status.code(), Some(2), "args {args:?}");
        let stderr: String = String::from_utf8_lossy(output.stderr.as_slice()).into_owned();
        assert!(stderr.contains(needle), "stderr {stderr} names {needle}");
        assert!(fixture.calls().is_empty(), "no stand-in ran for {args:?}");
    }
}

#[test]
fn cli_rejects_unknown_backend_word_before_any_command() {
    // Ensure the unknown backend flag never reaches the stand-ins or log folder.
    let fixture: CliFixture = CliFixture::new();
    let log_dir: PathBuf = fixture.log_dir();
    let args: Vec<String> = vec![
        String::from("create"),
        String::from("--backend"),
        String::from("hetzner"),
        String::from("--log-dir"),
        log_dir.to_string_lossy().into_owned(),
    ];
    let output: Output = fixture.run(args.as_slice(), &[]);
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(output.stderr.as_slice()).contains("hetzner"));
    assert!(!log_dir.exists());
    assert!(fixture.calls().is_empty());
}
