//! What:
//!  Tests for the Git log parser.
//! Why:
//!  The captured parsed fixture and every captured rejection fixture are checked byte for byte,
//!  plus the copy and empty-commit branches no real toy capture contains.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // commit_shape_log_parser_tests.rs
//! ```

use serde_json::Value;

use crate::commit_shape_log_parser::{
    LineCount,
    ParsedCommit,
    RawChangeStatus,
    parse_commit_shape_log,
};

/// What:
///  Read one captured fixture file.
/// Why:
///  The durable oracle is the fixture directory captured from the TypeScript reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = await readFile(new URL(path, import.meta.url), 'utf8');
/// ```
fn fixture(name: &str) -> String {
    let path: String = format!(
        "{}/fixtures/commit-shape-trace/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    return std::fs::read_to_string(path).expect("a captured fixture file is readable");
}

/// What:
///  Read the expected error name and message of a rejected parser case.
/// Why:
///  Each rejected `.input` is paired with one `.error.json` fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const expected = JSON.parse(await readFile(`${fixtures}/${name}.error.json`, 'utf8'));
/// ```
fn expected_error(name: &str) -> Value {
    return serde_json::from_str(&fixture(name)).expect("an error fixture is JSON");
}

/// What:
///  Check the parser on the real toy log and the empty log.
/// Why:
///  The captured parsed JSON pins field names,
///  field order and the binary,
///  rename,
///  deletion and type-change records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(JSON.stringify(parseCommitShapeLog(raw), null, 2) + '\n').toBe(expected);
/// ```
#[test]
fn parses_the_captured_toy_log_and_empty_log() {
    let raw: String = fixture("toy-repository.raw-log.input");
    let commits: Vec<ParsedCommit> = parse_commit_shape_log(&raw).expect("the captured log parses");
    let parsed_text: String = format!(
        "{}\n",
        serde_json::to_string_pretty(&commits).expect("parsed commits serialize as JSON")
    );
    assert_eq!(parsed_text, fixture("toy-repository.parsed.json"));
    let empty: Vec<ParsedCommit> =
        parse_commit_shape_log(&fixture("log-empty.input")).expect("empty text has no commits");
    assert_eq!(empty.len(), 0);
    let empty_text: String = format!(
        "{}\n",
        serde_json::to_string_pretty(&empty).expect("an empty commit list serializes as JSON")
    );
    assert_eq!(empty_text, fixture("log-empty.parsed.json"));
}

/// What:
///  Check every captured parser rejection against its error fixture.
/// Why:
///  Marker,
///  status,
///  header,
///  truncation,
///  numstat and pairing failures must keep the reference messages.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(() => parseCommitShapeLog(input)).toThrow(CommitShapeLogError);
/// ```
#[test]
fn rejects_each_captured_malformed_log_with_its_message() {
    let cases: [&str; 10] = [
        "log-malformed-header",
        "log-unknown-status",
        "log-markerless",
        "log-truncated-raw",
        "log-truncated-rename",
        "log-malformed-numstat",
        "log-noncount-numstat",
        "log-truncated-numstat-rename",
        "log-unpaired-numstat",
        "log-raw-count-mismatch",
    ];
    for case in cases {
        let input: String = fixture(&format!("{case}.input"));
        let error = parse_commit_shape_log(&input).expect_err("the malformed log is rejected");
        let expected: Value = expected_error(&format!("{case}.error.json"));
        assert_eq!(
            error.name(),
            expected["name"].as_str().expect("a name string")
        );
        assert_eq!(
            error.message(),
            expected["message"].as_str().expect("a message string")
        );
    }
}

/// What:
///  Check copy records and a commit record with no changes.
/// Why:
///  Real Git emits copies only with copy detection,
///  and empty commits carry no raw or numstat tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseCommitShapeLog(copyText)[0].changes[0].status).toBe('C');
/// ```
#[test]
fn parses_copy_records_and_empty_change_commits() {
    let a: String = "a".repeat(40);
    let b: String = "b".repeat(40);
    let copy_text: String = format!(
        "\u{1e}commit\u{0}\n:100644 100644 {a} {b} C075\u{0}src/from.ts\u{0}src/to.ts\u{0}1\t1\t\u{0}src/from.ts\u{0}src/to.ts\u{0}"
    );
    let commits: Vec<ParsedCommit> =
        parse_commit_shape_log(&copy_text).expect("a copy record parses");
    assert_eq!(commits.len(), 1);
    let change = commits
        .first()
        .and_then(|commit| {
            return commit.changes.first();
        })
        .expect("one change");
    assert_eq!(change.status, RawChangeStatus::C);
    assert_eq!(change.from_path.as_deref(), Some("src/from.ts"));
    assert_eq!(change.path, "src/to.ts");
    assert_eq!(change.added, LineCount::Lines(1));
    assert_eq!(change.deleted, 1);
    let empty_commit: Vec<ParsedCommit> =
        parse_commit_shape_log("\u{1e}commit\u{0}").expect("a commit with no changes parses");
    assert_eq!(empty_commit.len(), 1);
    assert_eq!(
        empty_commit.first().map(|commit| {
            return commit.changes.len();
        }),
        Some(0)
    );
}

/// What:
///  Check a rename record whose numstat line carries nonzero line counts.
/// Why:
///  The captured toy rename has zero counts,
///  so a regression that drops or zeroes a rename's numstat pair would pass it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(parseCommitShapeLog(logText)[0].changes[0]).toMatchObject({ status: 'R', added: 1, deleted: 1 });
/// ```
#[test]
fn keeps_nonzero_added_and_deleted_counts_on_a_rename_record() {
    let a: String = "a".repeat(40);
    let d: String = "d".repeat(40);
    let text: String = format!(
        "\u{1e}commit\u{0}\n:100644 100644 {a} {d} R087\u{0}src/one.ts\u{0}src/two.ts\u{0}1\t1\t\u{0}src/one.ts\u{0}src/two.ts\u{0}"
    );
    let commits: Vec<ParsedCommit> =
        parse_commit_shape_log(&text).expect("the rename record parses");
    assert_eq!(commits.len(), 1);
    let change = commits
        .first()
        .and_then(|commit| {
            return commit.changes.first();
        })
        .expect("one change");
    assert_eq!(change.status, RawChangeStatus::R);
    assert_eq!(change.from_path.as_deref(), Some("src/one.ts"));
    assert_eq!(change.path, "src/two.ts");
    assert_eq!(change.added, LineCount::Lines(1));
    assert_eq!(change.deleted, 1);
}

/// What:
///  Check numstat lines with extra tabs and binary markers.
/// Why:
///  JavaScript destructuring ignores fields after the third,
///  and a binary numstat line records zero deleted lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(change.added).toBe('binary');
/// ```
#[test]
fn keeps_binary_counts_and_extra_tab_fields() {
    let a: String = "a".repeat(40);
    let zero: String = "0".repeat(40);
    let text: String = format!(
        "\u{1e}commit\u{0}\n:000000 100644 {zero} {a} A\u{0}name.ts\u{0}-\t-\tname.ts\textra\u{0}"
    );
    let commits: Vec<ParsedCommit> = parse_commit_shape_log(&text).expect("the record parses");
    let change = commits
        .first()
        .and_then(|commit| {
            return commit.changes.first();
        })
        .expect("one change");
    assert_eq!(change.added, LineCount::Binary);
    assert_eq!(change.deleted, 0);
    assert_eq!(change.status, RawChangeStatus::A);
}
