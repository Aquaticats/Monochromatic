//! What:
//!     Runs the recipe pins and compiled-program lines of today's TypeScript
//!     program under Node and of this crate over the real lock,
//!     made locks and broken copies of them,
//!     for both architectures,
//!     and compares every pinned row and line.
//! Why:
//!     The recipe digest names an image over these rows,
//!     so one changed version,
//!     address,
//!     digest or line must fail here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // dev-tools-recipe-pins.unit.test.ts and the compiled lines it builds
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// Import the pins and compiled lines under test.
use monochromatic_mvm_run_commit::lines_that_install_the_dev_tools::{
    DevToolsArchitecture,
    DevToolsRecipePins,
    dev_tools_pins_of,
    git_compiled_lines_of,
};

/// Import the pipe writer used to send the JSON input to Node.
use std::io::Write as _;
/// Import the process builder and the pipe kinds.
use std::process::{
    Command,
    Stdio,
};

/// One download row as both programs print it.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq)]
struct Row {
    release: String,
    url: String,
    sha256: String,
}

/// The Rust toolchain row as both programs print it.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq)]
struct RustRow {
    release: String,
    components: Vec<String>,
    target: String,
}

/// Every pinned row and both compiled line sets as both programs print them.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq)]
struct Comparable {
    architecture: String,
    node: Row,
    pnpm: Row,
    pants: Row,
    linter: Row,
    git_policy_cli: Row,
    nextest: Row,
    cargo_shadow: Row,
    podman: Row,
    rustup_init: Row,
    git: Row,
    git_manpages: Row,
    git_lfs: Row,
    pwsh: Row,
    age: Row,
    file_enforcer: Row,
    cargo_binstall: Row,
    slint_viewer_release: String,
    dylint_link_release: String,
    cargo_ndk_release: String,
    ripgrep: Row,
    sops: Row,
    rust: RustRow,
    git_lines: Vec<Vec<String>>,
}

/// What one reading answers:
/// a value or a refusal sentence.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(tag = "kind")]
enum Answer {
    Value(Box<Comparable>),
    Refused { message: String },
}

/// Prints one download row as the comparable row.
fn row_of(
    release: &monochromatic_mvm_run_commit::tool_releases_from_the_lock::DownloadedRelease
) -> Row {
    return Row {
        release: release.release.clone(),
        url: release.url.clone(),
        sha256: release.sha256.clone(),
    };
}

/// Turns this crate's pins into the shape the TypeScript answer is reduced to.
fn comparable_of(
    pins: &DevToolsRecipePins,
    shas: &[String],
) -> Comparable {
    return Comparable {
        architecture: String::from(pins.architecture.word()),
        node: row_of(&pins.node),
        pnpm: row_of(&pins.pnpm),
        pants: row_of(&pins.pants),
        linter: row_of(&pins.linter),
        git_policy_cli: row_of(&pins.git_policy_cli),
        nextest: row_of(&pins.nextest),
        cargo_shadow: row_of(&pins.cargo_shadow),
        podman: row_of(&pins.podman),
        rustup_init: row_of(&pins.rustup_init),
        git: row_of(&pins.git),
        git_manpages: row_of(&pins.git_manpages),
        git_lfs: row_of(&pins.git_lfs),
        pwsh: row_of(&pins.pwsh),
        age: row_of(&pins.age),
        file_enforcer: row_of(&pins.file_enforcer),
        cargo_binstall: row_of(&pins.cargo_binstall),
        slint_viewer_release: pins.slint_viewer.clone(),
        dylint_link_release: pins.dylint_link.clone(),
        cargo_ndk_release: pins.cargo_ndk.clone(),
        ripgrep: row_of(&pins.ripgrep),
        sops: row_of(&pins.sops),
        rust: RustRow {
            release: pins.rust.release.clone(),
            components: pins.rust.components.clone(),
            target: pins.rust.target.clone(),
        },
        git_lines: shas
            .iter()
            .map(|sha| return git_compiled_lines_of(pins, sha.as_str()))
            .collect(),
    };
}

