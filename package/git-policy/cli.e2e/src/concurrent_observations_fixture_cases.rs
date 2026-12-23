//! What:
//!  Typed loading of the committed concurrent observation reference corpus.
//! Why:
//!  Each observation test replays the captured external reads,
//!  inputs and expected values without duplicating fixture parsing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(readFileSync('fixtures/concurrent-observations/observation_cases.json', 'utf8'))
//! ```

/// Import filesystem and path helpers for fixture materialization.
/// What:
///     `fs` creates disposable work-record trees and `Path` and `PathBuf` locate them.
/// Why:
///     Settled push-record cases read real files under a fresh temporary Git directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir, writeFile } from 'node:fs/promises';
/// import { join } from 'node:path';
/// ```
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// Import ordered maps for fixture read tables and record counts.
/// What:
///     `BTreeMap` stores captured reads keyed by their call identity.
/// Why:
///     Fixture JSON objects become deterministic lookup tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, T>
/// ```
use std::collections::BTreeMap;

/// Import serialization traits for fixture and result records.
/// What:
///     `Deserialize` reads fixture JSON and `Serialize` converts Rust results to JSON values.
/// Why:
///     Expected values are compared semantically as JSON values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse; JSON.stringify
/// ```
use serde::{
    Deserialize,
    Serialize,
};
/// What:
///  `Value` is `serde_json`'s tree for any JSON value,
///  with `Object`,
///  `Array`,
///  `String`,
///  `Number`,
///  `Bool` and `Null` variants.
///  Its sibling is the typed `Deserialize` above,
///  which refuses a value the type does not describe.
/// Why:
///  the custom deserializer below reads one captured field into this tree first,
///  then feeds it to the typed columns of the fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const value: unknown = JSON.parse(text);
/// ```
use serde_json::Value;

/// Import the shared ledger records and mutable ledger.
/// What:
///     `AttemptRecord`,
///     `AuxiliaryRecord`,
///     `CapturedBytes`,
///     `CapturedPath`,
///     `ProcessOutcome` and `WorkloadLedger` rebuild captured ledger inputs.
/// Why:
///     Tests feed the same shared ledger types the observation modules consume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { createLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::{
    WorkloadLedger,
    create_ledger,
};
/// What:
///  These five types are the shared ledger records the captured fixture document deserialises into:
///  `AttemptRecord` one finished attempt,
///  `AuxiliaryRecord` one finished auxiliary command,
///  `ProcessOutcome` a settled child's exit code,
///  signal,
///  streams and duration,
///  and `CapturedBytes` and `CapturedPath` the fixture's byte and path columns.
///  Its sibling `WorkloadLedger` above is the mutable ledger they are added to.
/// Why:
///  the fixture cases below deserialise the captured JSON into these types and feed
///  them to the observation modules unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord, CapturedBytes, CapturedPath, ProcessOutcome } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptRecord,
    AuxiliaryRecord,
    CapturedBytes,
    CapturedPath,
    ProcessOutcome,
};

/// Import the repository boundary records.
/// What:
///     `HistoryCommit` and `ScenarioRepository` are fixture repository and history inputs.
/// Why:
///     Test cases deserialize the same repository shape the read trait receives.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HistoryCommit } from './git-read-fixture.ts';
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit,
    ScenarioRepository,
};

/// The committed fixture JSON text.
/// What:
///     `observation_cases.json` is embedded at compile time.
/// Why:
///     Tests read the durable reference corpus without touching the working directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync('fixtures/concurrent-observations/observation_cases.json', 'utf8')
/// ```
const FIXTURE_TEXT: &str =
    include_str!("../fixtures/concurrent-observations/observation_cases.json");

/// What:
///  Source revision and runtime versions recorded in the corpus.
/// Why:
///  Tests verify the oracle names the TypeScript files and commit it came from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureSource = { revision: string; files: string[]; node: string; git: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureSource {
    /// Source commit of the TypeScript modules.
    pub revision: String,
    /// TypeScript files captured into the corpus.
    pub files: Vec<String>,
    /// Node runtime version used for capture.
    pub node: String,
    /// Git version used for capture.
    pub git: String,
}

/// What:
///  Normalization limits recorded in the corpus.
/// Why:
///  Tests verify the corpus states which fields were normalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureNormalization = { fields: string[]; note: string };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureNormalization {
    /// Field names or values that were normalized.
    pub fields: Vec<String>,
    /// Explanation of the normalization limits.
    pub note: String,
}

