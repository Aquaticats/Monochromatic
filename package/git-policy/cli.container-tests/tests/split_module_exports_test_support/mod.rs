//! What:
//!  Loading,
//!  typed records and replay helpers for the captured split module export cases.
//! Why:
//!  Every Rust test reads the committed JSON through compile-time inclusion,
//!  so it needs no host checkout path and never invokes Node at test runtime.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const capture = JSON.parse(readFileSync('fixtures/split-module-exports/cases/named-tests.json', 'utf8'));
//! ```

/// Import the fixture digest helper already used by this crate.
use git_policy_cli_container_tests::container_image_sha256::sha256_hex;
/// Import the module shape record from the ported inline module reader.
use git_policy_cli_container_tests::split_module_exports_inline_modules_in_a_text::ModuleShape;
/// Import serde JSON parsing.
use serde::Deserialize;

// The committed fixture index text.
const INDEX_TEXT: &str = include_str!("../../fixtures/split-module-exports/index.json");
// The committed named test capture text.
const NAMED_TESTS_TEXT: &str =
    include_str!("../../fixtures/split-module-exports/cases/named-tests.json");
// The committed extra case capture text.
const EXTRA_CASES_TEXT: &str =
    include_str!("../../fixtures/split-module-exports/cases/extra-cases.json");

/// One fixture file's recorded digest and byte count.
#[derive(Debug, Deserialize)]
pub struct FixtureDigest {
    // The fixture path relative to the fixture folder.
    pub path: String,
    // The recorded SHA-256 digest.
    pub sha256: String,
    // The recorded byte count.
    pub bytes: u64,
}

/// The committed fixture index.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FixtureIndex {
    // The TypeScript source state commit.
    pub source_revision: String,
    // The capture revision commit.
    pub capture_revision: String,
    // The fixture data files with their digests.
    pub fixtures: Vec<FixtureDigest>,
    // The number of named test cases.
    pub named_tests: usize,
    // The number of extra cases.
    pub extra_cases: usize,
    // The fields normalized in the capture.
    pub normalizations: Vec<String>,
}

/// One text input record.
#[derive(Debug, Deserialize)]
pub struct TextInput {
    // The source text.
    pub text: String,
}

/// One re-export path call's input record.
#[derive(Debug, Deserialize)]
pub struct ReExportInput {
    // The blanked code text.
    pub code: String,
    // The place just after the statement's `use`.
    pub at: usize,
    // The bracket the statement stands in.
    pub enclosing: isize,
    // The inline module shape of that code.
    pub shape: ModuleShape,
}

/// How many files one round reading reported and their noun.
#[derive(Debug, Deserialize)]
pub struct RoundReadCount {
    // The counted files.
    pub count: usize,
    // The noun phrase the reading uses.
    pub noun: String,
}

/// One captured round 6 reading.
#[derive(Debug, Deserialize)]
pub struct RoundReading {
    // The round number.
    pub number: u32,
    // The round name.
    pub round: String,
    // Whether the round is done.
    pub done: bool,
    // The counted files.
    pub read: RoundReadCount,
    // The printed reason sentence.
    pub reason: String,
}

/// One captured call made by the assigned TypeScript suite.
#[derive(Debug, Deserialize)]
#[serde(tag = "function")]
pub enum CapturedCall {
    // One blanking call.
    #[serde(rename = "textOutsideItsCommentsAndLiterals")]
    TextOutside {
        // The input text.
        input: TextInput,
        // The blanked code output.
        output: String,
    },
    // One module shape call.
    #[serde(rename = "moduleShapeOf")]
    ModuleShape {
        // The input text.
        input: TextInput,
        // The shape output.
        output: ModuleShape,
    },
    // One re-export path call.
    #[serde(rename = "reExportsANameOfAnInlineModule")]
    ReExport {
        // The call input.
        input: ReExportInput,
        // The boolean result.
        output: bool,
    },
    // One round 6 reading.
    #[serde(rename = "roundSix")]
    RoundSix {
        // The round reading output.
        output: RoundReading,
    },
}

