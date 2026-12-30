//! What:
//!  Replays the captured Cargo vendoring and cargo-nextest snapshot cases.
//! Why:
//!  The offline image depends on the rewritten source mapping and on refusing missing mappings,
//!  failed downloads,
//!  checksum mismatches and stale caches without extracting anything.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import './native-wrapper-snapshot.unit.test.ts';
//! ```

use git_policy_cli_container_tests::source_snapshot_nextest::{
    NextestArchiveSource,
    NextestFetchResponse,
    copy_nextest_with_tar,
    extract_nextest_archive,
    nextest_copy_lines,
    nextest_release_from_lock_text,
};
use git_policy_cli_container_tests::source_snapshot_vendor::{
    VendorOptions,
    vendor_locked_dependencies_with_program,
};
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use serde_json::Value;
use std::path::{
    Path,
    PathBuf,
};
use std::process::Command;
use std::time::Duration;

use crate::source_snapshot_support::{
    array,
    assert_outcome,
    field,
    invocation_of,
    mkdir_mode,
    path_text,
    read_fixture,
    scratch_dir,
    string,
    strings,
    tree_manifest,
    write_fake_cargo,
    write_mode,
};

fn named_case<'a>(
    fixture: &'a Value,
    name: &str,
) -> &'a Value {
    for case in array(field(fixture, "cases")) {
        if string(field(case, "name")) == name {
            return case;
        }
    }
    panic!("fixture case {name} exists");
}

/// Build a lock with the recorded cargo-nextest row for replaying the captured files.
fn recorded_nextest_lock_text(fixture: &Value) -> String {
    let version: String = string(field(fixture, "nextestVersion"));
    let checksum_case: &Value = named_case(fixture, "checksum-mismatch-refusal");
    let message: &str = checksum_case["outcome"]["error"]["message"]
        .as_str()
        .expect("checksum mismatch message is text");
    let checksum: &str = message
        .split("not the pinned ")
        .nth(1)
        .expect("checksum mismatch message names the pinned digest")
        .split(';')
        .next()
        .expect("checksum ends before the semicolon");
    let url: String = format!(
        "https://github.com/nextest-rs/nextest/releases/download/cargo-nextest-{version}/cargo-nextest-{version}-x86_64-unknown-linux-musl.tar.gz"
    );
    return format!(
        "{{\"tools\":{{\"cargo:cargo-nextest\":{{\"version\":\"{version}\",\"artifacts\":{{\"linux-x64-musl\":{{\"url\":\"{url}\",\"sha256\":\"{checksum}\"}}}}}}}}}}"
    );
}

fn mapping_for(vendor: &Path) -> String {
    let json: String =
        serde_json::to_string(path_text(vendor).as_str()).expect("vendor path serializes as JSON");
    return format!(
        "[source.crates-io]\nreplace-with = \"vendored-sources\"\n\n[source.vendored-sources]\ndirectory = {json}\n"
    );
}

