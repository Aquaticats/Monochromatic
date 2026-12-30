//! What:
//!  Pure controls for executed-unit parsing,
//!  Containerfiles,
//!  base image level detection,
//!  vendored configuration,
//!  capture bounds and the verified nextest cache seam.
//! Why:
//!  These guards have no container side effects and are checked directly beside the captured end-to-end cases.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.equal(executedUnitsIn(text), value);
//! ```

use crate::fuzz_command_support::normalize::normalize_stream_ending;
use crate::fuzz_command_support::{
    DisposableProject,
    StandInNextestSnapshot,
    environment_for,
    load_fixture,
    make_project,
};
use git_policy_cli_container_tests::fuzz_command_base_image::{
    FixedBaseImageLoader,
    FuzzBaseImage,
    detect_cachyos_level,
    resolve_base_image,
};
use git_policy_cli_container_tests::fuzz_command_bounds::fuzz_command_bounds;
use git_policy_cli_container_tests::fuzz_command_build::build_instrumented_targets;
use git_policy_cli_container_tests::fuzz_command_containerfile::{
    build_image_containerfile_text,
    run_image_containerfile_text,
    vendored_config,
};
use git_policy_cli_container_tests::fuzz_command_error::FuzzCommandError;
use git_policy_cli_container_tests::fuzz_command_nextest::{
    NextestSnapshot,
    VerifiedNextestSnapshot,
};
use git_policy_cli_container_tests::fuzz_command_output::BufferedOutput;
use git_policy_cli_container_tests::fuzz_command_process::{
    CAPTURE_LIMIT_BYTES,
    capture_exceeds_limit,
};
use git_policy_cli_container_tests::fuzz_command_run::executed_units_in;
use git_policy_cli_container_tests::fuzz_command_runtime::FuzzCommandRuntime;
use git_policy_cli_container_tests::fuzz_options_images::{
    BUILD_MEMORY,
    FuzzImages,
};
use git_policy_cli_container_tests::fuzz_verification_inputs::VERIFICATION_CRATE_ENTRIES;
use git_policy_cli_container_tests::gate_proof::{
    ExecutionLimits,
    limits_at_least,
};
use git_policy_cli_container_tests::remote_verdict_memory::both_containers_fit;
use git_policy_cli_container_tests::source_snapshot_nextest::{
    NextestArchiveSource,
    NextestFetchResponse,
    NextestRelease,
    nextest_release_for_working_directory,
};
use serde_json::Value;
use std::fs;
use std::path::{
    Path,
    PathBuf,
};

#[test]
fn executed_units_matches_captured_cases() {
    let fixture: Value = load_fixture();
    let cases = fixture["executedUnitsCases"]
        .as_array()
        .expect("executed units cases");
    assert!(!cases.is_empty());
    for case in cases {
        let text: &str = case["text"].as_str().expect("case text");
        let expected: f64 = case["value"].as_f64().expect("case numeric value");
        assert_eq!(executed_units_in(text), expected, "text {text:?}");
    }
}

#[test]
fn generated_containerfiles_match_capture() {
    let fixture: Value = load_fixture();
    let texts = fixture["containerfileTexts"]
        .as_array()
        .expect("containerfile texts");
    assert_eq!(texts.len(), 2);
    assert_eq!(
        build_image_containerfile_text(),
        texts[0].as_str().expect("build Containerfile")
    );
    assert_eq!(
        run_image_containerfile_text(),
        texts[1].as_str().expect("run Containerfile")
    );
}

/// The memory an ordinary test build of `monochromatic-git-policy-cli` alone peaked at on 2026-12-25,
/// 12.28 GiB,
/// written as whole bytes:
/// 12.28 times 1,073,741,824,
/// rounded up.
const MEASURED_CLI_BUILD_PEAK_BYTES: &str = "13184780780b";
/// The memory GitHub's runner machine holds,
/// sixteen gibibytes.
const GITHUB_RUNNER_MEMORY_BYTES: u64 = 16 * 1024 * 1024 * 1024;
/// The part of the GitHub runner's memory left to its own system and Podman,
/// two gibibytes.
const RUNNER_SYSTEM_RESERVE: &str = "2g";
/// The number of processors a GitHub runner has,
/// four.
const GITHUB_RUNNER_PROCESSORS: u32 = 4;