/// What:
///  One operation input's ledger entries in fixture order.
/// Why:
///  Replaying ledger operations rebuilds the same snapshot the TypeScript run recorded.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { worktreeEntries: CapturedPath[]; stagedEntries: { path: string; staged: boolean }[]; attempts: AttemptRecord[]; auxiliaries: AuxiliaryRecord[] }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct LedgerInput {
    /// Worktree writes in recorded order.
    worktree_entries: Vec<CapturedPath>,
    /// Deliberate staging changes in recorded order.
    staged_entries: Vec<StagedEntry>,
    /// Finished attempts in completion order.
    attempts: Vec<AttemptRecord>,
    /// Finished auxiliary commands in completion order.
    auxiliaries: Vec<AuxiliaryRecord>,
}

/// What:
///  One deliberate staging change for a path.
/// Why:
///  Ledger snapshots record both marking and clearing staging.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; staged: boolean }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct StagedEntry {
    /// Repository path.
    path: String,
    /// Whether the path is deliberately left staged.
    staged: bool,
}

/// What:
///  One captured read result from the fixture corpus.
/// Why:
///  The replay trait returns captured success values or rejection text unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: T } | { error: string }
/// ```
#[derive(Clone, Debug)]
pub enum CapturedResult<T> {
    /// Successful read value.
    Ok {
        /// Captured successful value.
        ok: T,
    },
    /// Rejected read with normalized error text.
    Error {
        /// Normalized boundary error text.
        error: String,
    },
}

/// Deserialize one captured result by checking which key is present.
/// What:
///     `ok` marks a success even when its value is null,
///     and `error` marks a normalized rejection.
/// Why:
///     Untagged enum deserialization would treat a missing optional `ok` as success.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if ('ok' in value) return { ok: value.ok }; if ('error' in value) throw new Error(value.error);
/// ```
impl<'de, T: serde::de::DeserializeOwned> Deserialize<'de> for CapturedResult<T> {
    /// What:
    ///  Decode a JSON object that has either `ok` or `error`.
    /// Why:
    ///  Presence of the key decides the variant before the payload is decoded.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const fields = JSON.parse(text);
    /// ```
    fn deserialize<DeserializerValue>(
        deserializer: DeserializerValue
    ) -> Result<Self, DeserializerValue::Error>
    where
        DeserializerValue: serde::Deserializer<'de>,
    {
        // What: Read the object as a JSON value so field presence is visible.
        // Why: A present null ok is a success while a missing ok with error is a rejection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const value = await deserializeValue(deserializer);
        // ```
        let value: Value = Value::deserialize(deserializer)?;
        let fields = value.as_object().ok_or_else(|| {
            return serde::de::Error::custom("captured result must be a JSON object");
        })?;
        if let Some(ok_value) = fields.get("ok") {
            let ok: T =
                serde_json::from_value(ok_value.clone()).map_err(serde::de::Error::custom)?;
            return Ok(Self::Ok {
                ok,
            });
        }
        if let Some(error_value) = fields.get("error") {
            let error: String =
                serde_json::from_value(error_value.clone()).map_err(serde::de::Error::custom)?;
            return Ok(Self::Error {
                error,
            });
        }
        return Err(serde::de::Error::custom(
            "captured result must hold ok or error",
        ));
    }
}

/// What:
///  One captured merge outcome for fixture replay.
/// Why:
///  Merge results are matched by byte inputs instead of a positional queue.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { kind: 'merged'; bytes: Buffer } | { kind: 'conflict' }
/// ```
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum FixtureMergeOutcome {
    /// Clean merged bytes.
    Merged {
        /// Exact merged bytes in Buffer wire shape.
        bytes: CapturedBytes,
    },
    /// Conflicted merge.
    Conflict,
}

/// What:
///  One captured merge input triple and its outcome.
/// Why:
///  The replay trait finds a merge result by comparing the three byte inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { current: Buffer; base: Buffer; other: Buffer; outcome: 'merged' | 'conflict' }
/// ```
#[derive(Clone, Debug, Deserialize)]
pub struct FixtureMergeCase {
    /// Landed parent bytes.
    pub current: CapturedBytes,
    /// Candidate base bytes.
    pub base: CapturedBytes,
    /// Captured invocation bytes.
    pub other: CapturedBytes,
    /// Captured outcome for those inputs.
    pub outcome: FixtureMergeOutcome,
}

/// What:
///  One commit and path's captured tree read.
/// Why:
///  Tree reads return either bytes or absence and can also capture a rejection.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: Buffer | null } | { error: string }
/// ```
pub type CapturedTreeResult = CapturedResult<Option<CapturedBytes>>;

/// What:
///  One captured worktree read result.
/// Why:
///  Missing worktree files are successful absences rather than errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: Buffer | null } | { error: string }
/// ```
pub type CapturedWorktreeResult = CapturedResult<Option<CapturedBytes>>;

