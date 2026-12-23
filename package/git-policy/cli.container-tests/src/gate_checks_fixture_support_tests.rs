//! What:
//!  Sidecar tests for the gate checks fixture support.
//! Why:
//!  Every fixture file the index names must match its recorded digest and size,
//!  or the captured corpus drifted from what the gate-checks tests assert.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! assert.equal(sha256(bytes), item.sha256); assert.equal(bytes.length, item.bytes);
//! ```

/// Import JSON values for fixture documents.
use serde_json::Value;

/// Import the crate's existing SHA-256 hex helper.
use crate::container_image_sha256::sha256_hex;
/// Import the fixture readers the digest check compares with the index.
use crate::gate_checks_fixture_support::{
    read_fixture,
    read_fixture_json,
};

/// Verify every fixture file named in `index.json` by digest and size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// assert.equal(sha256(bytes), item.sha256); assert.equal(bytes.length, item.bytes);
/// ```
#[test]
fn fixture_index_digests_match_the_committed_files() {
    let index: Value = read_fixture_json("index.json");
    let fixture_files: &Vec<Value> = index["fixtureFiles"]
        .as_array()
        .expect("fixture list is an array");
    for item in fixture_files {
        let relative: &str = item["path"].as_str().expect("fixture path is a string");
        let expected_sha: &str = item["sha256"].as_str().expect("digest is a string");
        let expected_bytes: u64 = item["bytes"].as_u64().expect("size is a number");
        let content: Vec<u8> = read_fixture(relative);
        let actual_sha: String = sha256_hex(content.as_slice());
        assert_eq!(actual_sha, expected_sha, "digest of {relative}");
        assert_eq!(content.len() as u64, expected_bytes, "size of {relative}");
    }
}
