//! Build-context,
//! stub,
//! vendor and test-image tests for the rented gate images.

use crate::support::ScriptedRunner;
use crate::support::context_write_outcomes;
use crate::support::make_repository_root;
use crate::support::outcome;
use crate::support::temp_dir;
use git_policy_cli_container_tests::container_image_containerfile::TestContainerfileInput;
use git_policy_cli_container_tests::container_image_containerfile::test_containerfile;
use git_policy_cli_container_tests::container_image_gate_limits::GATE_BUILD_MEMORY;
use git_policy_cli_container_tests::crates_read_from_the_manifests::wrapper_crates_of;
use git_policy_cli_container_tests::remote_prepare_gate_images::{
    BuiltImage,
    build_the_test_image_with,
    write_the_build_context_from,
};
use git_policy_cli_container_tests::remote_prepare_gate_images_stubs::write_dependency_stubs_with;
use git_policy_cli_container_tests::remote_prepare_gate_images_vendor::vendor_locked_dependencies_with;
use git_policy_cli_container_tests::remote_verdict_program_bounds::rented_machine_processor_count;
use monochromatic_mutation_test_cli_cargo_mutants::container_options_constants::CPU_PERIOD_MICROSECONDS;
use serde_json::Value;
use std::fs;
use std::path::PathBuf;
use tempfile::TempDir;

#[test]
fn write_the_build_context_writes_files_with_a_fake_cargo_backend() {
    let root: TempDir = temp_dir("context-root-");
    make_repository_root(root.path());
    let context: TempDir = temp_dir("context-out-");
    let crates: Vec<String> = wrapper_crates_of(&root.path().join("package"));
    let mut runner =
        ScriptedRunner::new(context_write_outcomes(context.path(), crates.as_slice(), 0));
    write_the_build_context_from(
        &mut runner,
        root.path(),
        context.path(),
        "base-id",
        4,
        "monochromatic-git-policy-cli.config.jsonc",
    )
    .expect("context writes");
    let expected_containerfile: String = test_containerfile(&TestContainerfileInput {
        base: "base-id",
        jobs: 4,
        settings_file: "monochromatic-git-policy-cli.config.jsonc",
        path_crates: &crates[1..],
    });
    assert_eq!(
        fs::read_to_string(context.path().join("Containerfile")).expect("containerfile"),
        expected_containerfile
    );
    assert!(context.path().join("clippy.toml").exists());
    assert!(
        context
            .path()
            .join("monochromatic-git-policy-cli.config.jsonc")
            .exists()
    );
    assert!(
        context
            .path()
            .join("image-root/doc/planning/cli-git-source-layout-groups.json")
            .exists()
    );
    assert!(
        context
            .path()
            .join("image-root/package/git-policy/cli/Cargo.toml")
            .exists()
    );
    let config_text: String =
        fs::read_to_string(context.path().join("image-root/.cargo/config.toml"))
            .expect("vendor config");
    assert!(config_text.contains("directory = \"/work/vendor\""));
    assert_eq!(runner.requests.len(), crates.len() + 1);
}

#[test]
fn dependency_stubs_write_targets_and_refuse_unknown_or_outside_targets() {
    let root: TempDir = temp_dir("stubs-");
    let crate_dir: PathBuf = root.path().join("package/demo");
    fs::create_dir_all(crate_dir.join("src")).expect("src");
    fs::write(crate_dir.join("Cargo.toml"), "[package]\nname=\"demo\"\n").expect("manifest");
    fs::write(crate_dir.join("Cargo.lock"), "version = 3\n").expect("lock");
    let metadata_text: String = serde_json::to_string(&serde_json::from_str::<Value>(
        r#"{"packages":[{"targets":[{"kind":["lib"],"src_path":"/SRC/src/lib.rs"},{"kind":["bin"],"src_path":"/SRC/src/main.rs"},{"kind":["example"],"src_path":"/SRC/examples/demo.rs"},{"kind":["custom-build"],"src_path":"/SRC/build.rs"},{"kind":["test"],"src_path":"/SRC/tests/t.rs"}]}]}"#,
    ).expect("metadata JSON")).expect("metadata text");
    let source_prefix: String = format!("/{}", crate_dir.to_string_lossy().trim_start_matches('/'));
    let metadata_json: String = metadata_text.replace("/SRC", source_prefix.as_str());
    let mut runner = ScriptedRunner::from_triples(vec![(0, metadata_json.as_str(), "")]);
    write_dependency_stubs_with(&mut runner, root.path(), &[String::from("demo")])
        .expect("stubs write");
    let stub_dir: PathBuf = root.path().join("image-root/package/demo");
    assert_eq!(
        fs::read_to_string(stub_dir.join("src/lib.rs")).expect("lib stub"),
        ""
    );
    assert_eq!(
        fs::read_to_string(stub_dir.join("src/main.rs")).expect("bin stub"),
        "fn main() {}\n"
    );
    assert_eq!(
        fs::read_to_string(stub_dir.join("examples/demo.rs")).expect("example stub"),
        "fn main() {}\n"
    );
    assert_eq!(
        fs::read_to_string(stub_dir.join("build.rs")).expect("build stub"),
        "fn main() {}\n"
    );
    assert_eq!(
        fs::read_to_string(stub_dir.join("tests/t.rs")).expect("test stub"),
        ""
    );
    assert!(stub_dir.join("Cargo.toml").exists());
    assert!(stub_dir.join("Cargo.lock").exists());

    let unknown_json: String = metadata_json.replace("\"lib\"", "\"weird\"");
    let mut unknown_runner = ScriptedRunner::from_triples(vec![(0, unknown_json.as_str(), "")]);
    let unknown =
        write_dependency_stubs_with(&mut unknown_runner, root.path(), &[String::from("demo")])
            .expect_err("unknown kind refuses");
    assert!(
        unknown
            .message()
            .contains("has kinds weird, none with a stand-in.")
    );

    let outside_json: String = metadata_json.replace(
        format!("{source_prefix}/src/lib.rs").as_str(),
        "/outside/lib.rs",
    );
    let mut outside_runner = ScriptedRunner::from_triples(vec![(0, outside_json.as_str(), "")]);
    let outside =
        write_dependency_stubs_with(&mut outside_runner, root.path(), &[String::from("demo")])
            .expect_err("outside target refuses");
    assert!(outside.message().contains("lies outside the crate."));
}

