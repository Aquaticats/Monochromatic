//! What:
//!  Loading and index verification for the captured remaining re-export cases.
//! Why:
//!  Every Rust test reads the committed JSON through compile-time inclusion,
//!  so it needs no host checkout path and never invokes Node at test runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const capture = JSON.parse(readFileSync('fixtures/assert-split-reexports/cases.json', 'utf8'));
//! ```

/// Import the fixture digest helper already used by this crate.
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
/// Import the shared round reading record.
use git_policy_cli_container_tests::split_placement_inputs::RoundReading;
/// Import serde JSON parsing.
use serde::Deserialize;

// The committed fixture index text.
const INDEX_TEXT: &str = include_str!("../../fixtures/assert-split-reexports/index.json");
// The committed captured case text.
const CASES_TEXT: &str = include_str!("../../fixtures/assert-split-reexports/cases.json");

/// What:
///  The committed fixture index.
/// Why:
///  The index records the source and capture revisions and the data digests.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureIndex {
    // The TypeScript source state commit.
    pub source_revision: String,
    // The capture revision commit.
    pub capture_revision: String,
    // The captured TypeScript source files.
    pub source_files: Vec<FixtureFile>,
    // The fixture data files with their digests.
    pub fixtures: Vec<FixtureFile>,
    // The number of captured cases.
    pub case_count: usize,
    // The fields normalized in the capture.
    pub normalizations: Vec<String>,
}

/// One fixture file's recorded digest and byte count.
#[derive(Debug, Deserialize)]
pub struct FixtureFile {
    // The file path relative to the fixture folder.
    pub path: String,
    // The recorded SHA-256 digest.
    pub sha256: String,
    // The recorded byte count.
    pub bytes: u64,
}

/// What:
///  The captured case document.
/// Why:
///  It carries the exact TypeScript case names and their inputs and readings.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CasesDocument {
    // The TypeScript source state commit.
    pub source_revision: String,
    // The capture revision commit.
    pub capture_revision: String,
    // The TypeScript test file the cases came from.
    pub ts_test_file: String,
    // The number of cases the document holds.
    pub case_count: usize,
    // Every captured case, in the TypeScript test's source order.
    pub cases: Vec<CapturedCase>,
}

/// One captured TypeScript test case.
#[derive(Debug, Deserialize)]
pub struct CapturedCase {
    // The exact TypeScript test name.
    pub name: String,
    // One or more round six calls the test made.
    pub readings: Vec<CapturedReading>,
}

/// One captured round six input and its full reading.
#[derive(Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum CapturedReading {
    // A three-file fixture tree read from disk.
    Tree {
        // The files written under the tree root.
        files: Vec<TreeFile>,
        // The captured round six reading.
        reading: RoundReading,
    },
    // A single file handed directly to round six.
    Text {
        // The file's whole text.
        text: String,
        // The captured round six reading.
        reading: RoundReading,
    },
}

/// One file of a captured fixture tree.
#[derive(Debug, Deserialize)]
pub struct TreeFile {
    // The file path relative to the fixture root.
    pub path: String,
    // The file's whole text.
    pub text: String,
}

/// What:
///  Parse the committed fixture index.
/// Why:
///  Its digests and revisions are checked from compile-time included text.
pub fn fixture_index() -> FixtureIndex {
    return serde_json::from_str(INDEX_TEXT).expect("fixture index is JSON");
}

/// What:
///  Parse the committed captured case document.
/// Why:
///  Every named test reads its captured input and reading from this text.
pub fn cases_document() -> CasesDocument {
    return serde_json::from_str(CASES_TEXT).expect("captured cases are JSON");
}

/// What:
///  Find one captured case by its exact TypeScript name.
/// Why:
///  Each Rust test names its TypeScript case verbatim,
///  so a renamed or missing capture fails loudly.
pub fn case_named(name: &str) -> CapturedCase {
    let document: CasesDocument = cases_document();
    for captured in document.cases {
        if captured.name == name {
            return captured;
        }
    }
    panic!("missing captured case: {name}");
}

// Whether one fixture path names the embedded case document.
fn fixture_bytes(path: &str) -> Option<&'static [u8]> {
    if path == "cases.json" {
        return Some(CASES_TEXT.as_bytes());
    }
    return None;
}

/// What:
///  Verify the fixture index digests and shape against the included files.
/// Why:
///  The committed JSON is the durable oracle only while its bytes stay fixed,
///  and the index must hash no living Markdown.
pub fn verify_fixture_index() {
    let index: FixtureIndex = fixture_index();
    let document: CasesDocument = cases_document();
    assert!(!index.source_revision.is_empty());
    assert!(!index.capture_revision.is_empty());
    assert_eq!(document.source_revision, index.source_revision);
    assert_eq!(document.capture_revision, index.capture_revision);
    assert!(!document.ts_test_file.is_empty());
    assert!(document.ts_test_file.ends_with(".ts"));
    assert_eq!(index.case_count, document.case_count);
    assert_eq!(index.case_count, document.cases.len());
    assert!(index.normalizations.is_empty());
    assert_eq!(index.fixtures.len(), 1);
    assert!(!index.source_files.is_empty());
    for entry in &index.fixtures {
        assert!(
            !entry.path.ends_with(".md"),
            "living Markdown hashed: {}",
            entry.path
        );
        let bytes: &[u8] =
            fixture_bytes(entry.path.as_str()).expect("fixture index names the embedded data file");
        assert_eq!(entry.bytes, bytes.len() as u64, "size of {}", entry.path);
        assert_eq!(sha256_hex(bytes), entry.sha256, "digest of {}", entry.path);
    }
    for (position, captured) in document.cases.iter().enumerate() {
        assert!(!captured.name.is_empty(), "case {position} names its test");
        assert!(
            !captured.readings.is_empty(),
            "case {} reads round six at least once",
            captured.name
        );
        for earlier in &document.cases[..position] {
            assert_ne!(
                earlier.name, captured.name,
                "case names are unique: {}",
                captured.name
            );
        }
    }
}