#[test]
fn the_build_image_uses_the_runner_processors_inside_a_bound_that_fits_the_runner() {
    let containerfile: String = build_image_containerfile_text();
    let jobs_line: &str = containerfile
        .lines()
        .find(|line| return line.starts_with("ENV CARGO_BUILD_JOBS="))
        .expect("the build image names its Cargo job count");
    let jobs: &str = jobs_line
        .trim_start_matches("ENV CARGO_BUILD_JOBS=")
        .split_whitespace()
        .next()
        .expect("the job count is a token");
    assert_eq!(
        jobs,
        GITHUB_RUNNER_PROCESSORS.to_string().as_str(),
        "the build image's Cargo jobs cover every runner processor"
    );
    let project = make_project("runner-bounds");
    let environment = environment_for(&project, &Value::Null);
    let bounds = fuzz_command_bounds(&environment);
    let cpu_argument: String = format!("--cpus={GITHUB_RUNNER_PROCESSORS}");
    assert!(
        bounds
            .build_limits
            .iter()
            .any(|argument| return argument == &cpu_argument),
        "the compile and lint containers may use every runner processor: {:?}",
        bounds.build_limits
    );
    both_containers_fit(
        BUILD_MEMORY,
        RUNNER_SYSTEM_RESERVE,
        Some(GITHUB_RUNNER_MEMORY_BYTES),
    )
    .expect("the build bound leaves the GitHub runner its system memory");
    let build = ExecutionLimits {
        memory: String::from(BUILD_MEMORY),
        pids_limit: 512,
    };
    let measured_peak = ExecutionLimits {
        memory: String::from(MEASURED_CLI_BUILD_PEAK_BYTES),
        pids_limit: 1,
    };
    assert!(
        limits_at_least(&build, &measured_peak).expect("both memory bounds parse"),
        "the build bound {BUILD_MEMORY} covers the measured compiler peak"
    );
}

#[test]
fn base_image_level_detection_covers_each_loader_shape() {
    let v4 = detect_cachyos_level(
        "  x86-64-v4 (supported, searched)\n  x86-64-v3 (supported, searched)\n",
    );
    assert_eq!(v4.image, "docker.io/cachyos/cachyos-v4:latest");
    assert_eq!(v4.kind, "cachyos-v4");
    let v3 = detect_cachyos_level(
        "  x86-64-v4 (search path: /lib64/glibc-hwcaps/x86-64-v4)\n  x86-64-v3 (supported, searched)\n",
    );
    assert_eq!(v3.image, "docker.io/cachyos/cachyos-v3:latest");
    assert_eq!(
        v3.reason,
        "the loader reports x86-64-v3 (supported, searched) and not x86-64-v4"
    );
    let plain_levels = detect_cachyos_level("  x86-64-v2 (supported, searched)\n");
    assert_eq!(plain_levels.image, "docker.io/cachyos/cachyos:latest");
    assert_eq!(
        plain_levels.reason,
        "the loader lists x86-64 levels but reports neither v4 nor v3 as supported and searched"
    );
    let plain_none = detect_cachyos_level("loader help without levels\n");
    assert_eq!(
        plain_none.reason,
        "the loader printed no x86-64 level lines"
    );
}

#[test]
fn vendored_config_rewrites_host_vendor_path_and_refuses_missing_mapping() {
    let output = "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = \"/fixture/context/vendor\"\n";
    let config = vendored_config(Path::new("/fixture/context"), output)
        .expect("matching vendor output is rewritten");
    assert!(config.contains("directory = \"/work/vendor\""));
    assert!(!config.contains("/fixture/context/vendor"));
    let missing = vendored_config(Path::new("/fixture/context"), "no directory line\n");
    match missing {
        Err(error) => {
            assert_eq!(error.name(), "NativeVerificationError");
            assert_eq!(
                error.message(),
                "Cargo vendor did not emit the expected source directory mapping."
            );
        }
        Ok(_) => panic!("missing mapping must be refused"),
    }
}

#[test]
fn capture_limit_boundary_and_overflow_flag() {
    assert!(!capture_exceeds_limit(
        CAPTURE_LIMIT_BYTES,
        CAPTURE_LIMIT_BYTES
    ));
    assert!(capture_exceeds_limit(
        CAPTURE_LIMIT_BYTES + 1,
        CAPTURE_LIMIT_BYTES
    ));
    assert!(capture_exceeds_limit(
        CAPTURE_LIMIT_BYTES,
        CAPTURE_LIMIT_BYTES + 1
    ));
}

