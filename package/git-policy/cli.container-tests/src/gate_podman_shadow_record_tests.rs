//! Tests of the gate record's podman shadow proof and the verdict over it.

use super::{
    container_stage_ran,
    gate_podman_shadow_record_of,
    podman_shadow_is_in_front,
    podman_shadow_verdict_lines_of,
};
use crate::remote_prepare_podman_shadow_lines::{
    podman_shadow_preparation_lines_of,
    podman_shadow_record_lines_of,
};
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

fn write_program(
    path: &Path,
    text: &str,
) {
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
    let text: &str = "1798363021 GATE-GIT=2.98.0 MINIMUM_GIT_VERSION=2.56.0\n";
    assert_eq!(gate_podman_shadow_record_of(text), Ok(None));
    assert!(!container_stage_ran("no container here\n"));
    let (lines, accepted) = podman_shadow_verdict_lines_of("no container here\n");
    assert!(accepted, "{lines:?}");
    assert!(lines.is_empty());
}

#[test]
fn a_container_stage_without_the_shadow_line_is_refused() {
    let text: &str = "1798363000 stage suite: 62 s, status 0\n1798363021 GATE-END=0\n";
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
    let malformed: &str = "1798363021 GATE-PODMAN-SHADOW=only-one-word\n";
    assert!(gate_podman_shadow_record_of(malformed).is_err());
    let (lines, accepted) = podman_shadow_verdict_lines_of(malformed);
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

fn run_preparation_with_tags(
    prefix: &str,
    tags: &[&str],
) -> String {
    let base = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("gate-podman-shadow-record-tests");
    fs::create_dir_all(&base).expect("base");
    let scratch = tempfile::Builder::new()
        .prefix(prefix)
        .tempdir_in(&base)
        .expect("scratch");
    let root = scratch.path();
    fs::create_dir_all(root.join("root")).expect("root folder");
    fs::create_dir_all(root.join("home/ubuntu")).expect("home folder");
    let bin = root.join("bin");
    fs::create_dir_all(&bin).expect("bin");
    let refs_file = root.join("refs.json");
    let releases_file = root.join("releases.json");
    let refs: Vec<String> = tags
        .iter()
        .map(|tag| return format!("  {{\"ref\": \"refs/tags/{tag}\"}}"))
        .collect();
    fs::write(&refs_file, format!("[\n{}\n]\n", refs.join(",\n"))).expect("refs write");
    let releases: Vec<String> = tags
        .iter()
        .map(|tag| {
            let version: &str = tag
                .strip_prefix("monochromatic-podman-shadow-v")
                .unwrap_or(tag);
            return format!("  {{\"tag_name\": \"{tag}\", \"version\": \"{version}\"}}");
        })
        .collect();
    fs::write(&releases_file, format!("[\n{}\n]\n", releases.join(",\n"))).expect("releases write");
    let calls = root.join("calls.log");
    fs::write(&calls, "").expect("calls write");
    let archive_name_file = root.join("archive-name");
    let curl = format!(
        "#!/bin/sh\nprintf 'curl %s\\n' \"$*\" >> '{}'\nout=\nprev=\nlast=\nfor arg in \"$@\"; do if test \"$prev\" = --output; then out=\"$arg\"; fi; prev=\"$arg\"; last=\"$arg\"; done\ncase \"$last\" in\n  *matching-refs/tags/*) cp '{}' \"$out\" ;;\n  *releases?per_page=*) cp '{}' \"$out\" ;;\n  *sha256sums.txt) name=${{last##*/}}; version=${{name#monochromatic-podman-shadow-}}; version=${{version%-sha256sums.txt}}; printf '0000000000000000000000000000000000000000000000000000000000000000  monochromatic-podman-shadow-%s-x86_64-unknown-linux-gnu.tar.gz\\n' \"$version\" > \"$out\" ;;\n  *) printf 'archive\\n' > \"$out\"; printf '%s\\n' \"${{last##*/}}\" > '{}' ;;\nesac\nexit 0\n",
        calls.to_string_lossy(),
        refs_file.to_string_lossy(),
        releases_file.to_string_lossy(),
        archive_name_file.to_string_lossy(),
    );
    write_program(&bin.join("curl"), curl.as_str());
    write_program(
        &bin.join("sha256sum"),
        "#!/bin/sh\ncat > /dev/null\nexit 0\n",
    );
    write_program(&bin.join("chown"), "#!/bin/sh\nexit 0\n");
    let tar: String = format!(
        "#!/bin/sh\nfile=\ndir=\nprev=\nfor arg in \"$@\"; do if test \"$prev\" = --file; then file=\"$arg\"; fi; if test \"$prev\" = --directory; then dir=\"$arg\"; fi; prev=\"$arg\"; done\nname=$(cat '{}')\nversion=${{name#monochromatic-podman-shadow-}}\nversion=${{version%-x86_64-unknown-linux-gnu.tar.gz}}\nfolder=monochromatic-podman-shadow-${{version}}-x86_64-unknown-linux-gnu\nmkdir --parents \"$dir/$folder\"\nprintf '#!/bin/sh\\nprintf \"podman-shadow %%s\\\\n\" \"%s\"\\n' \"$version\" > \"$dir/$folder/podman-shadow\"\nchmod 0755 \"$dir/$folder/podman-shadow\"\nexit 0\n",
        archive_name_file.to_string_lossy()
    );
    write_program(&bin.join("tar"), tar.as_str());
    let root_text: String = root.to_string_lossy().into_owned();
    let script: String = {
        let mut lines: Vec<String> = vec![String::from("set -eu")];
        for line in podman_shadow_preparation_lines_of() {
            lines.push(
                // The scratch folder itself can stand below `/home/ubuntu`,
                // so its path goes in last, for a mark no line holds.
                line.replace("/root/", "\u{1}/root/")
                    .replace("/home/ubuntu", "\u{1}/home/ubuntu")
                    .replace('\u{1}', root_text.as_str()),
            );
        }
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
    let link = root.join("home/ubuntu/.local/bin/podman");
    let target = fs::read_link(link).expect("podman link");
    return target.to_string_lossy().into_owned();
}

#[test]
fn the_newest_tag_is_chosen_by_version_not_by_its_place_in_the_tag_list() {
    let tags = [
        "monochromatic-podman-shadow-v0.1.0-alpha.4",
        "monochromatic-podman-shadow-v0.1.0-alpha.10",
        "monochromatic-podman-shadow-v0.1.0",
    ];
    let selected = run_preparation_with_tags("gate-podman-shadow-tags-release-", &tags);
    assert!(
        selected
            .ends_with("monochromatic-podman-shadow-0.1.0-x86_64-unknown-linux-gnu/podman-shadow"),
        "{selected}"
    );
    let alpha_selected = run_preparation_with_tags("gate-podman-shadow-tags-alpha-", &tags[..2]);
    assert!(
        alpha_selected.ends_with(
            "monochromatic-podman-shadow-0.1.0-alpha.10-x86_64-unknown-linux-gnu/podman-shadow"
        ),
        "{alpha_selected}"
    );
}
