//! What:
//!  Captured reference and pure binding tests for the guest cancel-and-settle driver.
//! Why:
//!  The corpus fixes TypeScript behavior before the Rust port,
//!  and the pure tests check injected defaults,
//!  environment defaults,
//!  CHECK_HOME and provider record resolution.

use monochromatic_empty_home as _;

#[path = "check_guest_cancel_and_settle_parts/check_guest_cancel_and_settle_support.rs"]
mod support;

#[path = "check_guest_cancel_and_settle_parts/check_guest_cancel_and_settle_case_files.rs"]
mod case_files;

#[path = "check_guest_cancel_and_settle_parts/check_guest_cancel_and_settle_case_runner.rs"]
mod case_runner;

#[path = "check_guest_cancel_and_settle_parts/check_guest_cancel_and_settle_recording_reporter.rs"]
mod recording_reporter;

#[path = "check_guest_cancel_and_settle_parts/check_guest_cancel_and_settle_cli_fixture.rs"]
mod cli_fixture;

#[path = "check_guest_cancel_and_settle_parts/check_guest_cancel_and_settle_cli_tests.rs"]
mod cli_tests;

use git_policy_cli_e2e::check_guest_cancel_and_settle::{
    DriverEnvironment,
    ProcessEnvironment,
    driver_options_from_command,
    guest_recipe_driver_path,
    package_root_from_manifest,
    parse_driver_command,
    resolve_driver_invocation,
};
use git_policy_cli_e2e::guest_check_home::{
    THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE,
    guest_child_environment,
};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{
    Path,
    PathBuf,
};

#[test]
fn captured_reference_cases_match_the_rust_driver() {
    // Replay every committed TypeScript case through the reusable Rust driver.
    let scratch: tempfile::TempDir = support::disposable_scratch();
    let cases: Vec<Value> = support::fixture_cases();
    assert!(!cases.is_empty(), "fixture holds cases");
    for case in cases {
        // Compare the whole normalized result record with the fixture's expected value.
        let actual: Value = case_runner::run_captured_case(&case, scratch.path());
        assert_eq!(
            actual,
            case["expected"],
            "captured case {}",
            support::text_field(&case, "name")
        );
    }
}

#[test]
fn cli_help_text_and_defaults_match_the_captured_module_paths() {
    // Check pure path and option defaults for an injected package folder.
    let scratch: tempfile::TempDir = support::disposable_scratch();
    let package_root: PathBuf = scratch.path().join("repo/package");
    let argv: Vec<String> = vec![String::from("create")];
    let command = parse_driver_command(argv.as_slice()).expect("empty flags parse");
    let options = driver_options_from_command(&command, package_root.as_path());
    assert_eq!(options.step, "create");
    assert_eq!(options.name, "zfs-r2-grammar-commands");
    assert_eq!(
        PathBuf::from(options.log_dir.as_str()),
        package_root
            .join("git-policy/cli/target")
            .join("grammar-commands-guest-logs")
    );
    assert_eq!(
        guest_recipe_driver_path(package_root.as_path()),
        package_root.join("zfs/request-to-openzfs-kernel-device/e2e/run-fixture.ts")
    );
    // The real manifest resolves the same package folder shape.
    let real_package: PathBuf = package_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR")))
        .expect("manifest has a package ancestor");
    assert_eq!(
        real_package,
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(2)
            .expect("package ancestor")
            .to_path_buf()
    );
}