/// What:
///  Captured effect of showing pending push notices.
/// Why:
///  The trait implementation adds the captured auxiliary record to the ledger.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { auxiliary: AuxiliaryRecord | null }
/// ```
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureShowPushNotices {
    /// Auxiliary command the notice display recorded,
    /// when a notice existed.
    pub auxiliary: Option<AuxiliaryRecord>,
}

/// What:
///  All external reads one fixture case captured.
/// Why:
///  One replay struct implements every read method from these lookup tables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureReads = { gitText: ...; process: ...; treeBytes: ...; ... }
/// ```
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FixtureReadsData {
    /// Checked Git text reads keyed by argument parts.
    pub git_text: BTreeMap<String, CapturedResult<String>>,
    /// Checked Git byte reads keyed by program and argument parts.
    pub process_bytes: BTreeMap<String, CapturedResult<CapturedBytes>>,
    /// Settled process outcomes keyed by program and argument parts.
    pub process: BTreeMap<String, CapturedResult<ProcessOutcome>>,
    /// History read result when the case reads history.
    pub history: Option<CapturedResult<Vec<HistoryCommit>>>,
    /// Tree byte reads keyed by commit and path.
    pub tree_bytes: BTreeMap<String, CapturedTreeResult>,
    /// Ancestry reads keyed by side,
    /// commit and reference.
    pub is_ancestor: BTreeMap<String, CapturedResult<bool>>,
    /// Changed-path reads keyed by commit and first parent.
    pub changed_paths: BTreeMap<String, CapturedResult<Vec<String>>>,
    /// First-parent chain reads keyed by newest and oldest.
    pub first_parent_chain: BTreeMap<String, CapturedResult<Vec<String>>>,
    /// Merge results listed by byte triple.
    pub merge_onto: Vec<FixtureMergeCase>,
    /// Worktree file reads keyed by relative path.
    pub worktree: BTreeMap<String, CapturedWorktreeResult>,
    /// Common-directory recursive listing result.
    pub common_entries: Option<CapturedResult<Vec<String>>>,
    /// Service settlement result.
    pub settle_service_work: Option<CapturedResult<Vec<String>>>,
    /// Notice-display effect.
    pub show_push_notices: Option<CapturedResult<FixtureShowPushNotices>>,
}

/// What:
///  One fixture file materialized under a fresh Git directory.
/// Why:
///  Settled push-record cases read real files in the materialized directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { path: string; content: string }
/// ```
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureGitDirFile {
    /// Path relative to the materialized Git directory.
    pub path: String,
    /// Exact file text.
    pub content: String,
}

/// What:
///  One captured observation case.
/// Why:
///  It carries the repository shape,
///  external reads,
///  operation input and expected value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureCase = { name: string; operation: string; repository: ScenarioRepository; reads: FixtureReads; input: unknown; expected: ...; gitDirFiles: ... }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureCase {
    /// Unique case name.
    pub name: String,
    /// Observation operation the case exercises.
    pub operation: String,
    /// Repository the TypeScript run observed.
    pub repository: ScenarioRepository,
    /// Captured external reads.
    pub reads: FixtureReadsData,
    /// Typed operation arguments other than the repository.
    pub input: Value,
    /// Expected success value or rejection text.
    pub expected: FixtureExpected,
    /// Work-record files to materialize for a literal Git directory.
    #[serde(default)]
    pub git_dir_files: Vec<FixtureGitDirFile>,
}

/// What:
///  Expected outcome of one fixture case.
/// Why:
///  Successful cases compare JSON values and rejected cases compare normalized error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { ok: unknown } | { error: string }
/// ```
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum FixtureExpected {
    /// Expected successful value.
    Ok {
        /// Expected JSON value.
        ok: Value,
    },
    /// Expected normalized rejection text.
    Error {
        /// Expected error text.
        error: String,
    },
}

/// What:
///  The complete committed observation fixture document.
/// Why:
///  Tests load one typed document and select their operation's cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureDocument = { schemaVersion: number; source; normalization; cases: FixtureCase[] }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureDocument {
    /// Fixture schema version.
    pub schema_version: u32,
    /// Captured source revision and files.
    pub source: FixtureSource,
    /// Normalization limits.
    pub normalization: FixtureNormalization,
    /// Captured cases.
    pub cases: Vec<FixtureCase>,
}

/// What:
///  Parse the committed observation corpus.
/// Why:
///  Every test reads the same durable reference document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
pub fn load_fixture() -> FixtureDocument {
    // What: Deserialize the embedded JSON document.
    // Why: Parse failure should name the committed fixture directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(FIXTURE_TEXT);
    // ```
    return serde_json::from_str::<FixtureDocument>(FIXTURE_TEXT)
        .expect("the observation reference fixture parses");
}