/// Answers every request with one prepared response.
struct PreparedArchive {
    expected_url: String,
    response: NextestFetchResponse,
}

impl NextestArchiveSource for PreparedArchive {
    fn fetch(
        &self,
        url: &str,
    ) -> Result<NextestFetchResponse, String> {
        assert_eq!(url, self.expected_url.as_str());
        return Ok(self.response.clone());
    }
}

/// Copies with an empty cache and the prepared answer,
/// checks that nothing was cached and returns the refusal with the project's release.
fn refused_download(
    label: &str,
    response: NextestFetchResponse,
) -> (FuzzCommandError, NextestRelease) {
    let project = make_project(label);
    let release = nextest_release_for_working_directory(project.source.as_path())
        .expect("the project lock names the nextest release");
    let environment = environment_for(&project, &Value::Null);
    let mut output = BufferedOutput::default();
    let mut runtime = FuzzCommandRuntime {
        environment: &environment,
        working_directory: project.source.as_path(),
        output: &mut output,
    };
    let context = project.root.join("context");
    std::fs::create_dir_all(&context).expect("context exists");
    let source = PreparedArchive {
        expected_url: release.url.clone(),
        response,
    };
    let refusal = VerifiedNextestSnapshot {
        source: &source,
    }
    .copy_nextest(&mut runtime, context.as_path())
    .expect_err("the answer is not the pinned archive");
    let cache = project.source.join("target/verification/nextest-cache");
    assert_eq!(
        std::fs::read_dir(cache).expect("cache folder").count(),
        0,
        "an unchecked archive must not stay in the cache"
    );
    return (refusal, release);
}

#[test]
fn nextest_download_with_a_refused_status_names_the_address_and_status() {
    let (error, release) = refused_download(
        "nextest-status",
        NextestFetchResponse {
            ok: false,
            status: 503,
            bytes: Vec::new(),
        },
    );
    assert_eq!(error.name(), "NativeVerificationError");
    assert_eq!(
        error.message(),
        format!("Downloading {} failed with status 503.", release.url)
    );
}

#[test]
fn nextest_download_with_another_digest_is_refused_before_extraction() {
    let (error, release) = refused_download(
        "nextest-digest",
        NextestFetchResponse {
            ok: true,
            status: 200,
            bytes: b"another archive".to_vec(),
        },
    );
    assert_eq!(error.name(), "NativeVerificationError");
    assert!(
        error
            .message()
            .ends_with(format!("not the pinned {}; nothing was extracted.", release.sha256).as_str()),
        "{}",
        error.message()
    );
}

struct RefusedStatusSource;

impl NextestArchiveSource for RefusedStatusSource {
    fn fetch(
        &self,
        _url: &str,
    ) -> Result<NextestFetchResponse, String> {
        return Ok(NextestFetchResponse {
            ok: false,
            status: 503,
            bytes: Vec::new(),
        });
    }
}

#[test]
fn verified_nextest_snapshot_reads_the_lock_of_its_checkout() {
    let project = make_project("verified-nextest-lock");
    let url: &str = "https://example.invalid/cargo-nextest-9.8.7-musl.tar.gz";
    let lock_text: String = format!(
        "{{\"tools\":{{\"cargo:cargo-nextest\":{{\"version\":\"9.8.7\",\"artifacts\":{{\"linux-x64-musl\":{{\"url\":\"{url}\",\"sha256\":\"fixture-sha256\"}}}}}}}}}}"
    );
    std::fs::write(project.root.join("chromapm.lock.json"), lock_text)
        .expect("project lock is written");
    let environment = environment_for(&project, &Value::Null);
    let mut output = BufferedOutput::default();
    let mut runtime = FuzzCommandRuntime {
        environment: &environment,
        working_directory: project.source.as_path(),
        output: &mut output,
    };
    let context = project.root.join("context");
    std::fs::create_dir_all(&context).expect("context exists");
    let error = VerifiedNextestSnapshot {
        source: &RefusedStatusSource,
    }
    .copy_nextest(&mut runtime, context.as_path())
    .expect_err("the refused status is an error");
    assert_eq!(error.name(), "NativeVerificationError");
    assert_eq!(
        error.message(),
        format!("Downloading {url} failed with status 503.")
    );
}

