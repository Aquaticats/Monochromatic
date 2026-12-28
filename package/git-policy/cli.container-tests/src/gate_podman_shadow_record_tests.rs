//! Tests of the gate record's podman shadow proof and the verdict over it.

use super::{
    container_stage_ran,
    gate_podman_shadow_record_of,
    podman_shadow_is_in_front,
    podman_shadow_verdict_lines_of,
};
use crate::remote_prepare_podman_shadow_lines::podman_shadow_record_lines_of;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// What a real gate record's proof line looks like,
/// captured from the script form.
const RECORD: &str = "1798363021 GATE-PODMAN-SHADOW=/home/ubuntu/.local/bin/podman RESOLVED=/home/ubuntu/git-policy-cli-rented/podman-shadow/monochromatic-podman-shadow-0.1.0-alpha.4-x86_64-unknown-linux-gnu/podman-shadow VERSION=0.1.0-alpha.4 PODMAN_VERSION=6.2.1";

fn record_line(
    program: &str,
    resolved: &str,
    version: &str,
    podman_version: &str,
) -> String {
    return format!(
        "1798363021 GATE-PODMAN-SHADOW={program} RESOLVED={resolved} VERSION={version} PODMAN_VERSION={podman_version}\n"
    );
}

fn write_program(path: &Path, text: &str) {
    fs::write(path, text).expect("stand-in writes");
    let mut mode = fs::metadata(path).expect("metadata").permissions();
    mode.set_mode(0o700);
    fs::set_permissions(path, mode).expect("mode");
}

#[test]
fn a_record_with_the_shadow_line_is_read_and_accepted() {
    let text: String = format!("1798363021 GATE-GIT=2.98.0 MINIMUM_GIT_VERSION=2.56.0\n{RECORD}\n");
    let record = gate_podman_shadow_record_of(text.as_str())
        .expect("record reads")
        .expect("record present");
    assert_eq!(record.version, "0.1.0-alpha.4");
    assert!(podman_shadow_is_in_front(&record));
    let (lines, accepted) = podman_shadow_verdict_lines_of(text.as_str());
    assert!(accepted);
    assert!(lines[0].contains("0.1.0-alpha.4"));
}

#[test]
fn a_record_without_the_shadow_line_still_reads_as_an_older_record() {
    let text: String = "1798363021 GATE-GIT=2.98.0 MINIMUM_GIT_VERSION=2.56.0\n";
    assert_eq!(gate_podman_shadow_record_of(text), Ok(None));
    assert!(!container_stage_ran("no container here\n"));
    let (lines, accepted) = podman_shadow_verdict_lines_of("no container here\n");
    assert!(accepted, "{lines:?}");
    assert!(lines.is_empty());
}

#[test]
fn a_container_stage_without_the_shadow_line_is_refused() {
    let text: String = "1798363000 stage suite: 62 s, status 0\n1798363021 GATE-END=0\n";
    assert!(container_stage_ran(text));
    let (lines, accepted) = podman_shadow_verdict_lines_of(text);
    assert!(!accepted);
    assert!(lines[0].contains("GATE-PODMAN-SHADOW="));
}

#[test]
fn a_record_naming_the_real_podman_is_refused() {
    let text: String = record_line(
        "/usr/local/bin/podman",
        "/usr/local/bin/podman",
        "6.2.1",
        "6.2.1",
    );
    let record = gate_podman_shadow_record_of(text.as_str())
        .expect("record reads")
        .expect("record present");
    assert!(!podman_shadow_is_in_front(&record));
    let (lines, accepted) = podman_shadow_verdict_lines_of(text.as_str());
    assert!(!accepted);
    assert!(lines[0].contains("not our podman-shadow"));
}

#[test]
fn a_malformed_shadow_line_is_refused_while_an_absent_one_is_not_an_error() {
    let malformed: String = "1798363021 GATE-PODMAN-SHADOW=only-one-word\n";
    assert!(gate_podman_shadow_record_of(malformed.as_str()).is_err());
    let (lines, accepted) = podman_shadow_verdict_lines_of(malformed.as_str());
    assert!(!accepted);
    assert!(lines[0].contains("cannot be read"));
}

#[test]
fn the_generated_record_lines_write_a_readable_proof_through_a_stand_in_podman() {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("gate-podman-shadow-record-tests");
    fs::create_dir_all(&base).expect("base");
    let scratch = tempfile::Builder::new()
        .prefix("gate-podman-shadow-record-")
        .tempdir_in(&base)
        .expect("scratch");
    let bin = scratch.path().join("bin");
    fs::create_dir_all(&bin).expect("bin");
    // A stand-in shadow and a stand-in real podman, in the form the test scripts use.
    write_program(
        &bin.join("podman-shadow"),
        "#!/bin/sh\ncase \"$0\" in *podman-shadow) printf 'podman-shadow 0.1.0-test\\n' ;; *) printf 'podman version 6.2.1\\n' ;; esac\n",
    );
    std::os::unix::fs::symlink(bin.join("podman-shadow"), bin.join("podman")).expect("link");
    let log_path = scratch.path().join("gate.log");
    let script: String = {
        let mut lines: Vec<String> = vec![String::from("set -eu")];
        lines.extend(podman_shadow_record_lines_of(
            log_path.to_string_lossy().as_ref(),
        ));
        lines.join("\n")
    };
    let path_value: String = format!(
        "{}:{}",
        bin.to_string_lossy(),
        std::env::var("PATH").unwrap_or_default()
    );
    let output = std::process::Command::new("sh")
        .arg("-c")
        .arg(script)
        .env("PATH", path_value)
        .output()
        .expect("shell runs");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let text: String = fs::read_to_string(log_path).expect("log reads");
    let record = gate_podman_shadow_record_of(text.as_str())
        .expect("record reads")
        .expect("record present");
    assert_eq!(record.version, "0.1.0-test");
    assert_eq!(record.podman_version, "6.2.1");
    assert!(podman_shadow_is_in_front(&record));
}
