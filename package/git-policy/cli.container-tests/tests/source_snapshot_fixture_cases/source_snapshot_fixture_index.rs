//! What:
//!  Checks the committed snapshot fixture index against every file it names.
//! Why:
//!  The corpus is the durable oracle,
//!  so a changed fixture byte or lost case must fail the replay.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assert.equal(sha256(bytes), item.sha256);
//! ```

use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
use serde_json::Value;

use crate::source_snapshot_support::{
    array,
    field,
    fixture_root,
    read_fixture,
    string,
    strings,
};

#[test]
fn fixture_index_digests_and_cases_match_committed_files() {
    let index: Value = read_fixture("index.json");
    let source: Value = read_fixture("source.json");
    assert_eq!(
        string(field(&index, "captureRevision")),
        string(field(&source, "captureRevision"))
    );
    for item in array(field(&index, "fixtures")) {
        let relative: String = string(field(item, "path"));
        let expected_sha: String = string(field(item, "sha256"));
        let expected_bytes: u64 = field(item, "bytes")
            .as_u64()
            .expect("fixture size is a number");
        let bytes: Vec<u8> = std::fs::read(fixture_root().join(&relative))
            .expect("fixture file is readable");
        assert_eq!(sha256_hex(&bytes), expected_sha, "digest of {relative}");
        assert_eq!(bytes.len() as u64, expected_bytes, "size of {relative}");
    }
    let cases = index
        .get("cases")
        .and_then(Value::as_object)
        .expect("index holds case suites");
    for (suite_name, case_names) in cases {
        let suite: Value = read_fixture(format!("{suite_name}.json").as_str());
        let actual_names: Vec<String> = array(field(&suite, "cases"))
            .iter()
            .map(|case| return string(field(case, "name")))
            .collect();
        assert_eq!(
            strings(case_names),
            actual_names,
            "case names of {suite_name}"
        );
    }
}