#[test]
fn vendor_locked_dependencies_match_captured_commands_and_refusals() {
    let fixture: Value = read_fixture("scanner.json");

    // Default names rewrite the host vendor path and write the mapping.
    {
        let case: &Value = named_case(&fixture, "vendor-default-names-rewrites-mapping");
        let scratch = scratch_dir("source-snapshot-vendor-default-");
        let root: PathBuf = scratch.path().to_path_buf();
        let context: PathBuf = root.join("context");
        mkdir_mode(&context, 0o755);
        let program_dir: PathBuf = root.join("program");
        let stdout: String = mapping_for(context.join("vendor").as_path());
        let program: PathBuf = write_fake_cargo(&program_dir, stdout.as_str(), "", 0);
        let working: PathBuf = root.join("cwd");
        mkdir_mode(&working, 0o755);
        let result = vendor_locked_dependencies_with_program(
            context.as_path(),
            &VendorOptions::default(),
            working.as_path(),
            program.as_path(),
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
        assert_eq!(
            invocation_of(&program_dir, root.as_path()),
            *field(case, "invocation")
        );
    }

    // Custom manifest, vendor and configuration names are passed unchanged.
    {
        let case: &Value = named_case(&fixture, "vendor-custom-manifest-vendor-and-config-names");
        let scratch = scratch_dir("source-snapshot-vendor-custom-");
        let root: PathBuf = scratch.path().to_path_buf();
        let context: PathBuf = root.join("context");
        mkdir_mode(&context, 0o755);
        let program_dir: PathBuf = root.join("program");
        let stdout: String = mapping_for(context.join("third-party").as_path());
        let program: PathBuf = write_fake_cargo(&program_dir, stdout.as_str(), "", 0);
        let working: PathBuf = root.join("cwd");
        mkdir_mode(&working, 0o755);
        let options = VendorOptions {
            manifest: String::from("package/other/Cargo.toml"),
            vendor_name: String::from("third-party"),
            config_name: String::from("cargo-mapping"),
        };
        let result = vendor_locked_dependencies_with_program(
            context.as_path(),
            &options,
            working.as_path(),
            program.as_path(),
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
        assert_eq!(
            invocation_of(&program_dir, root.as_path()),
            *field(case, "invocation")
        );
    }

    // Missing mapping, nonzero exit and failed start are refused without a config.
    for (name, stdout, stderr, status, start_failure) in [
        (
            "vendor-missing-expected-mapping-refusal",
            "[source.crates-io]\nreplace-with = \"vendored-sources\"\n[source.vendored-sources]\ndirectory = \"/somewhere/else\"\n",
            "",
            0u8,
            false,
        ),
        (
            "vendor-cargo-nonzero-refusal",
            "",
            "error: failed to vendor\n",
            1u8,
            false,
        ),
        ("vendor-cargo-start-refusal", "", "", 0u8, true),
    ] {
        let case: &Value = named_case(&fixture, name);
        let scratch = scratch_dir("source-snapshot-vendor-refusal-");
        let root: PathBuf = scratch.path().to_path_buf();
        let context: PathBuf = root.join("context");
        mkdir_mode(&context, 0o755);
        let program_dir: PathBuf = root.join("program");
        let program: PathBuf = if start_failure {
            root.join("missing-cargo")
        } else {
            write_fake_cargo(&program_dir, stdout, stderr, status)
        };
        let working: PathBuf = root.join("cwd");
        mkdir_mode(&working, 0o755);
        let result = vendor_locked_dependencies_with_program(
            context.as_path(),
            &VendorOptions::default(),
            working.as_path(),
            program.as_path(),
        );
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
        assert_eq!(
            invocation_of(&program_dir, root.as_path()),
            *field(case, "invocation")
        );
    }
}

enum FakeFetch {
    Status(u16),
    Bytes(Vec<u8>),
    Throw,
}

struct FakeSource {
    behavior: FakeFetch,
}

impl NextestArchiveSource for FakeSource {
    fn fetch(
        &self,
        _url: &str,
    ) -> Result<NextestFetchResponse, String> {
        // Answer the fixed captured behavior.
        match &self.behavior {
            FakeFetch::Status(status) => {
                return Ok(NextestFetchResponse {
                    ok: false,
                    status: *status,
                    bytes: Vec::new(),
                });
            }
            FakeFetch::Bytes(bytes) => {
                return Ok(NextestFetchResponse {
                    ok: true,
                    status: 200,
                    bytes: bytes.clone(),
                });
            }
            FakeFetch::Throw => return Err(String::from("offline fixture")),
        }
    }
}

#[test]
fn nextest_snapshot_matches_captured_version_lines_and_refusals() {
    let fixture: Value = read_fixture("nextest.json");
    let recorded_lock: String = recorded_nextest_lock_text(&fixture);
    let release = nextest_release_from_lock_text(recorded_lock.as_str(), "chromapm.lock.json")
        .expect("the recorded lock names the nextest release");
    assert_eq!(release.version, string(field(&fixture, "nextestVersion")));
    assert_eq!(strings(field(&fixture, "copyLines")), nextest_copy_lines());
    let behaviors: [(&str, FakeFetch, Option<(&str, u32)>); 4] = [
        ("download-status-refusal", FakeFetch::Status(503), None),
        (
            "checksum-mismatch-refusal",
            FakeFetch::Bytes(b"fixture archive bytes\n".to_vec()),
            None,
        ),
        (
            "wrong-cached-archive-redownload-status-refusal",
            FakeFetch::Status(503),
            Some(("stale bytes\n", 0o640)),
        ),
        ("fetch-throws-refusal", FakeFetch::Throw, None),
    ];
    for (name, behavior, cached) in behaviors {
        let case: &Value = named_case(&fixture, name);
        let scratch = scratch_dir("source-snapshot-nextest-");
        let root: PathBuf = scratch.path().to_path_buf();
        write_mode(
            &root.join("chromapm.lock.json"),
            recorded_lock.as_str(),
            0o644,
        );
        if let Some((text, mode)) = cached {
            let cache: PathBuf = root.join("target/verification/nextest-cache");
            mkdir_mode(&cache, 0o755);
            write_mode(
                &cache.join(format!("cargo-nextest-{}-musl.tar.gz", release.version)),
                text,
                mode,
            );
        }
        let context: PathBuf = root.join("context");
        let source = FakeSource {
            behavior,
        };
        let result =
            copy_nextest_with_tar(context.as_path(), root.as_path(), &source, Path::new("tar"));
        assert_outcome(field(case, "outcome"), result, root.as_path());
        assert_eq!(tree_manifest(&context), *field(case, "contextTree"));
        assert_eq!(
            tree_manifest(&root.join("target")),
            *field(case, "targetTree")
        );
    }
}

#[test]
fn nextest_archive_extraction_places_the_runner_name() {
    let scratch = scratch_dir("source-snapshot-nextest-extract-");
    let root: PathBuf = scratch.path().to_path_buf();
    let source_dir: PathBuf = root.join("archive-source");
    mkdir_mode(&source_dir, 0o755);
    write_mode(&source_dir.join("cargo-nextest"), "#!/bin/sh\n", 0o755);
    let archive: PathBuf = root.join("fixture.tar.gz");
    let archive_file: String = format!("--file={}", path_text(&archive));
    let source_directory: String = format!("--directory={}", path_text(&source_dir));
    let mut create: Command = Command::new("tar");
    create.args([
        "--create",
        "--gzip",
        archive_file.as_str(),
        source_directory.as_str(),
        "cargo-nextest",
    ]);
    let created = output_of_within_bound(&mut create, Duration::from_secs(60))
        .expect("fixture archive is packed");
    assert!(created.status.success());
    let context: PathBuf = root.join("context");
    mkdir_mode(&context, 0o755);
    let result = extract_nextest_archive(
        archive.as_path(),
        context.as_path(),
        root.as_path(),
        Path::new("tar"),
    );
    assert!(result.is_ok(), "extraction succeeds: {result:?}");
    assert_eq!(
        std::fs::read_to_string(context.join("cargo-nextest")).expect("extracted file is readable"),
        "#!/bin/sh\n"
    );
}

struct LockAddressSource {
    expected_url: String,
    bytes: Vec<u8>,
}

impl NextestArchiveSource for LockAddressSource {
    fn fetch(
        &self,
        url: &str,
    ) -> Result<NextestFetchResponse, String> {
        if url != self.expected_url.as_str() {
            return Err(format!("asked {url}, not the lock's address"));
        }
        return Ok(NextestFetchResponse {
            ok: true,
            status: 200,
            bytes: self.bytes.clone(),
        });
    }
}

struct RefusingSource;

impl NextestArchiveSource for RefusingSource {
    fn fetch(
        &self,
        _url: &str,
    ) -> Result<NextestFetchResponse, String> {
        return Err(String::from(
            "the download must not start without the lock row",
        ));
    }
}

#[test]
fn nextest_lock_release_address_and_checksum_drive_the_download() {
    let scratch = scratch_dir("source-snapshot-nextest-lock-");
    let root: PathBuf = scratch.path().to_path_buf();
    let bytes: Vec<u8> = b"locked release archive bytes".to_vec();
    let checksum: String =
        git_policy_cli_container_tests::container_image_sha256::sha256_hex(bytes.as_slice());
    let url: &str = "https://example.invalid/cargo-nextest-9.8.7-musl.tar.gz";
    let lock_text: String = format!(
        "{{\"tools\":{{\"cargo:cargo-nextest\":{{\"version\":\"9.8.7\",\"artifacts\":{{\"linux-x64-musl\":{{\"url\":\"{url}\",\"sha256\":\"{checksum}\"}}}}}}}}}}"
    );
    write_mode(&root.join("chromapm.lock.json"), lock_text.as_str(), 0o644);
    let source = LockAddressSource {
        expected_url: String::from(url),
        bytes: bytes.clone(),
    };
    let result = copy_nextest_with_tar(
        root.join("context").as_path(),
        root.as_path(),
        &source,
        Path::new("true"),
    );
    assert!(result.is_ok(), "the lock supplies the download: {result:?}");
    let archive: PathBuf = root
        .join("target/verification/nextest-cache")
        .join("cargo-nextest-9.8.7-musl.tar.gz");
    assert_eq!(
        std::fs::read(archive).expect("the cache holds the verified archive"),
        bytes
    );
}

#[test]
fn nextest_lock_missing_row_names_the_lock_row_and_update_command() {
    let locks: [(&str, &str); 2] = [
        ("no nextest row", "{\"tools\":{}}"),
        (
            "no musl artifact row",
            "{\"tools\":{\"cargo:cargo-nextest\":{\"version\":\"9.8.7\",\"artifacts\":{\"linux-x64\":{\"url\":\"https://example.invalid/other.tar.gz\",\"sha256\":\"abc\"}}}}}",
        ),
    ];
    for (label, lock_text) in locks {
        let scratch = scratch_dir("source-snapshot-nextest-lock-missing-");
        let root: PathBuf = scratch.path().to_path_buf();
        let lock_path: PathBuf = root.join("chromapm.lock.json");
        write_mode(&lock_path, lock_text, 0o644);
        let result = copy_nextest_with_tar(
            root.join("context").as_path(),
            root.as_path(),
            &RefusingSource,
            Path::new("true"),
        );
        let error = result.expect_err("a lock without the row is refused");
        let message: String = error.to_string();
        assert!(
            message.contains(path_text(&lock_path).as_str()),
            "{label}: {message}"
        );
        assert!(
            message.contains("cargo:cargo-nextest"),
            "{label}: {message}"
        );
        assert!(message.contains("linux-x64-musl"), "{label}: {message}");
        assert!(
            message.contains("pants --no-pantsd run //:chromapm.update"),
            "{label}: {message}"
        );
    }
}
