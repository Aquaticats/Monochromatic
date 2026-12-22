//! Match the input that changes at a daily Rust update.
//!
//! The command and library read the repository lock. The captured Podman arguments
//! and Containerfile must produce the original tag before we vary the toolchain.
//! Neither the new toolchain nor its expected tag comes from the tested command.

use git_policy_cli_container_tests::container_image_base_image_constants::{
    LOCK_FILE_NAME,
    repository_root,
};
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;
use std::path::Path;

/// The value of Rust's lock row as recorded in a real lock file.
fn version(path: &Path) -> String {
    let bytes = std::fs::read(path).expect("the toolchain lock is readable");
    let lock: Value = serde_json::from_slice(&bytes).expect("the toolchain lock is JSON");
    return lock["tools"]["rust"]["version"]
        .as_str()
        .expect("a Rust toolchain is locked")
        .to_owned();
}

/// The captured gate build hashes the exact text of its recipe and its build arguments.
fn gate_digest(inputs: &Path, toolchain: &str) -> String {
    let read = |name: &str| return std::fs::read_to_string(inputs.join(name)).expect("captured build input");
    let recipe = read("native-test-base.Containerfile");
    let lock = read("browserslist-data.lock.json");
    let download = read("browserslist-data-download.py");
    let text = format!(
        "{recipe}\nBROWSERSLIST_DATA_LOCK={lock}\nBROWSERSLIST_DATA_DOWNLOAD={download}\nRUST_TOOLCHAIN={toolchain}"
    );
    return sha256_hex(text.as_bytes());
}

/// Obtain the tag length and old digest from the captured inspection call itself.
fn recorded_suffix(inputs: &Path, records: &Value) -> String {
    let cases = records["cases"].as_array().expect("base image cases");
    let case = cases.iter().find(|case| return case["name"] == "ensure-test-base-builds-absent-derived-image")
        .expect("the reference build");
    let calls = case["calls"].as_array().expect("the recorded Podman calls");
    let tag = calls.iter()
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(Value::as_str)
        .find(|word| return word.starts_with("localhost/git-policy-native-test-base:"))
        .expect("a tagged gate image in the captured command");
    let (_, suffix) = tag.rsplit_once('-').expect("the gate tag ends with the input digest");
    let captured = version(&inputs.join(LOCK_FILE_NAME));
    let digest = gate_digest(inputs, &captured);
    assert!(!suffix.is_empty() && digest.starts_with(suffix), "the recorded arguments must reproduce {tag}");
    return suffix.to_owned();
}

/// Change only the two values derived from the live Rust lock row in an expected transcript.
/// Podman arguments, return values, all other tags and both streams remain compared.
pub fn using_current_toolchain(mut fixture: Value, root: &Path, records: &Value) -> Value {
    let inputs = root.join("inputs");
    let captured = version(&inputs.join(LOCK_FILE_NAME));
    let live = version(&repository_root().join(LOCK_FILE_NAME));
    let suffix = recorded_suffix(&inputs, records);
    if live == captured {
        return fixture;
    }
    let digest = gate_digest(&inputs, &live);
    let replacement = digest.get(..suffix.len()).expect("the new digest has the same length");
    let old_argument = format!("RUST_TOOLCHAIN={captured}");
    let new_argument = format!("RUST_TOOLCHAIN={live}");
    let old_hash = format!("-{suffix}");
    let new_hash = format!("-{replacement}");
    let mut fields = vec![&mut fixture];
    while let Some(field) = fields.pop() {
        match field {
            Value::Array(items) => fields.extend(items.iter_mut()),
            Value::Object(row) => fields.extend(row.values_mut()),
            Value::String(text) if *text == old_argument => text.clone_from(&new_argument),
            Value::String(text) if text.contains(&old_hash) => {
                *text = text.replace(&old_hash, &new_hash);
            }
            _ => {}
        }
    }
    return fixture;
}
