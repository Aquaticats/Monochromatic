//! Check the actual archive contract against the captured TypeScript comparisons.
//! A Cargo executable missing from the archive makes cargo-binstall reject the whole release.
//! Keep the workflow job,
//! release registry and tool lock in sync.

use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::PROGRAM;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// The release job is a shell program embedded in the workflow.
/// The reference reads exactly these markers and the argument after each standalone --bin.
const BUILD: &str = "  gpc-build-binary:";
const NEXT: &str = "  gpc-create-release:";

/// Inputs of one comparison.
/// Both live and recorded cases go through this path.
struct Inputs {
    manifest: String,
    workflow: String,
    release: Value,
    lock: Value,
}

/// Resolve from the test crate,
/// independently of where nextest was invoked.
fn root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
}

fn read(relative: &str) -> String {
    return std::fs::read_to_string(root().join(relative))
        .unwrap_or_else(|error| panic!("cannot read {relative}: {error}"));
}

fn inputs(paths: &Value) -> Inputs {
    let manifest = read(paths["manifest"].as_str().expect("manifest path"));
    let workflow = read(paths["workflow"].as_str().expect("workflow path"));
    let registry = read(paths["releasable"].as_str().expect("release registry path"));
    let lock_text = read(paths["lock"].as_str().expect("tool lock path"));
    return Inputs {
        manifest,
        workflow,
        release: serde_json::from_str(&registry).expect("valid release registry"),
        lock: serde_json::from_str(&lock_text).expect("valid chromapm lock"),
    };
}

/// Cargo permits names in any order.
/// Reject empty declarations explicitly,
/// even if every other list is missing too.
fn manifest_bins(text: &str) -> Result<Vec<String>, String> {
    let value: toml::Value = toml::from_str(text).map_err(|error| return error.to_string())?;
    let Some(toml::Value::Array(bins)) = value.get("bin") else {
        return Err(String::from("Cargo.toml has no [[bin]] entries"));
    };
    let mut names = Vec::new();
    for bin in bins {
        let Some(name) = bin.get("name").and_then(toml::Value::as_str) else {
            return Err(String::from("Cargo.toml has a [[bin]] without a name"));
        };
        names.push(name.to_owned());
    }
    if names.is_empty() {
        return Err(String::from("Cargo.toml has no [[bin]] entries"));
    }
    names.sort();
    return Ok(names);
}

/// Retain duplicated words.
/// An extra build or packaging line is a disagreement.
fn workflow_bins(text: &str) -> Result<(Vec<String>, Vec<String>), String> {
    let job = text
        .split_once(BUILD)
        .and_then(|(_, after)| return after.split_once(NEXT));
    let Some((body, _)) = job else {
        return Err(format!(
            "cargo-publish.yml has no {} job followed by {}",
            BUILD.trim(),
            NEXT.trim()
        ));
    };
    let mut built = Vec::new();
    let mut packaged = Vec::new();
    for line in body.lines() {
        let trimmed = line.trim();
        // A program the job runs to check the release is no part of it.
        if trimmed.starts_with("run: cargo run ") {
            continue;
        }
        let mut takes_name = false;
        for word in trimmed.split(' ') {
            if word.is_empty() {
                continue;
            }
            if takes_name {
                built.push(word.to_owned());
            }
            takes_name = word == "--bin";
        }
        if let Some(quoted) = trimmed.strip_prefix("bin='")
            && let Some(name) = quoted.strip_suffix('\'')
        {
            packaged.push(name.to_owned());
        }
    }
    return Ok((built, packaged));
}

/// A missing registry entry acts as an empty list,
/// just as the TypeScript comparison treats an omitted field.
/// A malformed list must never pass.
fn listed(value: &Value) -> Result<Vec<String>, String> {
    if value.is_null() {
        return Ok(Vec::new());
    }
    return serde_json::from_value(value.clone()).map_err(|error| return error.to_string());
}

