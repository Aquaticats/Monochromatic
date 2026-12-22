//! What:
//!  Parser-to-anonymizer control for a raw mode `160000` gitlink log record.
//! Why:
//!  Constructing `ParsedCommit` directly never proved that the parser accepts Git's gitlink record
//!  and that anonymization then records its zero size without a blob lookup.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // it('records gitlinks without a blob size') over parseCommitShapeLog then anonymizeCommitShapes
//! ```

/// Import the captured input and expected reference readers.
/// What:
///     `gitlink_raw_log`,
/// `gitlink_parsed_expected` and `gitlink_trace_expected`
///     return the committed TypeScript reference bytes.
/// Why:
///     The test parses the exact captured raw log and compares both outputs with TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gitlinkRawLog, gitlinkParsedExpected, gitlinkTraceExpected } from './fixture_cases.ts';
/// ```
use super::fixture_cases::{
    gitlink_parsed_expected,
    gitlink_raw_log,
    gitlink_trace_expected,
};
/// Import the empty blob-size lookup type.
/// What:
///     `BlobSizes` is the `HashMap<String, i64>` of blob byte sizes.
/// Why:
///     An empty map proves the gitlink path never asks for a blob size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const blobSizes: ReadonlyMap<string, number> = new Map();
/// ```
use git_policy_cli_e2e::commit_shape_blob_sizes::BlobSizes;
/// Import the raw log parser under test.
/// What:
///     `parse_commit_shape_log` turns Git log text into parsed commit changes.
/// Why:
///     The control must enter through the real parser instead of building a `ParsedCommit` by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseCommitShapeLog } from './commit-shape-log-fixture.ts';
/// ```
use git_policy_cli_e2e::commit_shape_log_parser::parse_commit_shape_log;
/// Import the anonymizer and its serializer.
/// What:
///     `anonymize_commit_shapes` maps parsed changes to trace shapes and
///     `serialize_commit_shape_trace` writes the captured JSON layout.
/// Why:
///     The test compares both anonymous trace fields and exact serialized bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { anonymizeCommitShapes, serializeCommitShapeTrace } from './commit-shape-trace-fixture.ts';
/// ```
use git_policy_cli_e2e::commit_shape_trace::{
    ShapeMode,
    anonymize_commit_shapes,
    serialize_commit_shape_trace,
};

/// What:
///  Parse the captured raw gitlink log and anonymize it with no blob sizes.
/// Why:
///  A regression in parser status or mode reading,
///  or in the gitlink zero-size rule,
///  changes the trace answer or rejects the input.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commits = parseCommitShapeLog(raw);
/// expect(commits).toEqual(JSON.parse(expectedParsed));
/// expect(anonymizeCommitShapes({ commits, blobSizes: new Map(), source: 'fixture' })).toMatchObject({ commits: [{ changes: [{ mode: 'gitlink', size: 0 }] }] });
/// ```
#[test]
fn records_gitlinks_from_a_parsed_raw_log_without_a_blob_size() {
    // What: Parse the captured raw gitlink record through the real parser.
    // Why: The integration path starts at raw Git log text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commits = parseCommitShapeLog(raw);
    // ```
    let commits = parse_commit_shape_log(gitlink_raw_log())
        .expect("the captured raw gitlink log parses");
    // What: Serialize the parsed commits with the fixture's indentation and final newline.
    // Why: The TypeScript capture stores pretty JSON in the same field order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parsedText = JSON.stringify(commits, null, 2) + '\n';
    // ```
    let parsed_text: String = format!(
        "{}\n",
        serde_json::to_string_pretty(&commits).expect("parsed commits serialize as JSON")
    );
    // What: Compare the parsed output with the captured TypeScript answer.
    // Why: The parser must keep status A,
    //  mode 160000 and path sub from the raw record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(parsedText).toBe(expectedParsed);
    // ```
    assert_eq!(parsed_text, gitlink_parsed_expected());
    // What: Build an explicitly empty blob-size lookup.
    // Why: A gitlink has no blob object,
    //  so any lookup attempt is a failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const blobSizes = new Map();
    // ```
    let blob_sizes: BlobSizes = BlobSizes::new();
    // What: Anonymize the parsed commits with source text fixture.
    // Why: The mode 160000 change must record size zero without a lookup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const trace = anonymizeCommitShapes({ commits, blobSizes, source: 'fixture' });
    // ```
    let trace = anonymize_commit_shapes(commits.as_slice(), &blob_sizes, "fixture")
        .expect("a gitlink records size zero without a blob size");
    // What: Inspect the single trace change for gitlink mode and zero size.
    // Why: The captured assertion spells these fields directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(trace.commits[0].changes[0]).toMatchObject({ mode: 'gitlink', size: 0 });
    // ```
    let change = trace
        .commits
        .first()
        .and_then(|commit| {
            return commit.changes.first();
        })
        .expect("the gitlink log produces one change");
    assert_eq!(change.mode, ShapeMode::Gitlink);
    assert_eq!(change.size, 0);
    // What: Compare the serialized trace with the captured TypeScript trace.
    // Why: Mode,
    //  path ID,
    //  line counts and layout must match byte for byte.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(serializeCommitShapeTrace(trace)).toBe(expectedTrace);
    // ```
    assert_eq!(
        serialize_commit_shape_trace(&trace),
        gitlink_trace_expected()
    );
}