#[test]
fn vendor_refuses_a_mapping_without_the_image_directory() {
    let context: TempDir = temp_dir("vendor-bad-");
    fs::create_dir_all(context.path().join("package/git-policy/cli")).expect("crate folder");
    let mut runner =
        ScriptedRunner::from_triples(vec![(0, "directory = \"/somewhere/else\"\n", "")]);
    let refusal = vendor_locked_dependencies_with(
        &mut runner,
        context.path(),
        "package/git-policy/cli/Cargo.toml",
        "vendor",
        "cargo-config",
    )
    .expect_err("wrong mapping refuses");
    assert_eq!(
        refusal.message(),
        "Cargo vendor did not provide the expected offline source mapping."
    );
    assert!(!context.path().join("cargo-config/config.toml").exists());
}

#[test]
fn build_the_test_image_builds_or_fails_and_checks_the_image_id() {
    let root: TempDir = temp_dir("build-root-");
    make_repository_root(root.path());
    let context: TempDir = temp_dir("build-context-");
    let crates: Vec<String> = wrapper_crates_of(&root.path().join("package"));
    let mut outcomes: Vec<
        git_policy_cli_container_tests::remote_prepare_gate_command::GateCommandOutcome,
    > = context_write_outcomes(context.path(), crates.as_slice(), 0);
    outcomes.push(outcome(0, " sha256:image-id \n", ""));
    let mut runner = ScriptedRunner::new(outcomes);
    let mut lines: Vec<String> = Vec::new();
    let built: BuiltImage = build_the_test_image_with(
        &mut runner,
        root.path(),
        "base-id",
        context.path(),
        "localhost/test:tag",
        root.path(),
        |line: &str| {
            lines.push(line.to_owned());
        },
    )
    .expect("image builds");
    assert_eq!(
        built,
        BuiltImage::Built {
            image: String::from("sha256:image-id")
        }
    );
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("stage compile: "));
    let build_request = runner
        .requests
        .get(crates.len() + 1)
        .expect("build request");
    assert_eq!(build_request.program, "podman");
    assert_eq!(build_request.args[0], "build");
    assert!(build_request.args.contains(&String::from("--network=none")));
    assert!(
        build_request
            .args
            .contains(&String::from("--http-proxy=false"))
    );
    assert!(build_request.args.contains(&String::from("--pull=never")));
    assert!(
        build_request
            .args
            .contains(&format!("--memory={GATE_BUILD_MEMORY}"))
    );
    assert!(
        build_request
            .args
            .contains(&format!("--cpu-period={CPU_PERIOD_MICROSECONDS}"))
    );
    let expected_quota: u64 = u64::from(rented_machine_processor_count()) * CPU_PERIOD_MICROSECONDS;
    assert!(
        build_request
            .args
            .contains(&format!("--cpu-quota={expected_quota}"))
    );
    assert!(
        build_request
            .args
            .contains(&String::from("localhost/test:tag"))
    );
    assert_eq!(build_request.deadline_milliseconds, 7_200_000);
    assert!(
        build_request
            .environment_additions
            .contains(&(String::from("TMPDIR"), String::from("/dev/shm")))
    );
    assert_eq!(runner.requests.last().expect("inspect").args[0], "image");

    let context_failed: TempDir = temp_dir("build-failed-");
    let mut failed_outcomes = context_write_outcomes(context_failed.path(), crates.as_slice(), 1);
    let mut failed_runner = ScriptedRunner::new(std::mem::take(&mut failed_outcomes));
    let mut failed_lines: Vec<String> = Vec::new();
    let failed: BuiltImage = build_the_test_image_with(
        &mut failed_runner,
        root.path(),
        "base-id",
        context_failed.path(),
        "localhost/test:tag",
        root.path(),
        |line: &str| {
            failed_lines.push(line.to_owned());
        },
    )
    .expect("failed build returns failed");
    assert!(matches!(failed, BuiltImage::Failed { .. }));
    assert_eq!(failed_runner.requests.len(), crates.len() + 2);
    assert!(failed_lines[0].ends_with(" s, status 1"));

    let context_empty: TempDir = temp_dir("build-empty-");
    let mut empty_outcomes = context_write_outcomes(context_empty.path(), crates.as_slice(), 0);
    empty_outcomes.push(outcome(0, " \n", ""));
    let mut empty_runner = ScriptedRunner::new(empty_outcomes);
    let empty = build_the_test_image_with(
        &mut empty_runner,
        root.path(),
        "base-id",
        context_empty.path(),
        "localhost/test:tag",
        root.path(),
        |_line: &str| {},
    )
    .expect_err("empty image id refuses");
    assert_eq!(
        empty.message(),
        "the build of localhost/test:tag finished but the machine holds no such image"
    );
}
