//! What:
//!  Tests for the miner's limit validation.
//! Why:
//!  Every captured limit rejection fixture and the accepted boundary values stay pinned here.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit_shape_miner_options_tests.rs
//! ```

use serde_json::Value;

use crate::commit_shape_miner_options::{
    DEFAULT_COMMIT_LIMIT,
    DEFAULT_REVISION,
    parse_commit_limit,
};

/// What:
///  Read one captured fixture file.
/// Why:
///  The expected error fixtures are the oracle for the rejection name and message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected = JSON.parse(await readFile(path, 'utf8'));
/// ```
fn fixture(name: &str) -> String {
    let path: String = format!(
        "{}/fixtures/commit-shape-trace/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    return std::fs::read_to_string(path).expect("a captured fixture file is readable");
}

/// What:
///  Check each rejected `--limit` text against its captured `RangeError` fixture.
/// Why:
///  A port that accepts zero,
///  a fraction or an unsafe integer would change the miner's contract.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseLimit(raw)).toThrow(RangeError);
/// ```
#[test]
fn rejects_each_captured_bad_limit() {
    let cases: [(&str, &str); 5] = [
        ("0", "limit-0.error.json"),
        ("abc", "limit-abc.error.json"),
        ("-1", "limit-negative.error.json"),
        ("1.5", "limit-fraction.error.json"),
        ("9007199254740992", "limit-unsafe-integer.error.json"),
    ];
    for (raw, expected_name) in cases {
        let error = parse_commit_limit(raw).expect_err("a bad limit is rejected");
        let expected: Value =
            serde_json::from_str(&fixture(expected_name)).expect("the error fixture is JSON");
        assert_eq!(
            error.name(),
            expected["name"].as_str().expect("a name string")
        );
        assert_eq!(
            error.message(),
            expected["message"].as_str().expect("a message string")
        );
        assert_eq!(
            error.message(),
            format!("--limit must be a positive integer, got {raw}")
        );
    }
}

/// What:
///  Check the accepted limits and the exported defaults.
/// Why:
///  The default limit and a positive parsed limit must reach the Git command unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseLimit('4000')).toBe(4000);
/// ```
#[test]
fn accepts_positive_limits_and_defaults() {
    let default_limit: u64 = parse_commit_limit(DEFAULT_COMMIT_LIMIT).expect("4000 is positive");
    assert_eq!(default_limit, 4_000);
    assert_eq!(parse_commit_limit("1"), Ok(1));
    assert_eq!(parse_commit_limit(" 12 "), Ok(12));
    assert_eq!(parse_commit_limit("1e2"), Ok(100));
    assert_eq!(DEFAULT_REVISION, "HEAD");
    assert!(parse_commit_limit("0").is_err());
}