fn disagreements(source: &Inputs) -> Result<Vec<String>, String> {
    let declared = manifest_bins(&source.manifest)?;
    let (built, packaged) = workflow_bins(&source.workflow)?;
    let name = PROGRAM.current;
    let checked = listed(&source.release[name]["checkBins"])?;
    let installed = listed(&source.lock["tools"][format!("cargo:{name}")]["bins"])?;
    let lists = [
        ("the release job builds (cargo build --bin)", built),
        ("the release job packages (bin=)", packaged),
        ("releasable-crates.json checkBins lists", checked),
        ("chromapm.lock.json installs", installed),
    ];
    let mut findings = Vec::new();
    for (label, mut names) in lists {
        names.sort();
        if names != declared {
            findings.push(format!(
                "{label} {}, but Cargo.toml declares {}",
                Value::from(names),
                serde_json::to_string(&declared).map_err(|error| return error.to_string())?
            ));
        }
    }
    return Ok(findings);
}

/// Compare the observed output to the actual result of the old guard.
fn check(
    source: &Inputs,
    case: &Value,
) {
    let expected = &case["outcome"];
    match disagreements(source) {
        Ok(lines) => {
            assert_eq!(expected["kind"], "disagreements", "case {}", case["name"]);
            assert_eq!(
                Value::from(lines),
                expected["disagreements"],
                "case {}",
                case["name"]
            );
        }
        Err(message) => {
            assert_eq!(expected["kind"], "error", "case {}", case["name"]);
            assert_eq!(message, expected["message"], "case {}", case["name"]);
        }
    }
    let declared = manifest_bins(&source.manifest).expect("recorded manifest");
    assert_eq!(Value::from(declared), case["declaredBins"]);
}

fn corpus() -> Value {
    return serde_json::from_str(include_str!("../fixtures/release-bins/cases.json"))
        .expect("the committed TypeScript evidence must parse");
}

#[test]
fn cargo_the_archive_the_release_check_and_chromapm_agree() {
    let cases = corpus();
    let real = inputs(&cases["realInputs"]["sourceInputs"]);
    let findings = disagreements(&real).expect("all release sources are readable");
    assert!(findings.is_empty(), "{}", findings.join("\n"));
}

#[test]
fn compare_every_small_fixture_to_its_typescript_result() {
    let cases = corpus();
    let samples = cases["smallExample"]["cases"]
        .as_array()
        .expect("small examples");
    assert!(!samples.is_empty());
    for case in samples {
        check(&inputs(&case["inputs"]), case);
    }
}

#[test]
fn repeat_the_planted_changes_to_the_real_release_inputs() {
    let cases = corpus();
    let real = &cases["realInputs"];
    let samples = real["cases"].as_array().expect("full examples");
    assert!(!samples.is_empty());
    for case in samples {
        let mut source = inputs(&real["inputs"]);
        let name = PROGRAM.current;
        let old = Value::from(vec![PROGRAM.earlier]);
        match case["name"].as_str().expect("a named control") {
            "supported-pass" => {}
            "second-binary" => source.manifest.push_str(
                "\n[[bin]]\nname = \"cli-git-planted-second\"\npath = \"src/native/planted.rs\"\n",
            ),
            "stale-chromapm-lock-bin-list" => {
                source.lock["tools"][format!("cargo:{name}")]["bins"] = old;
            }
            "stale-releasable-check-bins" => source.release[name]["checkBins"] = old,
            "absent-job" => {
                source.workflow = source
                    .workflow
                    .replace(BUILD, "  gpc-build-binary-removed:");
            }
            "empty-job" => {
                source.workflow = format!("{BUILD}\n{NEXT}\n");
            }
            unknown => panic!("compare the newly captured release case {unknown}"),
        }
        check(&source, case);
    }
}

#[test]
fn a_missing_bin_or_job_cannot_pass_as_matching_empty_lists() {
    assert!(manifest_bins("[package]\nname = 'empty'\n").is_err());
    assert!(manifest_bins("[[bin]]\npath = 'missing.rs'\n").is_err());
    assert!(manifest_bins("not toml").is_err());
    assert!(manifest_bins("bin=[]").is_err());
    assert!(workflow_bins(BUILD).is_err());
    assert!(workflow_bins(NEXT).is_err());
    assert!(listed(&Value::from("not an array")).is_err());
    assert!(listed(&Value::Null).expect("an absent list").is_empty());
}
