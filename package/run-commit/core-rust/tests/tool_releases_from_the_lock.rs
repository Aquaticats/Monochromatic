//! What:
//!     Compares the lock reading of this crate with today's TypeScript program
//!     and pins the refusal sentences.
//! Why:
//!     The crate hands the same releases,
//!     addresses and digests back for the
//!     same lock text,
//!     and refuses the same broken locks with the same words.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('lock reading', () => { it('matches toolchain-pins.ts', ...) });
//! ```

/// Gives this test binary an empty home before main.
use monochromatic_empty_home as _;

/// The lock reading under test.
use monochromatic_run_commit::tool_releases_from_the_lock::{
    Architecture,
    DownloadedRelease,
    ReadToolchainPins,
    download_in_lock,
    read_toolchain_pins,
    text_in_lock,
};

/// One lock text's reading compared in a shape both sides print the same way.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq)]
struct Comparable {
    digest: String,
    android_digest: String,
    node: Row,
    pnpm: Row,
    pants: Row,
    podman: Row,
    linter: Row,
    java: JavaRow,
    android_sdk: AndroidRow,
    rust_release: String,
    rust_components: Vec<String>,
    nextest_release: String,
    nextest_url: String,
}

/// What a download row prints as.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq)]
struct Row {
    release: String,
    url: String,
    sha256: String,
}

/// What the Java row prints as.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq)]
struct JavaRow {
    release: String,
    url: String,
    sha256: String,
    home: String,
}

/// What the Android SDK row prints as.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq)]
struct AndroidRow {
    release: String,
    url: String,
    sha256: String,
    home: String,
    sdk_root: String,
    packages: Vec<String>,
}

/// What one reading answers:
/// a value or a refusal sentence.
#[derive(Debug, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(tag = "kind")]
enum Answer {
    Value(Box<Comparable>),
    Refused { message: String },
}

/// Turns this crate's reading into the shape the TypeScript answer is
/// reduced to.
fn comparable_of(reading: &ReadToolchainPins) -> Comparable {
    let pins = reading.pins.clone();
    return Comparable {
        digest: reading.digest.clone(),
        android_digest: reading.android_digest.clone(),
        node: row_of(&pins.node),
        pnpm: row_of(&pins.pnpm),
        pants: row_of(&pins.pants),
        podman: row_of(&pins.podman),
        linter: row_of(&pins.linter),
        java: JavaRow {
            release: pins.java.release.clone(),
            url: pins.java.url.clone(),
            sha256: pins.java.sha256.clone(),
            home: pins.java.home.clone(),
        },
        android_sdk: AndroidRow {
            release: pins.android_sdk.release.clone(),
            url: pins.android_sdk.url.clone(),
            sha256: pins.android_sdk.sha256.clone(),
            home: pins.android_sdk.home.clone(),
            sdk_root: pins.android_sdk.sdk_root.clone(),
            packages: pins.android_sdk.packages.clone(),
        },
        rust_release: pins.rust.release.clone(),
        rust_components: pins.rust.components.clone(),
        nextest_release: pins.nextest.release.clone(),
        nextest_url: pins.nextest.url.clone(),
    };
}

/// Prints one download row as the comparable row.
fn row_of(release: &DownloadedRelease) -> Row {
    return Row {
        release: release.release.clone(),
        url: release.url.clone(),
        sha256: release.sha256.clone(),
    };
}

/// The node program that imports today's TypeScript readers and answers a list
/// of inputs as JSON.
const NODE_READER: &str = r#"
import { readToolchainPins } from './../dev-tools-recipe/src/toolchain-pins.ts';
import { downloadInLock } from './../dev-tools-recipe/src/toolchain-lock-read.ts';
let input = '';
for await (const chunk of process.stdin) input += chunk;
const request = JSON.parse(input);
function comparable(r) {
  const row = (x) => ({ release: x.release, url: x.url, sha256: x.sha256 });
  const p = r.pins;
  return {
    digest: r.digest,
    android_digest: r.androidDigest,
    node: row(p.node), pnpm: row(p.pnpm), pants: row(p.pants),
    podman: row(p.podman), linter: row(p.linter),
    java: { release: p.java.release, url: p.java.url, sha256: p.java.sha256, home: p.java.home },
    android_sdk: {
      release: p.androidSdk.release, url: p.androidSdk.url, sha256: p.androidSdk.sha256,
      home: p.androidSdk.home, sdk_root: p.androidSdk.sdkRoot, packages: p.androidSdk.packages,
    },
    rust_release: p.rust.release, rust_components: p.rust.components,
    nextest_release: p.nextest.release, nextest_url: p.nextest.url,
  };
}
const out = [];
for (const text of request.locks) {
  try {
    out.push({ kind: 'Value', ...comparable(await readToolchainPins({ lockText: text, root: '.' })) });
  } catch (error) {
    out.push({ kind: 'Refused', message: error.message });
  }
}
const downloads = [];
for (const item of request.downloads) {
  try {
    downloads.push({ kind: 'Value', ...downloadInLock({ lock: JSON.parse(item.text), row: item.row, artifact: item.artifact }) });
  } catch (error) {
    downloads.push({ kind: 'Refused', message: error.message });
  }
}
process.stdout.write(JSON.stringify({ locks: out, downloads }));
"#;