/// What:
///  Join lookup parts with the unit separator used in fixture keys.
/// Why:
///  JSON object keys are strings and unit separators do not occur in the fixture values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parts.join('\u001f')
/// ```
pub fn map_key(parts: &[String]) -> String {
    return parts.join("\u{1f}");
}

/// What:
///  Convert a captured result into the boundary result shape.
/// Why:
///  Replayed reads return captured success values or normalized error strings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return 'ok' in result ? result.ok : throw new Error(result.error)
/// ```
impl<T> CapturedResult<T> {
    /// What:
    ///  Take the captured success value or return its normalized error.
    /// Why:
    ///  Test controls and fixture replay share this conversion.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// if ('ok' in result) return result.ok; throw new Error(result.error);
    /// ```
    pub fn into_result(self) -> Result<T, String> {
        return match self {
            Self::Ok {
                ok,
            } => Ok(ok),
            Self::Error {
                error,
            } => Err(error),
        };
    }
}

/// What:
///  Build a workload ledger from one fixture ledger input.
/// Why:
///  Observation mutates the ledger through notice display,
///  so each replay needs a fresh reconstruction.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ledger = createLedger(); for (const entry of worktreeEntries) ledger.recordWorktree(entry); ...
/// ```
pub fn build_ledger(ledger_input: &Value) -> WorkloadLedger {
    // What: Parse the typed ledger operation lists.
    // Why: Malformed fixture input should fail loudly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const input = ledgerInput as LedgerInput;
    // ```
    let input: LedgerInput =
        serde_json::from_value(ledger_input.clone()).expect("the fixture ledger input parses");
    let mut ledger: WorkloadLedger = create_ledger();
    for entry in &input.worktree_entries {
        ledger.record_worktree(entry);
    }
    for entry in &input.staged_entries {
        ledger.record_staged(entry.path.as_str(), entry.staged);
    }
    for attempt in input.attempts {
        ledger.add_attempt(attempt);
    }
    for auxiliary in input.auxiliaries {
        ledger.add_auxiliary(auxiliary);
    }
    return ledger;
}

/// What:
///  Materialize one fixture case's Git-directory files in a fresh disposable folder.
/// Why:
///  The shared work-record reader reads real directories under the crate build folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temp = await mkdtemp(join(buildDir, 'concurrent-observations-'));
/// for (const file of case.gitDirFiles) await writeFile(join(temp, file.path), file.content);
/// ```
#[cfg(test)]
pub fn materialize_git_dir(case: &FixtureCase) -> tempfile::TempDir {
    // What: Locate the crate's build directory for disposable scratch.
    // Why: The repository forbids system temp folders in tests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const base = join(import.meta.dirname, '../target');
    // ```
    let base: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(base.as_path()).expect("the crate build directory exists");
    let temporary: tempfile::TempDir =
        tempfile::tempdir_in(base.as_path()).expect("a disposable Git directory is created");
    for file in &case.git_dir_files {
        let target: PathBuf = temporary.path().join(file.path.as_str());
        let parent: Option<&Path> = target.parent();
        if let Some(directory) = parent {
            fs::create_dir_all(directory).expect("fixture parent directory exists");
        }
        fs::write(target.as_path(), file.content.as_bytes())
            .expect("fixture Git-directory file is written");
    }
    return temporary;
}

/// What:
///  Compare one operation result with its captured expected value.
/// Why:
///  Success compares semantic JSON and rejection compares normalized error text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(result).toEqual(expected.ok) or expect(result).toThrow(expected.error)
/// ```
pub fn assert_fixture_result<ResultValue: Serialize>(
    actual: Result<ResultValue, String>,
    expected: &FixtureExpected,
    context: &str,
) {
    // What: Match actual and expected result variants.
    // Why: A success must equal its JSON value and an error must carry the normalized text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ('ok' in expected) expect(JSON.parse(JSON.stringify(actual))).toEqual(expected.ok);
    // else expect(actual).toEqual(expected.error);
    // ```
    match actual {
        Ok(value) => {
            let expected_value: &Value = match expected {
                FixtureExpected::Ok {
                    ok,
                } => ok,
                FixtureExpected::Error {
                    error,
                } => panic!("{context}: expected error {error} but observation succeeded"),
            };
            let actual_value: Value =
                serde_json::to_value(value).expect("the observation result serializes to JSON");
            assert_eq!(&actual_value, expected_value, "{context}");
        }
        Err(error) => match expected {
            FixtureExpected::Error {
                error: expected_error,
            } => assert_eq!(&error, expected_error, "{context}"),
            FixtureExpected::Ok {
                ..
            } => panic!("{context}: expected success but observation failed with {error}"),
        },
    }
}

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
