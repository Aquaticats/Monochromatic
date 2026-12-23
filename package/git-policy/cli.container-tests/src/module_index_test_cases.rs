//! What:
//!  Loading and parsing of the captured module index reference corpus for the Rust tests.
//! Why:
//!  The corpus file is the durable oracle shared by the exact-equality test and the contract tests,
//!  so both read the same case names,
//!  inputs and expected records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const corpus = JSON.parse(await readFile(fixturePath, 'utf8'));
//! ```

/// Import the placement and split option records.
use crate::module_index_one_index_per_target_folder::{
    DeclaredModulePlacement,
    OneIndexPerTargetFolderOptions,
};
/// Import serialization/deserialization derives through serde for fixture records.
use serde::Deserialize;
/// Import deserialization for expected records.
use serde::de::DeserializeOwned;
/// Import JSON values for fixture records.
use serde_json::Value;
/// Import ordered maps for placements and preambles.
use std::collections::BTreeMap;
/// Import filesystem paths for the fixture directory.
use std::path::Path;

/// One captured fixture case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureCase = { name: string; operation: string; input: unknown; expected: unknown };
/// ```
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct FixtureCase {
    /// The case name.
    pub(crate) name: String,
    /// The TypeScript operation name.
    pub(crate) operation: String,
    /// The operation input record.
    pub(crate) input: Value,
    /// The expected TypeScript answer.
    pub(crate) expected: Value,
}

/// The subset of the corpus root the tests read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureCorpus = { markerWords: string; markerLines: string[]; fenceOpening: string; fenceOpeningTypographic: string; cases: FixtureCase[] };
/// ```
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct FixtureCorpus {
    /// The captured marker words.
    pub(crate) marker_words: String,
    /// The captured marker lines.
    pub(crate) marker_lines: Vec<String>,
    /// The captured plain fence opening.
    pub(crate) fence_opening: String,
    /// The captured typographic fence opening.
    pub(crate) fence_opening_typographic: String,
    /// Every captured case.
    pub(crate) cases: Vec<FixtureCase>,
}

/// The owned input of one split operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OwnedSplitInput = { text: string; folder: string; placements: Map<string, DeclaredModulePlacement>; preambles: Map<string, string[]> };
/// ```
#[derive(Debug, Clone)]
pub(crate) struct OwnedSplitInput {
    /// The old index text.
    pub(crate) text: String,
    /// The old index folder path under `src/`.
    pub(crate) folder: String,
    /// Placements keyed by module name.
    pub(crate) placements: BTreeMap<String, DeclaredModulePlacement>,
    /// Preambles keyed by target folder name.
    pub(crate) preambles: BTreeMap<String, Vec<String>>,
}

/// Lends the borrowed split options over this owned input so the real split functions can read it without copying.
impl OwnedSplitInput {
    /// Return the borrowed split options over this owned input.
    pub(crate) fn options(&self) -> OneIndexPerTargetFolderOptions<'_> {
        return OneIndexPerTargetFolderOptions {
            text: &self.text,
            folder: &self.folder,
            placements: &self.placements,
            preambles: &self.preambles,
        };
    }
}

/// Path of the captured module index corpus file.
pub(crate) fn corpus_path() -> std::path::PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/module-indexes/one-index-per-target-folder-cases.json");
}

/// Load the full captured corpus.
pub(crate) fn load_corpus() -> FixtureCorpus {
    let path = corpus_path();
    let text: String = std::fs::read_to_string(&path).expect("module index corpus is readable");
    return serde_json::from_str(&text).expect("module index corpus is valid JSON");
}

/// Find one captured case by name.
pub(crate) fn case_named(name: &str) -> FixtureCase {
    let corpus: FixtureCorpus = load_corpus();
    for fixture_case in corpus.cases {
        if fixture_case.name == name {
            return fixture_case;
        }
    }
    panic!("module index corpus lacks case '{name}'");
}

