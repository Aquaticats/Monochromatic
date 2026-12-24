//! What:
//!  Typed readers and normalizers for the committed service-death workload fixtures.
//! Why:
//!  Tests replay the captured TypeScript options,
//!  expectations,
//!  ledgers and rejection rows without untyped branch logic.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync('fixtures/workload-service-death/repository_options.json', 'utf8'))
//! ```

/// What:
/// `HookEvent` is the enum of hook events a captured `hookEvents` word converts to;
/// its sibling `RepositoryHookMode` picks the mode rather than one event.
/// Why:
/// the option parser converts each captured hook event word through it.
use crate::commit_helper_hook_program::HookEvent;
/// What:
/// `CapturedBytes` is the newtype that reads the Node Buffer wire shape (a list of byte numbers);
/// its sibling `Vec<u8>` would not read the captured JSON shape.
/// Why:
/// each captured seed file carries its bytes in that shape.
use crate::concurrent_report_ledger_model::CapturedBytes;
/// What:
/// `RepositoryOptions`,
/// `RepositoryHookMode`,
/// `RepositoryHooks`,
/// `RepositoryWorktree` and `SeedFile`
/// are the live repository option record and its hook mode,
/// hook words,
/// worktree words and seed files;
/// their sibling the captured raw JSON stays untyped.
/// Why:
/// the fixture parser turns the captured options JSON into this live model.
use crate::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryOptions,
    RepositoryWorktree,
    SeedFile,
};
/// What:
/// `ExpectedSnapshot` is the normalized ledger snapshot comparison record;
/// its sibling a raw snapshot would keep absolute roots and timing fields.
/// Why:
/// the fixture normalizer turns captured and actual ledgers into this record to compare.
use crate::concurrent_worker_test_support::ExpectedSnapshot;
/// What:
/// `Value` is an owned JSON tree (null,
/// bool,
/// number,
/// string,
/// array or object);
/// its sibling a typed record would need one structure per fixture shape.
/// Why:
/// the committed fixture files are read field by field from this JSON tree.
use serde_json::Value;

/// Read the committed repository-options fixture.
pub(crate) fn repository_options_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/workload-service-death/repository_options.json"
    ))
    .expect("the service-death repository options fixture is JSON");
}

/// Read the committed workload-cases fixture.
pub(crate) fn workload_cases_fixture() -> Value {
    return serde_json::from_str(include_str!(
        "../fixtures/workload-service-death/workload_cases.json"
    ))
    .expect("the service-death workload cases fixture is JSON");
}

/// Parse one captured repository options object into the live model.
pub(crate) fn parse_options(value: &Value) -> RepositoryOptions {
    let worktree_word: &str = value["worktree"]
        .as_str()
        .expect("captured worktree is text");
    let hooks_word: &str = value["hooks"].as_str().expect("captured hooks are text");
    let mut hook_events: Vec<HookEvent> = Vec::new();
    for word in value["hookEvents"]
        .as_array()
        .expect("captured hookEvents is a list")
    {
        let text: &str = word.as_str().expect("captured hook event is text");
        hook_events.push(HookEvent::from_word(text).expect("captured hook event word is known"));
    }
    let hook_mode: Option<RepositoryHookMode> = match value.get("hookMode") {
        Some(item) if !item.is_null() => Some(RepositoryHookMode::LintStaged),
        _ => None,
    };
    let editor_trailer: Option<bool> = match value.get("editorTrailer") {
        Some(item) if !item.is_null() => Some(item.as_bool().expect("editorTrailer is boolean")),
        _ => None,
    };
    let after_commit_records: Option<bool> = match value.get("afterCommitRecords") {
        Some(item) if !item.is_null() => {
            Some(item.as_bool().expect("afterCommitRecords is boolean"))
        }
        _ => None,
    };
    let mut seed_files: Vec<SeedFile> = Vec::new();
    for row in value["seedFiles"]
        .as_array()
        .expect("captured seedFiles is a list")
    {
        let path: String = row["path"]
            .as_str()
            .expect("captured seed path is text")
            .to_owned();
        let bytes: CapturedBytes =
            serde_json::from_value(row["bytes"].clone()).expect("captured seed bytes are a Buffer");
        seed_files.push(SeedFile {
            path,
            bytes: bytes.0,
        });
    }
    return RepositoryOptions {
        worktree: RepositoryWorktree::from_word(worktree_word)
            .expect("captured worktree word is known"),
        hooks: RepositoryHooks::from_word(hooks_word).expect("captured hooks word is known"),
        hook_events,
        hook_mode,
        signing: value["signing"]
            .as_bool()
            .expect("captured signing is boolean"),
        editor_trailer,
        after_commit_records,
        seed_files,
    };
}