#[test]
fn check_home_child_environment_uses_disposable_folders() {
    // Prepare an inherited environment naming the account session places.
    let scratch: tempfile::TempDir = support::disposable_scratch();
    let check_home: PathBuf = scratch.path().join("check-home");
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    variables.insert(String::from("PATH"), String::from("/standin/bin"));
    variables.insert(String::from("HOME"), String::from("/real/home"));
    variables.insert(
        String::from("DBUS_SESSION_BUS_ADDRESS"),
        String::from("unix:path=/real/bus"),
    );
    variables.insert(
        String::from("XDG_RUNTIME_DIR"),
        String::from("/real/runtime"),
    );
    variables.insert(String::from("MVM_BACKEND"), String::from("libvirt"));
    variables.insert(
        String::from(THE_HOME_A_CHECK_GIVES_ITS_CHILDREN_VARIABLE),
        check_home.to_string_lossy().into_owned(),
    );
    let child: Vec<(String, String)> = guest_child_environment(&variables)
        .expect("check environment resolves")
        .expect("a named check home returns child variables");
    let child_map: BTreeMap<String, String> = child.into_iter().collect();
    assert_eq!(
        child_map.get("PATH").map(String::as_str),
        Some("/standin/bin")
    );
    assert_eq!(
        child_map.get("MVM_BACKEND").map(String::as_str),
        Some("libvirt")
    );
    assert!(!child_map.contains_key("DBUS_SESSION_BUS_ADDRESS"));
    let expected_home: PathBuf = check_home.join("home");
    let expected_runtime: PathBuf = check_home.join("runtime");
    assert_eq!(
        child_map.get("HOME"),
        Some(&expected_home.to_string_lossy().into_owned())
    );
    assert_eq!(
        child_map.get("XDG_RUNTIME_DIR"),
        Some(&expected_runtime.to_string_lossy().into_owned())
    );
    for folder in ["home", "runtime", "tmp", "cache", "config", "data", "state"] {
        assert!(check_home.join(folder).is_dir(), "check folder {folder}");
    }
    assert_eq!(
        fs::metadata(expected_runtime.as_path())
            .expect("runtime metadata")
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    // Without CHECK_HOME the child keeps the inherited environment unchanged.
    let mut plain_variables: BTreeMap<String, String> = BTreeMap::new();
    plain_variables.insert(String::from("HOME"), String::from("/real/home"));
    assert_eq!(
        guest_child_environment(&plain_variables).expect("plain environment resolves"),
        None
    );
}

#[test]
fn cli_resolves_options_and_backend_from_injected_environment() {
    // Check the pure resolution path for defaults, explicit flags and provider records.
    let scratch: tempfile::TempDir = support::disposable_scratch();
    let package_root: PathBuf = scratch.path().join("repo/package");
    let argv: Vec<String> = vec![
        String::from("all"),
        String::from("--backend"),
        String::from("beam"),
        String::from("--name"),
        String::from("guest-x"),
    ];
    let command = parse_driver_command(argv.as_slice()).expect("argv parses");
    let mut variables: BTreeMap<String, String> = BTreeMap::new();
    variables.insert(String::from("MVM_BACKEND"), String::from("ovh"));
    variables.insert(
        String::from("HOME"),
        scratch.path().join("home").to_string_lossy().into_owned(),
    );
    let environment: DriverEnvironment =
        DriverEnvironment::from_process_environment(&ProcessEnvironment {
            variables,
        });
    let invocation = resolve_driver_invocation(&command, package_root.as_path(), &environment)
        .expect("invocation resolves");
    assert_eq!(invocation.options.step, "all");
    assert_eq!(invocation.options.name, "guest-x");
    assert_eq!(
        invocation.options.log_dir,
        package_root
            .join("git-policy/cli/target/grammar-commands-guest-logs")
            .to_string_lossy()
            .into_owned()
    );
    assert!(!invocation.options.keep_guest);
    assert_eq!(
        git_policy_cli_container_tests::guest_options_backend::kind_word(invocation.backend.kind),
        "beam"
    );
    assert_eq!(
        invocation.backend_words.mvm_argument_words,
        vec!["--backend", "beam"]
    );
    assert_eq!(
        invocation.backend_words.hostname_of("guest-x"),
        "mvm-guest-x"
    );
    // Unknown backend environment value returns the plain Error class and exact sentence.
    let bad_environment: DriverEnvironment = DriverEnvironment {
        backend_env_word: Some(String::from("hetzner")),
        provider_records_override: None,
        home: scratch.path().to_path_buf(),
    };
    let bad_argv: Vec<String> = vec![String::from("create")];
    let bad_command = parse_driver_command(bad_argv.as_slice()).expect("argv parses");
    let failure = resolve_driver_invocation(&bad_command, package_root.as_path(), &bad_environment)
        .expect_err("unknown backend refuses");
    assert_eq!(failure.name(), "Error");
    assert!(failure.message().starts_with("unknown backend 'hetzner':"));
    // A local virtual provider record named libvirt answers the bare guest name.
    let records: PathBuf = scratch.path().join("records");
    fs::create_dir_all(records.as_path()).expect("records folder is created");
    fs::write(records.join("guest-v.json"), "{\"provider\":\"libvirt\"}\n")
        .expect("provider record is written");
    let virtual_argv: Vec<String> = vec![
        String::from("create"),
        String::from("--backend"),
        String::from("auto"),
        String::from("--name"),
        String::from("guest-v"),
    ];
    let virtual_command = parse_driver_command(virtual_argv.as_slice()).expect("argv parses");
    let virtual_environment: DriverEnvironment = DriverEnvironment {
        backend_env_word: None,
        provider_records_override: Some(records.to_string_lossy().into_owned()),
        home: scratch.path().to_path_buf(),
    };
    let virtual_invocation = resolve_driver_invocation(
        &virtual_command,
        package_root.as_path(),
        &virtual_environment,
    )
    .expect("virtual invocation resolves");
    assert_eq!(
        virtual_invocation.backend_words.hostname_of("guest-v"),
        "guest-v"
    );
}
