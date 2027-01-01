//! Check captured inputs before using the current Rust toolchain or concurrent test recipe.
//!
//! The command and library read the repository lock.
//! The captured Podman arguments
//! and Containerfile must produce the original tag before we vary the toolchain.
//! Neither the new toolchain nor its expected tag comes from the tested command.
//! The gate's own recipe may change as well,
//! so the expected tag is made from the files that stand in the repository now.

use git_policy_cli_container_tests::container_image_base_image_constants::{
    LOCK_FILE_NAME,
    browserslist_data_download_path,
    browserslist_data_lock_path,
    gate_containerfile_path,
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

/// The text of one input of the gate's image.
fn input_text(path: &Path) -> String {
    return std::fs::read_to_string(path).expect("a readable build input");
}

/// The digest of the gate's image from the files captured with the cases.
fn captured_gate_digest(
    inputs: &Path,
    toolchain: &str,
) -> String {
    return gate_digest(
        input_text(inputs.join("native-test-base.Containerfile").as_path()).as_str(),
        input_text(inputs.join("browserslist-data.lock.json").as_path()).as_str(),
        input_text(inputs.join("browserslist-data-download.py").as_path()).as_str(),
        toolchain,
    );
}

/// The digest of the gate's image from the files that stand in the repository now.
fn live_gate_digest(toolchain: &str) -> String {
    return gate_digest(
        input_text(gate_containerfile_path().as_path()).as_str(),
        input_text(browserslist_data_lock_path().as_path()).as_str(),
        input_text(browserslist_data_download_path().as_path()).as_str(),
        toolchain,
    );
}

/// A gate build hashes the exact text of its recipe and its build arguments.
fn gate_digest(
    recipe: &str,
    lock: &str,
    download: &str,
    toolchain: &str,
) -> String {
    let text = format!(
        "{recipe}\nBROWSERSLIST_DATA_LOCK={lock}\nBROWSERSLIST_DATA_DOWNLOAD={download}\nRUST_TOOLCHAIN={toolchain}"
    );
    return sha256_hex(text.as_bytes());
}

/// Obtain the tag length and old digest from the captured inspection call itself.
fn recorded_suffix(
    inputs: &Path,
    records: &Value,
) -> String {
    let cases = records["cases"].as_array().expect("base image cases");
    let case = cases
        .iter()
        .find(|case| return case["name"] == "ensure-test-base-builds-absent-derived-image")
        .expect("the reference build");
    let calls = case["calls"].as_array().expect("the recorded Podman calls");
    let tag = calls
        .iter()
        .filter_map(Value::as_array)
        .flatten()
        .filter_map(Value::as_str)
        .find(|word| return word.starts_with("localhost/git-policy-native-test-base:"))
        .expect("a tagged gate image in the captured command");
    let (_, suffix) = tag
        .rsplit_once('-')
        .expect("the gate tag ends with the input digest");
    let captured = version(&inputs.join(LOCK_FILE_NAME));
    let digest = captured_gate_digest(inputs, &captured);
    assert!(
        !suffix.is_empty() && digest.starts_with(suffix),
        "the recorded arguments must reproduce {tag}"
    );
    return suffix.to_owned();
}

/// Recover the end-to-end tag from the recording independently of the command under test.
/// This build passes no extra arguments to the hash.
/// A new recipe may change the suffix alone.
fn concurrent_tags(
    inputs: &Path,
    records: &Value,
) -> (String, String) {
    let case = records["cases"]
        .as_array()
        .expect("base image cases")
        .iter()
        .find(|case| return case["name"] == "ensure-end-to-end-base-builds-absent-derived-image")
        .expect("the captured end-to-end build");
    let tag = case["result"]["value"]["tag"]
        .as_str()
        .expect("recorded build tag");
    let (prefix, suffix) = tag
        .rsplit_once('-')
        .expect("recipe digest follows the image ID");
    let recipe = "concurrent-commits.Containerfile";
    let recorded = std::fs::read(inputs.join(recipe)).expect("captured concurrent recipe");
    assert!(
        !suffix.is_empty() && sha256_hex(&recorded).starts_with(suffix),
        "the original recipe must reproduce {tag}"
    );
    let live = std::fs::read(
        repository_root()
            .join("package/git-policy/cli/e2e")
            .join(recipe),
    )
    .expect("current concurrent recipe");
    let digest = sha256_hex(&live);
    let replacement = digest
        .get(..suffix.len())
        .expect("a digest of the same length");
    return (tag.to_owned(), format!("{prefix}-{replacement}"));
}

/// Change only values derived from the live Rust lock row or the live concurrent test recipe.
/// Podman arguments,
/// return values,
/// all other tags and both streams remain compared.
pub fn using_current_toolchain(
    mut fixture: Value,
    root: &Path,
    records: &Value,
) -> Value {
    let inputs = root.join("inputs");
    let captured = version(&inputs.join(LOCK_FILE_NAME));
    let live = version(&repository_root().join(LOCK_FILE_NAME));
    let suffix = recorded_suffix(&inputs, records);
    let (old_tag, live_tag) = concurrent_tags(&inputs, records);
    let digest = live_gate_digest(&live);
    let replacement = digest
        .get(..suffix.len())
        .expect("the new digest has the same length");
    if live == captured && old_tag == live_tag && replacement == suffix {
        return fixture;
    }
    let old_argument = format!("RUST_TOOLCHAIN={captured}");
    let new_argument = format!("RUST_TOOLCHAIN={live}");
    let old_hash = format!("-{suffix}");
    let new_hash = format!("-{replacement}");
    let mut fields = vec![&mut fixture];
    while let Some(field) = fields.pop() {
        match field {
            Value::Array(items) => fields.extend(items.iter_mut()),
            Value::Object(row) => fields.extend(row.values_mut()),
            Value::String(text) if *text == old_tag => text.clone_from(&live_tag),
            Value::String(text) if *text == old_argument => text.clone_from(&new_argument),
            Value::String(text) if text.contains(&old_hash) => {
                *text = text.replace(&old_hash, &new_hash);
            }
            _ => {}
        }
    }
    return fixture;
}