/// Replace the temporary root in text with the fixture token.
pub(crate) fn normalized_root_text(
    text: &str,
    root: &std::path::Path,
) -> String {
    return crate::concurrent_worker_test_support::normalize_root(text, root);
}

/// Normalize one actual expectation list into the captured JSON shape.
pub(crate) fn normalized_expectations(
    expectations: &crate::concurrent_catalog_scenario_types::Expectations
) -> Value {
    let mut value: Value =
        serde_json::to_value(expectations).expect("expectations serialize as JSON");
    if let Value::Array(items) = &mut value {
        for item in items {
            if let Some(detail) = item.get_mut("detail")
                && let Value::String(text) = detail
            {
                *text = normalize_elapsed(text.as_str());
            }
        }
    }
    return value;
}

/// Replace the dynamic elapsed milliseconds before ` ms after the kill`.
pub(crate) fn normalize_elapsed(text: &str) -> String {
    let marker: &str = " ms after the kill";
    let Some(end) = text.find(marker) else {
        return text.to_owned();
    };
    let mut start: usize = end;
    let bytes: &[u8] = text.as_bytes();
    while start > 0 && bytes[start - 1].is_ascii_digit() {
        start -= 1;
    }
    return format!("{}<elapsed>{}", &text[..start], &text[end..]);
}

/// Normalize one ledger snapshot into the captured sorted shape.
pub(crate) fn normalized_ledger(
    ledger: &crate::concurrent_report_ledger::WorkloadLedger
) -> ExpectedSnapshot {
    let mut snapshot: ExpectedSnapshot =
        crate::concurrent_worker_test_support::normalized_snapshot(&ledger.snapshot());
    snapshot
        .attempts
        .sort_by(|left, right| return left.label.cmp(&right.label));
    snapshot
        .auxiliaries
        .sort_by(|left, right| return left.label.cmp(&right.label));
    return snapshot;
}

/// Compare one accepted case's ledger snapshot with the capture.
pub(crate) fn assert_ledger_matches(
    name: &str,
    ledger: &crate::concurrent_report_ledger::WorkloadLedger,
    expected: &Value,
) {
    let expected_snapshot: ExpectedSnapshot =
        serde_json::from_value(expected.clone()).expect("captured ledger snapshot parses");
    let actual_snapshot: ExpectedSnapshot = normalized_ledger(ledger);
    assert_eq!(actual_snapshot, expected_snapshot, "{name} ledger");
}

/// Return the captured repository options of one scenario and seed.
pub(crate) fn captured_options_for(
    scenario: &str,
    seed: u32,
) -> RepositoryOptions {
    let root: Value = repository_options_fixture();
    for case in root["cases"]
        .as_array()
        .expect("repository option cases are a list")
    {
        let case_seed: u32 = u32::try_from(case["seed"].as_u64().expect("option seed is unsigned"))
            .expect("option seed fits u32");
        let name: &str = case["definition"]["name"]
            .as_str()
            .expect("option case names its scenario");
        if case_seed == seed && name == scenario {
            return parse_options(&case["options"]);
        }
    }
    panic!("no captured repository options for {scenario} seed {seed}");
}

/// Build one normalized invocation value list for comparison.
pub(crate) fn invocations_value(args: &[Vec<String>]) -> Value {
    let mut entries: Vec<Value> = Vec::new();
    for invocation in args {
        let mut fields = serde_json::Map::new();
        let words: Vec<Value> = invocation.iter().cloned().map(Value::String).collect();
        fields.insert(String::from("args"), Value::Array(words));
        entries.push(Value::Object(fields));
    }
    entries.sort_by(|left, right| {
        return serde_json::to_string(left)
            .unwrap_or_default()
            .cmp(&serde_json::to_string(right).unwrap_or_default());
    });
    return Value::Array(entries);
}
