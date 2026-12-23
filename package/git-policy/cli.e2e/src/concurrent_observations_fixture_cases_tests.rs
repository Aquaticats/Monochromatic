//! What:
//!  Sidecar tests for the committed concurrent observation reference corpus.
//! Why:
//!  The reference corpus is the oracle,
//!  so a test must keep its provenance and operation coverage explicit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(fixture.cases.length).toBeGreaterThan(0)
//! ```

/// Import the typed corpus document and its loader.
use crate::concurrent_observations_fixture_cases::{
    FixtureDocument,
    load_fixture,
};

/// What:
///  Verify the fixture names its source revision,
///  captured files and normalization limits.
/// Why:
///  The reference corpus is the oracle and must keep its provenance explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixture.cases.length).toBeGreaterThan(0)
/// ```
#[test]
fn fixture_corpus_records_source_and_operations() {
    let document: FixtureDocument = load_fixture();
    assert_eq!(document.schema_version, 1, "fixture schema version");
    assert!(
        !document.source.revision.is_empty(),
        "fixture source revision"
    );
    assert_eq!(document.source.files.len(), 4, "captured source files");
    assert!(!document.source.node.is_empty(), "fixture Node version");
    assert!(!document.source.git.is_empty(), "fixture Git version");
    assert!(
        !document.normalization.fields.is_empty(),
        "normalized fields"
    );
    assert!(
        !document.normalization.note.is_empty(),
        "normalization note"
    );
    assert!(!document.cases.is_empty(), "captured cases exist");
    let operations: [&str; 8] = [
        "findLeftovers",
        "findStagedDifferences",
        "findAmendedPublished",
        "acceptableContents",
        "laterCaptureContents",
        "settledPushRecords",
        "observeAttempt",
        "observeRun",
    ];
    for operation in operations {
        let found: bool = document
            .cases
            .iter()
            .any(|case| return case.operation.as_str() == operation);
        assert!(found, "fixture has a case for {operation}");
    }
}