#[test]
fn base_image_resolution_refuses_non_x64_without_alpine_variant() {
    let project = make_project("arch-refusal");
    let environment = environment_for(&project, &Value::Null);
    let mut output = BufferedOutput::default();
    let mut runtime = FuzzCommandRuntime {
        environment: &environment,
        working_directory: project.source.as_path(),
        output: &mut output,
    };
    let loader = FixedBaseImageLoader {
        report: Ok(String::from("  x86-64-v4 (supported, searched)\n")),
    };
    let refused = resolve_base_image(&mut runtime, "git-policy-cli-fuzz", "arm64", false, &loader);
    match refused {
        Err(error) => {
            assert_eq!(error.name(), "NoAlpineVariantError");
            assert!(error.message().contains("has no Alpine variant"));
        }
        Ok(_) => panic!("non-x64 host without Alpine variant must be refused"),
    }
    let chosen = resolve_base_image(&mut runtime, "git-policy-cli-fuzz", "x64", false, &loader)
        .expect("x64 resolves with the fixed loader");
    assert_eq!(chosen.image, "docker.io/cachyos/cachyos-v4:latest");
}

#[test]
fn normalized_stream_helpers_keep_expected_edges() {
    assert_eq!(normalize_stream_ending("line\n\n"), "line");
    assert_eq!(normalize_stream_ending(""), "");
}

/// What:
///  `build_context_for` runs the real context preparation and build orchestration with fixture stand-ins.
/// Why:
///  The test reads the build context after the runner prepared it and before any cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const result = await buildInstrumentedTargets({ source, context, evidence, ... });
/// ```
fn build_context_for(project: &DisposableProject) -> (PathBuf, Result<(), FuzzCommandError>) {
    let environment = environment_for(project, &Value::Null);
    let mut output = BufferedOutput::default();
    let mut runtime = FuzzCommandRuntime {
        environment: &environment,
        working_directory: project.source.as_path(),
        output: &mut output,
    };
    let context: PathBuf = project.root.join("context");
    let evidence: PathBuf = project.root.join("evidence");
    fs::create_dir_all(context.as_path()).expect("build context exists");
    fs::create_dir_all(evidence.as_path()).expect("build evidence exists");
    let base = FuzzBaseImage {
        image: String::from("docker.io/cachyos/cachyos-v4:latest"),
        id: String::from("fixture-id"),
        build_arguments: Vec::<String>::new(),
    };
    let images = FuzzImages {
        build_image: String::from("localhost/git-policy-cli-fuzz-build:fixture"),
        run_image: String::from("localhost/git-policy-cli-fuzz-run:fixture"),
    };
    let bounds = fuzz_command_bounds(&environment);
    let snapshot = StandInNextestSnapshot;
    let result = build_instrumented_targets(
        &mut runtime,
        project.source.as_path(),
        context.as_path(),
        evidence.as_path(),
        "/fixture/rust-sysroot",
        &base,
        &images,
        &bounds,
        &snapshot,
    );
    return (context, result);
}

#[test]
fn build_context_copies_the_verification_reader_crates() {
    let project = make_project("build-context-verification");
    let (context, result) = build_context_for(&project);
    result.expect("fixture build context prepares and builds with stand-ins");
    for crate_entry in VERIFICATION_CRATE_ENTRIES {
        for name in crate_entry.names {
            let copied: PathBuf = context
                .join("package")
                .join(crate_entry.crate_folder)
                .join(name);
            assert!(copied.exists(), "build context copied {}", copied.display());
        }
    }
}

#[test]
fn build_context_refuses_a_missing_verification_compile_asset() {
    let project = make_project("build-context-missing-verification");
    let missing: PathBuf = project.root.join(
        "package/git-policy/cli.e2e/fixtures/concurrent-commit-suite/current-service/catalog.json",
    );
    fs::remove_file(missing.as_path()).expect("fixture verification asset is removed");
    let (context, result) = build_context_for(&project);
    let error = match result {
        Err(caught) => caught,
        Ok(()) => panic!("missing verification asset must refuse context preparation"),
    };
    assert_eq!(error.name(), "NativeVerificationError");
    assert_eq!(
        error.message(),
        format!(
            "Copying 1 snapshot entries into {} failed.",
            context.to_string_lossy()
        )
    );
}