/// One named test and every captured call it made.
#[derive(Debug, Deserialize)]
pub struct NamedTest {
    // The exact TypeScript test name.
    pub name: String,
    // The calls in capture order.
    pub calls: Vec<CapturedCall>,
}

/// The named test capture document.
#[derive(Debug, Deserialize)]
pub struct NamedTestsDocument {
    // Every named test.
    pub tests: Vec<NamedTest>,
}

/// One extra module shape case.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShapeCase {
    // The case name.
    pub name: String,
    // The input text.
    pub text: String,
    // The expected shape.
    pub shape: ModuleShape,
}

/// One extra re-export path case.
#[derive(Debug, Deserialize)]
pub struct ReExportCase {
    // The case name.
    pub name: String,
    // The blanked code text.
    pub code: String,
    // The place just after the statement's `use`.
    pub at: usize,
    // The bracket the statement stands in.
    pub enclosing: isize,
    // The inline module shape of that code.
    pub shape: ModuleShape,
    // The expected result.
    pub result: bool,
}

/// One extra blanking case.
#[derive(Debug, Deserialize)]
pub struct TextOutsideCase {
    // The case name.
    pub name: String,
    // The input text.
    pub text: String,
    // The expected blanked code.
    pub code: String,
}

/// The extra case capture document.
#[derive(Debug, Deserialize)]
pub struct ExtraCasesDocument {
    // Extra module shape cases.
    #[serde(rename = "moduleShapeOf")]
    pub module_shape_of: Vec<ShapeCase>,
    // Extra re-export path cases.
    #[serde(rename = "reExportsANameOfAnInlineModule")]
    pub re_exports: Vec<ReExportCase>,
    // Extra blanking cases.
    #[serde(rename = "textOutsideItsCommentsAndLiterals")]
    pub text_outside: Vec<TextOutsideCase>,
}

/// Parse the committed fixture index.
pub fn fixture_index() -> FixtureIndex {
    return serde_json::from_str(INDEX_TEXT).expect("fixture index is JSON");
}

/// Parse the committed named test document.
pub fn named_tests_document() -> NamedTestsDocument {
    return serde_json::from_str(NAMED_TESTS_TEXT).expect("named test capture is JSON");
}

/// Parse the committed extra case document.
pub fn extra_cases_document() -> ExtraCasesDocument {
    return serde_json::from_str(EXTRA_CASES_TEXT).expect("extra case capture is JSON");
}

/// Find one named captured test by its exact TypeScript name.
pub fn named_case(name: &str) -> NamedTest {
    let document: NamedTestsDocument = named_tests_document();
    for test in document.tests {
        if test.name == name {
            return test;
        }
    }
    panic!("missing named capture case: {name}");
}

/// Whether one fixture path names the embedded named test document.
pub fn fixture_bytes(path: &str) -> Option<&'static [u8]> {
    if path == "cases/named-tests.json" {
        return Some(NAMED_TESTS_TEXT.as_bytes());
    }
    if path == "cases/extra-cases.json" {
        return Some(EXTRA_CASES_TEXT.as_bytes());
    }
    return None;
}

/// Verify the fixture index digests against the compile-time included files.
pub fn verify_fixture_index() {
    let index: FixtureIndex = fixture_index();
    let named: NamedTestsDocument = named_tests_document();
    let extra: ExtraCasesDocument = extra_cases_document();
    assert!(!index.source_revision.is_empty());
    assert!(!index.capture_revision.is_empty());
    assert_eq!(index.named_tests, named.tests.len());
    assert_eq!(
        index.extra_cases,
        extra.module_shape_of.len() + extra.re_exports.len() + extra.text_outside.len()
    );
    assert!(index.normalizations.is_empty());
    assert_eq!(index.fixtures.len(), 2);
    for entry in &index.fixtures {
        let bytes: &[u8] =
            fixture_bytes(&entry.path).expect("fixture index names only embedded data files");
        assert_eq!(entry.bytes, bytes.len() as u64, "size of {}", entry.path);
        assert_eq!(sha256_hex(bytes), entry.sha256, "digest of {}", entry.path);
    }
}
