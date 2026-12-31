//! Sidecar controls for the captured Containerfile rule results.

use serde_json::Value;

use crate::gate_checks_fixture_support::{
    read_fixture_text,
    string_list,
};
use crate::gate_checks_test_base_fixture_support::test_base_fixture;
/// Import the trim of both ends as JavaScript does it.
use monochromatic_javascript_text::trim_javascript as javascript_trimmed;
/// Import the trim of the end as JavaScript does it.
use monochromatic_javascript_text::trim_javascript_end;

fn pacman_instructions(text: &str) -> Vec<String> {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut starts: Vec<usize> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.contains("\"pacman\"") {
            starts.push(index);
        }
    }
    let mut instructions: Vec<String> = Vec::new();
    for start in starts {
        let mut gathered: Vec<&str> = Vec::new();
        for line in &lines[start..] {
            gathered.push(line);
            if !trim_javascript_end(line).ends_with('\\') {
                break;
            }
        }
        instructions.push(gathered.join(" "));
    }
    return instructions;
}

fn installed_packages(text: &str) -> Vec<String> {
    let mut packages: Vec<String> = Vec::new();
    for instruction in pacman_instructions(text) {
        for word in instruction.split('"') {
            let trimmed: &str = javascript_trimmed(word);
            if trimmed.is_empty()
                || trimmed == "pacman"
                || trimmed == ","
                || trimmed == "["
                || trimmed == "]"
                || trimmed.starts_with('-')
            {
                continue;
            }
            packages.push(trimmed.to_string());
        }
    }
    return packages;
}

fn rust_toolchain_problems(text: &str) -> Vec<String> {
    let installed: Vec<String> = installed_packages(text);
    let mut problems: Vec<String> = Vec::new();
    for name in ["rust", "cargo", "rustfmt", "rust-src"] {
        if installed.iter().any(|word| return word == name) {
            problems.push(format!("the distribution's `{name}` is installed"));
        }
    }
    for (word, sentence) in [
        (
            "ARG RUST_TOOLCHAIN",
            "no `ARG RUST_TOOLCHAIN` says which toolchain to install",
        ),
        (
            "rustup toolchain install \"$RUST_TOOLCHAIN\"",
            "the toolchain the argument names is never installed",
        ),
        (
            "rustc --version --verbose",
            "the build never prints the compiler it got",
        ),
    ] {
        if !text.contains(word) {
            problems.push(String::from(sentence));
        }
    }
    return problems;
}

fn base_instructions(text: &str) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for line in text.split('\n') {
        if line.starts_with("FROM ") || line.starts_with("ARG CACHYOS_IMAGE") {
            lines.push(line.to_string());
            if lines.len() == 2 {
                break;
            }
        }
    }
    return lines;
}

#[test]
fn containerfile_checks_match_the_fixture() {
    let fixture: Value = test_base_fixture();
    let expected: &Value = &fixture["containerfileChecks"];
    let gate_text: String = read_fixture_text("inputs/native-test-base.Containerfile");
    let e2e_text: String = read_fixture_text("inputs/concurrent-commits.Containerfile");
    let lock_document: Value =
        serde_json::from_str(read_fixture_text("inputs/browserslist-data.lock.json").as_str())
            .expect("browserslist lock is JSON");
    let lock_object = lock_document.as_object().expect("lock is an object");
    let mut pinned_packages: Vec<String> = Vec::new();
    for name in lock_object.keys() {
        if name != "lockVersion" && name != "firefoxEsr" {
            pinned_packages.push(name.clone());
        }
    }
    assert_eq!(
        pinned_packages,
        string_list(&expected["gateContainerfile"]["pinnedDataPackages"])
    );
    assert_eq!(
        gate_text.contains("ARG BROWSERSLIST_DATA_LOCK"),
        expected["gateContainerfile"]["hasDataLockArgument"]
            .as_bool()
            .expect("hasDataLockArgument")
    );
    let expected_pinned_checks: &Vec<Value> = expected["gateContainerfile"]["pinnedDataChecks"]
        .as_array()
        .expect("pinned checks are a list");
    assert_eq!(pinned_packages.len(), expected_pinned_checks.len());
    for (index, name) in pinned_packages.iter().enumerate() {
        let pinned: &Value = &lock_document[name.as_str()];
        let expected_check: &Value = &expected_pinned_checks[index];
        assert_eq!(
            expected_check["name"].as_str().expect("check name"),
            name.as_str()
        );
        assert_eq!(
            !gate_text.contains(name.as_str()),
            expected_check["nameAbsent"].as_bool().expect("nameAbsent")
        );
        assert_eq!(
            !gate_text.contains(pinned["version"].as_str().expect("version")),
            expected_check["versionAbsent"]
                .as_bool()
                .expect("versionAbsent")
        );
        assert_eq!(
            !gate_text.contains(pinned["integrity"].as_str().expect("integrity")),
            expected_check["integrityAbsent"]
                .as_bool()
                .expect("integrityAbsent")
        );
    }
    assert_eq!(
        installed_packages(gate_text.as_str()),
        string_list(&expected["gateContainerfile"]["installedPackages"])
    );
    assert_eq!(
        rust_toolchain_problems(gate_text.as_str()),
        string_list(&expected["gateContainerfile"]["rustToolchainProblems"])
    );
    assert_eq!(
        base_instructions(gate_text.as_str()),
        string_list(&expected["gateContainerfile"]["baseInstructions"])
    );
    assert_eq!(
        gate_text.contains("@sha256:"),
        expected["gateContainerfile"]["carriesDigest"]
            .as_bool()
            .expect("carriesDigest")
    );
    assert_eq!(
        base_instructions(e2e_text.as_str()),
        string_list(&expected["endToEndContainerfile"]["baseInstructions"])
    );
    assert_eq!(
        e2e_text.contains("@sha256:"),
        expected["endToEndContainerfile"]["carriesDigest"]
            .as_bool()
            .expect("carriesDigest")
    );
    let distribution =
        "FROM x\nRUN [\"pacman\", \"--sync\", \"--needed\", \"base-devel\", \"rust\", \"git\"]\n";
    let through_argument = "FROM x\nARG RUST_TOOLCHAIN\nRUN [\"pacman\", \"--sync\", \"--needed\", \"base-devel\", \"rustup\", \"git\"]\nRUN rustup toolchain install \"$RUST_TOOLCHAIN\" --profile minimal --no-self-update\nRUN [\"sh\", \"-c\", \"rustc --version --verbose\"]\n";
    assert_eq!(
        installed_packages(distribution),
        string_list(&expected["synthetic"]["distribution"]["installedPackages"])
    );
    assert_eq!(
        rust_toolchain_problems(distribution),
        string_list(&expected["synthetic"]["distribution"]["rustToolchainProblems"])
    );
    assert_eq!(
        installed_packages(through_argument),
        string_list(&expected["synthetic"]["throughTheArgument"]["installedPackages"])
    );
    assert_eq!(
        rust_toolchain_problems(through_argument),
        string_list(&expected["synthetic"]["throughTheArgument"]["rustToolchainProblems"])
    );
    let gate_packages: Vec<String> = installed_packages(gate_text.as_str());
    let expected_tools: &Vec<Value> = expected["toolsTheTestsStart"]
        .as_array()
        .expect("tools are a list");
    for tool in expected_tools {
        let name: &str = tool["name"].as_str().expect("tool name");
        assert_eq!(
            gate_packages.iter().any(|word| return word == name),
            tool["installed"].as_bool().expect("installed"),
            "tool {name}"
        );
    }
}
