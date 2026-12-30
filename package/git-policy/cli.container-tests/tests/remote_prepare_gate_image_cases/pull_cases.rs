//! Pull,
//! local-copy and derived-base tests for the rented gate images.

use crate::support::ScriptedRunner;
use crate::support::make_repository_root;
use crate::support::temp_dir;
use git_policy_cli_container_tests::container_image_base_image::TestBaseTagInput;
use git_policy_cli_container_tests::container_image_base_image::test_base_tag;
use git_policy_cli_container_tests::container_image_base_image_constants::GATE_REPOSITORY;
use git_policy_cli_container_tests::remote_prepare_gate_images::{
    PulledCachyos,
    ensure_test_base_with,
    ensure_the_base_with,
    pull_the_base_with,
};
use git_policy_cli_container_tests::remote_prepare_gate_images_bounds::gate_bounds_for_cpus;
use std::fs;
use tempfile::TempDir;

#[test]
fn pull_the_base_reads_resolver_pull_and_local_copy() {
    let root: TempDir = temp_dir("pull-");
    let mut warnings: Vec<u8> = Vec::new();
    let mut runner = ScriptedRunner::from_triples(vec![
        (0, "docker.io/cachyos/cachyos-v4:latest\n", ""),
        (0, "", ""),
        (0, "sha256:abc123\n", ""),
    ]);
    let pulled: PulledCachyos =
        pull_the_base_with(&mut runner, root.path(), &mut warnings).expect("pull succeeds");
    assert_eq!(pulled.cachyos_image, "docker.io/cachyos/cachyos-v4:latest");
    assert_eq!(pulled.cachyos_image_id, "abc123");
    assert!(warnings.is_empty());
    assert_eq!(runner.requests[0].program, "node");
    assert!(runner.requests[0].args[1] == "--image-name");
    assert_eq!(
        runner.requests[0].args[2],
        "git-policy-cli-native-test-base"
    );
    assert_eq!(
        runner.requests[1].args,
        vec![
            String::from("pull"),
            String::from("--quiet"),
            String::from("--policy=newer"),
            String::from("docker.io/cachyos/cachyos-v4:latest")
        ]
    );
    assert_eq!(runner.requests[2].program, "podman");

    let mut fallback_runner = ScriptedRunner::from_triples(vec![
        (0, "docker.io/cachyos/cachyos:latest\n", ""),
        (1, "", "registry down\n"),
        (0, "sha256:kept\n", ""),
    ]);
    let mut fallback_warnings: Vec<u8> = Vec::new();
    let fallback: PulledCachyos =
        pull_the_base_with(&mut fallback_runner, root.path(), &mut fallback_warnings)
            .expect("local copy falls back");
    assert_eq!(fallback.cachyos_image_id, "kept");
    let warning_text: String = String::from_utf8_lossy(fallback_warnings.as_slice()).into_owned();
    assert!(warning_text.contains("Pulling docker.io/cachyos/cachyos:latest failed (status 1); continuing with the copy the host holds"));
    assert!(warning_text.contains("registry down"));

    let mut missing_runner = ScriptedRunner::from_triples(vec![
        (0, "docker.io/cachyos/cachyos:latest\n", ""),
        (1, "", "registry down\n"),
        (1, "", ""),
    ]);
    let mut missing_warnings: Vec<u8> = Vec::new();
    let refusal = pull_the_base_with(&mut missing_runner, root.path(), &mut missing_warnings)
        .expect_err("missing local copy refuses");
    assert_eq!(refusal.name(), "NativeVerificationError");
    assert_eq!(
        refusal.message(),
        "Pulling docker.io/cachyos/cachyos:latest failed (status 1) and the host holds no copy. registry down\n"
    );

    let mut empty_runner = ScriptedRunner::from_triples(vec![(0, " \n", "")]);
    let mut empty_warnings: Vec<u8> = Vec::new();
    let empty_refusal = pull_the_base_with(&mut empty_runner, root.path(), &mut empty_warnings)
        .expect_err("empty resolver image refuses");
    assert_eq!(
        empty_refusal.message(),
        "The CachyOS image resolver printed no image."
    );
}