/// One download query the node reader answers.
#[derive(serde::Serialize)]
struct DownloadQuery {
    text: String,
    row: String,
    artifact: String,
}

/// The request text the node reader reads from its standard input.
#[derive(serde::Serialize)]
struct NodeRequest {
    locks: Vec<String>,
    downloads: Vec<DownloadQuery>,
}

/// Runs the node reader once over the lock texts and download queries.
fn node_answers(
    locks: &[&str],
    downloads: &[(&str, &str, &str)],
) -> serde_json::Value {
    let request = NodeRequest {
        locks: locks
            .iter()
            .map(|text| return String::from(*text))
            .collect(),
        downloads: downloads
            .iter()
            .map(|(text, row, artifact)| {
                return DownloadQuery {
                    text: String::from(*text),
                    row: String::from(*row),
                    artifact: String::from(*artifact),
                };
            })
            .collect(),
    };
    let request_text = serde_json::to_string(&request).expect("request JSON");
    let mut child = std::process::Command::new("node")
        .args(["--input-type=module", "-e", NODE_READER])
        .current_dir("../../mvm/cli")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("start node");
    use std::io::Write;
    child
        .stdin
        .take()
        .expect("take node stdin")
        .write_all(request_text.as_bytes())
        .expect("write node stdin");
    let output = child.wait_with_output().expect("wait for node");
    assert!(output.status.success(), "node failed: {output:?}");
    return serde_json::from_slice(output.stdout.as_slice()).expect("node JSON");
}

/// A small lock naming every field the reader reads,
/// keyed by architecture
/// row names,
/// with one digest per architecture.
fn made_lock(
    node_release: &str,
    url: &str,
) -> String {
    let digest = "a".repeat(64);
    return format!(
        r#"{{"tools":{{
        "node":{{"version":"{node_release}","artifacts":{{"linux-x64":{{"url":"{url}","sha256":"{digest}"}},"linux-arm64":{{"url":"{url}-arm","sha256":"{digest}"}}}},"env":{{}}}},
        "pnpm":{{"version":"12.0.0","artifacts":{{"linux-x64":{{"url":"https://example.invalid/pnpm","sha256":"{digest}"}}}}}},
        "pants":{{"version":"2.33.2","artifacts":{{"linux-x64":{{"url":"https://example.invalid/pants","sha256":"{digest}"}}}}}},
        "rust":{{"version":"nightly-2099-01-01","options":{{"rustComponents":["clippy","rustfmt"]}}}},
        "cargo:cargo-nextest":{{"version":"9.9.9"}},
        "cargo:monochromatic-lint":{{"version":"1.2.3","artifacts":{{"linux-x64":{{"url":"https://example.invalid/linter","sha256":"{digest}"}}}}}},
        "java":{{"version":"temurin-21","artifacts":{{"linux-x64":{{"url":"https://example.invalid/java","sha256":"{digest}"}}}},"env":{{"JAVA_HOME":"java/temurin-21"}}}},
        "android-sdk":{{"version":"24.0","artifacts":{{"linux-x64":{{"url":"https://example.invalid/android","sha256":"{digest}"}}}},"env":{{"ANDROID_HOME":"android-sdk/24.0","ANDROID_SDK_ROOT":"android-sdk/24.0"}},"options":{{"androidPackages":["platforms/android-37.2","platform-tools"]}}}}
      }}}}"#
    );
}

/// What this crate answers for one lock text,
/// in the comparable shape.
fn rust_answer(text: &str) -> Answer {
    let reading = read_toolchain_pins(text);
    return match reading {
        Ok(value) => Answer::Value(Box::new(comparable_of(&value))),
        Err(message) => Answer::Refused {
            message,
        },
    };
}