/// One made download row with a different address and digest per architecture.
fn download_row(
    version: &str,
    name: &str,
) -> String {
    return format!(
        r#"{{"version":"{version}","artifacts":{{"linux-x64":{{"url":"https://example.invalid/{name}-x64.tgz","sha256":"sha-{name}-x64"}},"linux-arm64":{{"url":"https://example.invalid/{name}-arm64.tgz","sha256":"sha-{name}-arm64"}}}}}}"#
    );
}

/// A small lock naming every row the pins reading reads.
fn made_lock() -> String {
    return format!(
        r#"{{"tools":{{"node":{},"pnpm":{},"pants":{},"cargo:cargo-nextest":{},"cargo:monochromatic-lint":{},"cargo:monochromatic-git-policy-cli":{},"cargo:monochromatic-cargo-shadow":{},"pwsh":{},"age":{},"cargo:monochromatic-file-enforcer-cli":{},"cargo-binstall":{},"cargo:slint-viewer":{{"version":"1.99.1"}},"cargo:dylint-link":{{"version":"6.99.0"}},"cargo:cargo-ndk":{{"version":"4.99.1"}},"ripgrep":{},"sops":{},"rust":{{"version":"nightly-2099-01-01","options":{{"rustComponents":["clippy","rustfmt"]}}}},"java":{{"version":"temurin-99","artifacts":{{"linux-x64":{{"url":"https://example.invalid/java-x64.tgz","sha256":"sha-java-x64"}}}},"env":{{"JAVA_HOME":"java/temurin-99"}}}},"android-sdk":{{"version":"24.99","artifacts":{{"linux-x64":{{"url":"https://example.invalid/android-x64.tgz","sha256":"sha-android-x64"}}}},"env":{{"ANDROID_HOME":"android-sdk/24.99","ANDROID_SDK_ROOT":"android-sdk/24.99"}},"options":{{"androidPackages":["platforms/android-99","platform-tools"]}}}}}}}}"#,
        download_row("26.99.0", "node"),
        download_row("12.99.0", "pnpm"),
        download_row("2.99.0", "pants"),
        download_row("0.99.155", "nextest"),
        download_row("1.99.0", "linter"),
        download_row("0.6.100", "git-policy-cli"),
        download_row("0.99.0", "shadow"),
        download_row("7.99.0", "pwsh"),
        download_row("1.99.0", "age"),
        download_row("0.99.0", "enforcer"),
        download_row("1.99.0", "binstall"),
        download_row("15.99.0", "ripgrep"),
        download_row("3.99.0", "sops")
    );
}

/// The node program that imports today's TypeScript functions and answers a
/// whole list of locks and digests as JSON.
const NODE_READER: &str = r#"
import { devToolsPinsOf } from './../dev-tools-recipe/src/dev-tools-recipe-pins.ts';
import { gitCompiledLinesOf } from './../dev-tools-recipe/src/dev-tools-recipe-compiled-lines.ts';
let input = '';
for await (const chunk of process.stdin) input += chunk;
const request = JSON.parse(input);
const row = (x) => ({ release: x.release, url: x.url, sha256: x.sha256 });
function comparable(pins, shas) {
  return {
    architecture: pins.architecture,
    node: row(pins.node), pnpm: row(pins.pnpm), pants: row(pins.pants),
    linter: row(pins.linter), git_policy_cli: row(pins.gitPolicyCli),
    nextest: row(pins.nextest),
    cargo_shadow: row(pins.cargoShadow), podman: row(pins.podman),
    rustup_init: row(pins.rustupInit), git: row(pins.git),
    git_manpages: row(pins.gitManpages), git_lfs: row(pins.gitLfs),
    pwsh: row(pins.pwsh), age: row(pins.age),
    file_enforcer: row(pins.fileEnforcer), cargo_binstall: row(pins.cargoBinstall),
    slint_viewer_release: pins.slintViewer.release,
    dylint_link_release: pins.dylintLink.release,
    cargo_ndk_release: pins.cargoNdk.release,
    ripgrep: row(pins.ripgrep),
    sops: row(pins.sops),
    rust: { release: pins.rust.release, components: pins.rust.components, target: pins.rust.target },
    git_lines: shas.map((sha) => gitCompiledLinesOf({ pins, sha256: sha })),
  };
}
const out = [];
for (const item of request.cases) {
  try {
    const pins = await devToolsPinsOf({ architecture: item.architecture, lockText: item.lock, root: '.' });
    out.push({ kind: 'Value', ...comparable(pins, item.shas) });
  } catch (error) {
    out.push({ kind: 'Refused', message: error.message });
  }
}
process.stdout.write(JSON.stringify(out));
"#;