/// Deserialize one expected value into a typed record.
pub(crate) fn expected<T: DeserializeOwned>(fixture_case: &FixtureCase) -> T {
    let value: Value = fixture_case.expected.clone();
    return serde_json::from_value(value).unwrap_or_else(|error| {
        panic!(
            "expected value of '{}' is typed: {error}",
            fixture_case.name
        )
    });
}

/// Assert one actual typed record equals its expected fixture record.
pub(crate) fn assert_same<T: std::fmt::Debug + PartialEq + DeserializeOwned>(
    actual: T,
    fixture_case: &FixtureCase,
) {
    let wanted: T = expected(fixture_case);
    assert_eq!(actual, wanted, "{}", fixture_case.name);
}

/// Read one string field of a JSON object.
pub(crate) fn text_field(
    value: &Value,
    field: &str,
) -> String {
    return value[field]
        .as_str()
        .unwrap_or_else(|| panic!("field '{field}' is a string"))
        .to_string();
}

/// Read one string list field of a JSON object.
pub(crate) fn string_list(value: &Value) -> Vec<String> {
    let items: &Vec<Value> = value.as_array().expect("value is an array");
    let mut strings: Vec<String> = Vec::new();
    for item in items {
        strings.push(item.as_str().expect("array item is a string").to_string());
    }
    return strings;
}

/// Read one string list field of a JSON object.
pub(crate) fn string_list_field(
    value: &Value,
    field: &str,
) -> Vec<String> {
    return string_list(&value[field]);
}

/// Read one unsigned number field of a JSON object.
pub(crate) fn number_field(
    value: &Value,
    field: &str,
) -> usize {
    return usize::try_from(
        value[field]
            .as_u64()
            .unwrap_or_else(|| panic!("field '{field}' is a number")),
    )
    .expect("fixture number fits in usize");
}

/// Read one boolean field of a JSON object.
pub(crate) fn bool_field(
    value: &Value,
    field: &str,
) -> bool {
    return value[field]
        .as_bool()
        .unwrap_or_else(|| panic!("field '{field}' is a boolean"));
}

/// Read an optional string field of a JSON object.
pub(crate) fn optional_field(
    value: &Value,
    field: &str,
) -> Option<String> {
    let field_value: &Value = &value[field];
    if field_value.is_null() {
        return None;
    }
    return Some(
        field_value
            .as_str()
            .unwrap_or_else(|| panic!("field '{field}' is a string or null"))
            .to_string(),
    );
}

/// Read the placements array of one fixture input.
pub(crate) fn placements_from_value(value: &Value) -> BTreeMap<String, DeclaredModulePlacement> {
    let entries: &Vec<Value> = value.as_array().expect("placements are an array");
    let mut placements: BTreeMap<String, DeclaredModulePlacement> = BTreeMap::new();
    for entry in entries {
        let module: String = text_field(entry, "module");
        let placement: DeclaredModulePlacement = DeclaredModulePlacement {
            target_folder: text_field(entry, "targetFolder"),
            target_module: text_field(entry, "targetModule"),
            module_path: optional_field(entry, "modulePath"),
            a_folder_of_its_own: bool_field(entry, "aFolderOfItsOwn"),
        };
        placements.insert(module, placement);
    }
    return placements;
}

/// Read the preambles array of one fixture input.
pub(crate) fn preambles_from_value(value: &Value) -> BTreeMap<String, Vec<String>> {
    let entries: &Vec<Value> = value.as_array().expect("preambles are an array");
    let mut preambles: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for entry in entries {
        preambles.insert(
            text_field(entry, "targetFolder"),
            string_list_field(entry, "lines"),
        );
    }
    return preambles;
}

/// Build the owned split input from one fixture input record.
pub(crate) fn split_input_of(fixture_case: &FixtureCase) -> OwnedSplitInput {
    let input: &Value = &fixture_case.input;
    return OwnedSplitInput {
        text: input
            .get("text")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        folder: text_field(input, "folder"),
        placements: placements_from_value(&input["placements"]),
        preambles: preambles_from_value(&input["preambles"]),
    };
}
