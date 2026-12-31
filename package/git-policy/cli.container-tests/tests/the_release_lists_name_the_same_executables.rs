//! Check the actual archive contract against the captured TypeScript comparisons.
//! A Cargo executable missing from the archive makes cargo-binstall reject the whole release.
//! Keep Cargo.toml,
//! the release registry and the tool lock in sync.
//!
//! The publish workflow builds and packs exactly the binaries the registry entry's `checkBins` names,
//! for the targets its `githubRelease.builds` lists.
//! That the build job does so is held by the test "builds and packs exactly the binaries the entry's checkBins names,
//! through the detect job's own plan" of
//! `package/monorepo-task/core-exec/src/crate-release-archive-step.unit.test.ts`.

use monochromatic_empty_home as _;

use git_policy_cli::waits_logs_names_and_checksums_used_everywhere::every_name_this_program_answers_to_and_keeps_on_disk::wrapper_names_old_and_new::PROGRAM;
use serde_json::Value;
use std::path::{Path, PathBuf};

/// Inputs of one comparison.
/// Both live and recorded cases go through this path.
struct Inputs {
    manifest: String,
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
    let registry = read(paths["releasable"].as_str().expect("release registry path"));
    let lock_text = read(paths["lock"].as_str().expect("tool lock path"));
    return Inputs {
        manifest,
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

/// What:
///     `fn require_builds(release: &Value, name: &str) -> Result<(), String>`
///     reads the entry `name` of the release registry,
///     and succeeds only when its `githubRelease.builds` names at least one target.
///     `&Value` and `&str` are borrowed:
///     the function only reads them.
///     `Result<(), String>` is either success,
///     which carries nothing (`()`),
///     or the sentence that says what is missing.
/// Why:
///     The publish workflow builds and packs an entry's `checkBins` only for the targets listed there,
///     so an entry without them releases no archive however well the name lists agree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function requireBuilds(release: Registry, name: string): void {
///   const builds = release[name]?.githubRelease?.builds
///   if (builds === undefined || Object.keys(builds).length === 0) {
///     throw new Error(`releasable-crates.json entry ${name} has no githubRelease.builds, ...`)
///   }
/// }
/// ```
fn require_builds(
    release: &Value,
    name: &str,
) -> Result<(), String> {
    // What: `release[name]["githubRelease"]["builds"]` reads three levels of the JSON,
    //  and a key that is absent reads as JSON `null` instead of panicking.
    //  `.as_object()` answers `Some(map)` for a JSON object and `None` for anything else,
    //  the present-or-absent pair Rust has where TS has `T | undefined`.
    // Why: An absent release, an absent `builds` and a value of another shape all name no target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const builds = release[name]?.githubRelease?.builds
    // ```
    let builds = release[name]["githubRelease"]["builds"].as_object();
    // What: `is_none_or(..)` is true when `builds` is `None`, and otherwise asks the closure `|targets| ...`,
    //  Rust's arrow function, which answers whether the object holds no entry.
    // Why: An empty object names no target either.
    if builds.is_none_or(|targets| return targets.is_empty()) {
        // What: `return Err(format!(..))` leaves at once with the failure holding the sentence;
        //  `format!` fills `{name}` in, like a template literal.
        // Why: The sentence names the entry and the missing field, so a reader knows what to add.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(`releasable-crates.json entry ${name} has no githubRelease.builds, ...`)
        // ```
        return Err(format!(
            "releasable-crates.json entry {name} has no githubRelease.builds, so no release builds or packs the binaries its checkBins lists"
        ));
    }
    // What: `Ok(())` is the success holding the empty value.
    // Why: There is something to build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return
    // ```
    return Ok(());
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
    let name = PROGRAM.current;
    // What: the trailing `?` passes a failure of `require_builds` straight on to this function's caller.
    // Why: Name lists that agree release nothing when the entry names no target.
    require_builds(&source.release, name)?;
    let checked = listed(&source.release[name]["checkBins"])?;
    let installed = listed(&source.lock["tools"][format!("cargo:{name}")]["bins"])?;
    let lists = [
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
            // What: `.as_object_mut()` gives the JSON object for writing, `.expect(..)` ends the test when there is
            //  none, and `.remove("builds")` deletes that key, like `delete` in TS.
            // Why: Plant the one state the new rule refuses.
            "release-without-builds" => {
                source.release[name]["githubRelease"]
                    .as_object_mut()
                    .expect("the captured entry has a githubRelease")
                    .remove("builds");
            }
            unknown => panic!("compare the newly captured release case {unknown}"),
        }
        check(&source, case);
    }
}

#[test]
fn a_missing_bin_or_build_list_cannot_pass_as_matching_empty_lists() {
    assert!(manifest_bins("[package]\nname = 'empty'\n").is_err());
    assert!(manifest_bins("[[bin]]\npath = 'missing.rs'\n").is_err());
    assert!(manifest_bins("not toml").is_err());
    assert!(manifest_bins("bin=[]").is_err());
    assert!(listed(&Value::from("not an array")).is_err());
    assert!(listed(&Value::Null).expect("an absent list").is_empty());
    // What: `for text in [..]` walks a list written in place; `r#"..."#` is a string that may hold quotes.
    // Why: Each is a way an entry can name no target: no entry, no release, no list, an empty one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const text of ['{}', '{"a":{}}', ...]) expect(() => requireBuilds(JSON.parse(text), 'a')).toThrow()
    // ```
    for text in [
        r#"{}"#,
        r#"{"a":{"checkBins":["a"]}}"#,
        r#"{"a":{"githubRelease":{}}}"#,
        r#"{"a":{"githubRelease":{"builds":{}}}}"#,
    ] {
        // What: `serde_json::from_str` parses the text into a JSON value, `::<Value>` naming the type wanted.
        // Why: The rule reads parsed JSON, as the real registry gives it.
        let release = serde_json::from_str::<Value>(text).expect("JSON written above");
        assert!(require_builds(&release, "a").is_err(), "{text}");
    }
    let one = r#"{"a":{"githubRelease":{"builds":{"x86_64-unknown-linux-gnu":"ubuntu-24.04"}}}}"#;
    let release = serde_json::from_str::<Value>(one).expect("JSON written above");
    assert!(require_builds(&release, "a").is_ok());
}