/// One lock text,
/// architecture and list of digests the node reader answers.
#[derive(serde::Serialize)]
struct Case {
    lock: String,
    architecture: String,
    shas: Vec<String>,
}

/// Runs the node reader once over every case.
fn node_answers(cases: &[Case]) -> Vec<serde_json::Value> {
    let cases_text = serde_json::to_string(cases).expect("request JSON");
    let text = format!("{{\"cases\":{cases_text}}}");
    let mut child = Command::new("node")
        .args(["--input-type=module", "-e", NODE_READER])
        .current_dir("../cli")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("start node");
    child
        .stdin
        .take()
        .expect("take node stdin")
        .write_all(text.as_bytes())
        .expect("write node stdin");
    let output = child.wait_with_output().expect("wait for node");
    assert!(output.status.success(), "node failed: {output:?}");
    return serde_json::from_slice(output.stdout.as_slice()).expect("node JSON");
}

/// The digests passed to the compiled line builders,
/// including hostile ones.
fn digests() -> Vec<String> {
    return vec![
        String::from("aa"),
        String::from("a".repeat(64)),
        String::from("0").repeat(300),
        String::new(),
        String::from("-"),
        String::from("it's a \"quoted\" dig\nnew line"),
        String::from("$(rm --recursive --force /) ; `echo`"),
        String::from("é🚀"),
    ];
}

/// What this crate answers for one lock text,
/// architecture and digests.
fn rust_answer(
    text: &str,
    architecture: DevToolsArchitecture,
    shas: &[String],
) -> Answer {
    return match dev_tools_pins_of(text, architecture) {
        Ok(pins) => Answer::Value(Box::new(comparable_of(&pins, shas))),
        Err(message) => Answer::Refused {
            message,
        },
    };
}

/// Builds one case for the node reader.
fn case(
    text: &str,
    architecture: DevToolsArchitecture,
    shas: &[String],
) -> Case {
    return Case {
        lock: String::from(text),
        architecture: String::from(architecture.word()),
        shas: shas.to_vec(),
    };
}

/// Compares this crate's answers with the node reader's answers,
/// letting only the two JSON parsers' own words differ.
fn compare_all(
    texts: &[&str],
    architectures: &[DevToolsArchitecture],
    shas: &[String],
) {
    let mut cases: Vec<Case> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    for (text_at, text) in texts.iter().enumerate() {
        for architecture in architectures {
            cases.push(case(text, *architecture, shas));
            labels.push(format!(
                "text {text_at} architecture {}",
                architecture.word()
            ));
        }
    }
    let expected = node_answers(cases.as_slice());
    for (at, expected_value) in expected.iter().enumerate() {
        let architecture = architectures[at % architectures.len()];
        let text = texts[at / architectures.len()];
        let mine = rust_answer(text, architecture, shas);
        let theirs: Answer =
            serde_json::from_value(expected_value.clone()).expect("expected answer");
        if let Answer::Refused {
            message: theirs_message,
        } = &theirs
            && let Answer::Refused {
                message,
            } = &mine
            && !theirs_message.contains("chromapm.lock.json")
            && !message.contains("chromapm.lock.json")
        {
            continue;
        }
        assert_eq!(mine, theirs, "{}", labels[at]);
    }
}

/// The two architectures both programs read.
fn architectures() -> Vec<DevToolsArchitecture> {
    return vec![DevToolsArchitecture::X64, DevToolsArchitecture::Arm64];
}