#[test]
fn the_lock_reading_matches_todays_program() {
    let real_lock = std::fs::read_to_string("../../../chromapm.lock.json").expect("read the lock");
    let made = made_lock("99.0.0", "https://example.invalid/node.tar.gz");
    let no_tool = made.replace("\"node\":{", "\"other-node\":{");
    let no_platform = made.replace("\"linux-x64\"", "\"linux-riscv\"");
    let short_digest = made.replace(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "abc",
    );
    let long_digest = made.replace(
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        &"f".repeat(128),
    );
    let quotes = made_lock("99\"0\"0", "https://example.invalid/a\\\"b\\nc");
    let scripts = made_lock("版本-9", "https://example.invalid/\u{2028}é");
    let very_long = made_lock(&"9".repeat(5000), "https://example.invalid/x");
    let texts: Vec<&str> = vec![
        real_lock.as_str(),
        made.as_str(),
        no_tool.as_str(),
        no_platform.as_str(),
        short_digest.as_str(),
        long_digest.as_str(),
        quotes.as_str(),
        scripts.as_str(),
        very_long.as_str(),
        "",
        "no json",
        "{\"tools\":",
        "-",
    ];
    let answers = node_answers(&texts, &[]);
    let expected = answers["locks"].as_array().expect("locks array");
    for (at, text) in texts.iter().enumerate() {
        let mine = rust_answer(text);
        let theirs = expected[at].clone();
        let theirs_message = theirs["message"].as_str().unwrap_or_default();
        if theirs["kind"] == "Refused"
            && let Answer::Refused {
                message,
            } = &mine
            && !theirs_message.contains("chromapm.lock.json")
            && !message.contains("chromapm.lock.json")
        {
            // Both refuse a text that is no JSON;
            // the parsers' own messages differ and are not this crate's words.
            continue;
        }
        let expected_answer: Answer = serde_json::from_value(theirs).expect("expected answer");
        assert_eq!(mine, expected_answer, "input at {at}");
    }
}

#[test]
fn a_download_row_matches_and_refuses_the_same_broken_locks() {
    let made = made_lock("99.0.0", "https://example.invalid/node.tar.gz");
    let no_platform = made.replace("\"linux-x64\"", "\"linux-riscv\"");
    let no_url = made.replace("\"url\":\"https://example.invalid/node.tar.gz\",", "");
    let number_version = made.replace("\"99.0.0\"", "99");
    let queries = [
        (made.as_str(), "node", "linux-x64"),
        (made.as_str(), "node", "linux-arm64"),
        (no_platform.as_str(), "node", "linux-x64"),
        (no_url.as_str(), "node", "linux-x64"),
        (number_version.as_str(), "node", "linux-x64"),
    ];
    let answers = node_answers(&[], &queries);
    let expected = answers["downloads"].as_array().expect("downloads array");
    for (at, (text, row, artifact)) in queries.iter().enumerate() {
        let lock: serde_json::Value = serde_json::from_str(text).expect("parse made lock");
        let architecture = if *artifact == "linux-arm64" {
            Architecture::Arm64
        } else {
            Architecture::X64
        };
        assert_eq!(architecture.lock_artifact(), *artifact);
        let mine = match download_in_lock(&lock, row, architecture) {
            Ok(release) => {
                let mut fields = serde_json::Map::new();
                fields.insert(
                    String::from("kind"),
                    serde_json::Value::String(String::from("Value")),
                );
                fields.insert(
                    String::from("release"),
                    serde_json::Value::String(release.release),
                );
                fields.insert(String::from("url"), serde_json::Value::String(release.url));
                fields.insert(
                    String::from("sha256"),
                    serde_json::Value::String(release.sha256),
                );
                serde_json::Value::Object(fields)
            }
            Err(message) => {
                let mut fields = serde_json::Map::new();
                fields.insert(
                    String::from("kind"),
                    serde_json::Value::String(String::from("Refused")),
                );
                fields.insert(String::from("message"), serde_json::Value::String(message));
                serde_json::Value::Object(fields)
            }
        };
        assert_eq!(mine, expected[at], "query at {at}");
    }
}

#[test]
fn field_refusals_keep_their_words() {
    let missing: serde_json::Value =
        serde_json::from_str(r#"{"tools": {}}"#).expect("made lock parses");
    assert_eq!(
        text_in_lock(&missing, &["tools", "node", "version"], "the node version"),
        Err(String::from(
            "the node version names no field node in chromapm.lock.json"
        ))
    );
    let scalar: serde_json::Value =
        serde_json::from_str(r#"{"tools": 7}"#).expect("made lock parses");
    assert_eq!(
        text_in_lock(&scalar, &["tools", "node", "version"], "the node version"),
        Err(String::from(
            "the node version is not an object at node in chromapm.lock.json"
        ))
    );
    let number: serde_json::Value =
        serde_json::from_str(r#"{"tools": {"node": {"version": 1}}}"#).expect("made lock parses");
    assert_eq!(
        text_in_lock(&number, &["tools", "node", "version"], "the node version"),
        Err(String::from(
            "the node version is not text in chromapm.lock.json"
        ))
    );
}
