//! What:
//!  Shared replay support for the captured source-move allow-list fixture cases.
//! Why:
//!  Every captured case reads its request and expected value from the committed corpus,
//!  materializes only disposable fixture folders and compares one JSON outcome.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // read cases.json and assert.deepStrictEqual(actual, expected)
//! ```

#[path = "source_move_allowlist_common.rs"]
/// Outcome,
/// JSON and disposable-folder helpers.
mod common;
#[path = "source_move_allowlist_parse.rs"]
/// Parsing helpers for the captured JSON requests.
mod parse;
#[path = "source_move_allowlist_dispatch_io.rs"]
/// Dispatch of graph,
/// reconciliation and planning requests.
mod dispatch_io;
#[path = "source_move_allowlist_dispatch.rs"]
/// Dispatch of allow-list line,
/// proof and folder requests.
mod dispatch;

/// Import JSON values for fixture reading.
use serde_json::Value;
/// Import filesystem reading for the corpus.
use std::fs;
/// Import paths for the fixture root.
use std::path::Path;
use std::path::PathBuf;
/// Import one-time initialization for the corpus cache.
use std::sync::OnceLock;

/// The root holding the committed allow-list reference corpus.
fn fixture_root() -> PathBuf {
    return Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures/source-move-allowlist");
}

/// The parsed corpus,
/// read once per test process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const corpus = JSON.parse(await readFile(path, 'utf8'));
/// ```
fn corpus() -> &'static Value {
    static CORPUS: OnceLock<Value> = OnceLock::new();
    return CORPUS.get_or_init(|| {
        let text: String = fs::read_to_string(fixture_root().join("cases.json"))
            .expect("fixture corpus is readable");
        return serde_json::from_str(&text).expect("fixture corpus is valid JSON");
    });
}

/// Run one captured case from the committed corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const one = corpus.cases.find((entry) => entry.name === caseName);
/// const temp = await mkdtemp(...);
/// await materialize(one.request, temp);
/// const actual = await outcomeOf(one.request, temp);
/// expect(actual).toEqual(one.expected);
/// ```
pub fn run_case(case_name: &str) {
    let corpus_value: &Value = corpus();
    let cases: &Vec<Value> = corpus_value["cases"]
        .as_array()
        .expect("corpus cases are a list");
    let mut found: Option<&Value> = None;
    for case in cases {
        if case["name"].as_str() == Some(case_name) {
            found = Some(case);
            break;
        }
    }
    let case: &Value = found.expect("captured case stands in the corpus");
    let request: &Value = &case["request"];
    let expected: &Value = &case["expected"];
    let temp = common::fixture_folder();
    common::materialize(request, temp.path());
    let actual: Value = dispatch::outcome_of(request, temp.path());
    assert_eq!(
        &actual,
        expected,
        "case {case_name} differs from the captured TypeScript outcome\nactual: {}\nexpected: {}",
        serde_json::to_string_pretty(&actual).expect("actual serializes"),
        serde_json::to_string_pretty(expected).expect("expected serializes")
    );
}