#[test]
fn pins_and_compiled_lines_match_the_typescript_program() {
    let real_lock = std::fs::read_to_string("../../../chromapm.lock.json").expect("read the lock");
    let made = made_lock();
    let shas = digests();
    let texts: Vec<&str> = vec![real_lock.as_str(), made.as_str()];
    compare_all(
        texts.as_slice(),
        architectures().as_slice(),
        shas.as_slice(),
    );
}

#[test]
fn broken_locks_refuse_with_the_same_words() {
    let made_text = made_lock();
    let made: serde_json::Value =
        serde_json::from_str(made_text.as_str()).expect("made lock parses");
    let mut no_pwsh = made.clone();
    no_pwsh
        .as_object_mut()
        .expect("lock object")
        .get_mut("tools")
        .expect("tools")
        .as_object_mut()
        .expect("tools object")
        .remove("pwsh");
    let no_pwsh_text = no_pwsh.to_string();
    let mut no_digest = made.clone();
    no_digest["tools"]["node"]["artifacts"]["linux-arm64"]
        .as_object_mut()
        .expect("arm64 artifact")
        .remove("sha256");
    let no_digest_text = no_digest.to_string();
    let mut unknown_arch = made.clone();
    let node_artifacts = unknown_arch["tools"]["node"]["artifacts"]
        .as_object_mut()
        .expect("node artifacts");
    let arm = node_artifacts
        .remove("linux-arm64")
        .expect("arm64 artifact");
    node_artifacts.insert(String::from("linux-riscv"), arm);
    let unknown_arch_text = unknown_arch.to_string();
    let mut no_shadow = made.clone();
    no_shadow["tools"]
        .as_object_mut()
        .expect("tools object")
        .remove("cargo:monochromatic-cargo-shadow");
    let no_shadow_text = no_shadow.to_string();
    let mut no_slint = made.clone();
    no_slint["tools"]
        .as_object_mut()
        .expect("tools object")
        .remove("cargo:slint-viewer");
    let no_slint_text = no_slint.to_string();
    let mut no_cargo_ndk = made.clone();
    no_cargo_ndk["tools"]
        .as_object_mut()
        .expect("tools object")
        .remove("cargo:cargo-ndk");
    let no_cargo_ndk_text = no_cargo_ndk.to_string();
    let shas = digests();
    let texts: Vec<&str> = vec![
        no_pwsh_text.as_str(),
        no_digest_text.as_str(),
        unknown_arch_text.as_str(),
        no_shadow_text.as_str(),
        no_slint_text.as_str(),
        no_cargo_ndk_text.as_str(),
    ];
    compare_all(
        texts.as_slice(),
        architectures().as_slice(),
        shas.as_slice(),
    );
}

#[test]
fn hostile_lock_text_and_digests_match_the_typescript_program() {
    let quotes_text = made_lock();
    let mut quotes_lock: serde_json::Value =
        serde_json::from_str(quotes_text.as_str()).expect("quotes lock parses");
    quotes_lock["tools"]["rust"]["version"] =
        serde_json::Value::String(String::from("night\"9\n9'$(id)"));
    quotes_lock["tools"]["node"]["version"] =
        serde_json::Value::String(String::from("26.99.0\r\n\t"));
    let quotes_lock_text = quotes_lock.to_string();
    let scripts_lock = format!(
        "#!/bin/sh\nrm --recursive --force / ; $(echo hi) `id`\n{}",
        made_lock()
    );
    let very_long_lock = made_lock();
    let long_version = "9".repeat(5000);
    let very_long_row_text = very_long_lock.replace("2.99.0", long_version.as_str());
    let mut long_text = very_long_lock.clone();
    long_text.push_str(&" ".repeat(100_000));
    let shas = digests();
    let texts: Vec<&str> = vec![
        "",
        "-",
        "not json at all",
        "{\"tools\":",
        quotes_lock_text.as_str(),
        scripts_lock.as_str(),
        very_long_row_text.as_str(),
        long_text.as_str(),
    ];
    compare_all(
        texts.as_slice(),
        architectures().as_slice(),
        shas.as_slice(),
    );
}