#[test]
fn ensure_test_base_reuses_or_builds_the_derived_base() {
    let root: TempDir = temp_dir("ensure-base-");
    make_repository_root(root.path());
    let source: PulledCachyos = PulledCachyos {
        cachyos_image: String::from("docker.io/cachyos/cachyos-v4:latest"),
        cachyos_image_id: String::from("pulled-id"),
    };
    let limits = gate_bounds_for_cpus(4).limits;
    let lock_text: String =
        fs::read_to_string(root.path().join("browserslist-data.lock.json")).expect("lock text");
    let download_text: String = fs::read_to_string(
        root.path()
            .join("package/git-policy/cli/native-test-base/browserslist-data-download.py"),
    )
    .expect("download text");
    let containerfile_text: String = fs::read_to_string(
        root.path()
            .join("package/git-policy/cli/native-test-base.Containerfile"),
    )
    .expect("containerfile text");
    let arguments_text: String = format!(
        "BROWSERSLIST_DATA_LOCK={lock_text}\nBROWSERSLIST_DATA_DOWNLOAD={download_text}\nRUST_TOOLCHAIN=nightly-2026-11-30"
    );
    let expected_tag: String = test_base_tag(&TestBaseTagInput {
        repository: GATE_REPOSITORY,
        cachyos_image_id: "pulled-id",
        containerfile_text: containerfile_text.as_str(),
        build_arguments_text: arguments_text.as_str(),
    });

    let mut existing_runner = ScriptedRunner::from_triples(vec![(0, "sha256:existing\n", "")]);
    let existing = ensure_test_base_with(
        &mut existing_runner,
        &limits,
        &source,
        root.path(),
        root.path(),
    )
    .expect("existing base");
    assert_eq!(existing.id, "existing");
    assert_eq!(existing.tag, expected_tag);
    assert!(!existing.built);
    assert_eq!(existing_runner.requests.len(), 1);

    let mut build_runner = ScriptedRunner::from_triples(vec![
        (1, "", ""),
        (0, "pacman\n/usr/local/bin/pacman\n", ""),
        (0, "", ""),
        (0, "sha256:new-id\n", ""),
    ]);
    let built = ensure_test_base_with(
        &mut build_runner,
        &limits,
        &source,
        root.path(),
        root.path(),
    )
    .expect("built base");
    assert_eq!(built.id, "new-id");
    assert!(built.built);
    assert_eq!(build_runner.requests.len(), 4);
    assert_eq!(build_runner.requests[1].program, "node");
    assert_eq!(
        build_runner.requests[1].args[0],
        root.path()
            .join("package/test-harness/core-matrix/src/bin/pacman-mirror-retry-wrapper.ts")
            .to_string_lossy()
            .into_owned()
    );
    assert_eq!(build_runner.requests[1].args[1], "--directory");
    let build_args: &Vec<String> = &build_runner.requests[2].args;
    assert_eq!(build_args[0], "build");
    assert_eq!(build_args[1], "--pull=never");
    assert!(build_args.contains(&String::from("--build-arg")));
    assert!(build_args.contains(&format!("CACHYOS_IMAGE={}", source.cachyos_image)));
    let volume_index: usize = build_args
        .iter()
        .position(|word| return word == "--volume")
        .expect("the build carries the wrapper mount");
    assert!(build_args[volume_index + 1].ends_with("/pacman:/usr/local/bin/pacman:ro"));
    assert!(
        volume_index
            < build_args
                .iter()
                .position(|word| return word == "--tag")
                .expect("tag")
    );
    assert!(
        build_args
            .windows(2)
            .any(|pair| return pair[0] == "--tag" && pair[1] == expected_tag)
    );
    assert!(
        build_runner.requests[2]
            .environment_additions
            .contains(&(String::from("TMPDIR"), String::from("/dev/shm")))
    );

    let mut no_image_runner = ScriptedRunner::from_triples(vec![
        (1, "", ""),
        (0, "pacman\n/usr/local/bin/pacman\n", ""),
        (0, "", ""),
        (1, "", ""),
    ]);
    let no_image = ensure_test_base_with(
        &mut no_image_runner,
        &limits,
        &source,
        root.path(),
        root.path(),
    )
    .expect_err("missing built image refuses");
    assert_eq!(
        no_image.message(),
        format!("The build of {expected_tag} finished but the host holds no such image.")
    );

    let bad_root: TempDir = temp_dir("bad-lock-");
    make_repository_root(bad_root.path());
    fs::write(bad_root.path().join("chromapm.lock.json"), "{}\n").expect("bad lock");
    let mut bad_runner = ScriptedRunner::from_triples(Vec::new());
    let bad = ensure_test_base_with(
        &mut bad_runner,
        &limits,
        &source,
        bad_root.path(),
        bad_root.path(),
    )
    .expect_err("bad lock refuses");
    assert!(bad.message().starts_with(
        "The gate's base image installs the Rust toolchain chromapm.lock.json records"
    ));
    assert!(bad_runner.requests.is_empty());
}

#[test]
fn ensure_the_base_records_the_stage_and_returns_the_id() {
    let root: TempDir = temp_dir("ensure-stage-");
    make_repository_root(root.path());
    let source: PulledCachyos = PulledCachyos {
        cachyos_image: String::from("docker.io/cachyos/cachyos:latest"),
        cachyos_image_id: String::from("pulled"),
    };
    let mut runner = ScriptedRunner::from_triples(vec![
        (1, "", ""),
        (0, "pacman\n/usr/local/bin/pacman\n", ""),
        (0, "", ""),
        (0, "sha256:base-id\n", ""),
        (0, "sha256:base-id\n", ""),
    ]);
    let mut lines: Vec<String> = Vec::new();
    let id: String = ensure_the_base_with(
        &mut runner,
        &source,
        root.path(),
        root.path(),
        |line: &str| {
            lines.push(line.to_owned());
        },
    )
    .expect("stage base");
    assert_eq!(id, "base-id");
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("stage base image: "));
    assert!(lines[0].ends_with(" s, status 0"));
}
