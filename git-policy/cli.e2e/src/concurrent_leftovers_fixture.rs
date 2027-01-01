//! What:
//!  Typed readers for the committed concurrent-leftovers reference fixtures.
//! Why:
//!  The Rust tests compare their typed results against the captured TypeScript
//!  cases without passing untyped JSON values through every assertion.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.parse(await readFile('fixtures/concurrent-leftovers/leftover_cases.json', 'utf8'))
//! ```

/// Import the deserializer derive trait.
/// What:
///     `Deserialize` builds typed fixture records from the committed JSON documents.
/// Why:
///     Every captured field is read through a named record instead of an untyped tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text) as Fixture
/// ```
use serde::Deserialize;
/// Import the ordered map used for captured marker file names and contents.
/// What:
///     `BTreeMap` stores string keys and values in sorted key order.
/// Why:
///     The captured `holdAndRelease.files` document sorts marker names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Record<string, string>
/// ```
use std::collections::BTreeMap;
/// Import filesystem creation for disposable test roots.
/// What:
///     `std::fs` creates the build directory and its test folders.
/// Why:
///     Tests materialize scratch trees and nested listings under the build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdir } from 'node:fs/promises';
/// ```
use std::fs;
/// Import borrowed and owned path types for test roots.
/// What:
///     `Path` borrows the build path and `PathBuf` owns the returns.
/// Why:
///     Tempdir parents and fixture paths are owned values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the disposable temporary directory builder.
/// What:
///     `TempDir` deletes its own folder when dropped.
/// Why:
///     Every FS case uses disposable state under the crate build directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(join(target, prefix));
/// ```
use tempfile::{
    Builder,
    TempDir,
};

/// What:
///  The TypeScript revision and files a fixture was captured from.
/// Why:
///  Tests verify the oracle names its captured source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { revision: string; files: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureSource {
    /// Captured TypeScript revision.
    pub revision: String,
    /// Captured source file paths.
    pub files: Vec<String>,
}

/// What:
///  The normalization limits a fixture document records.
/// Why:
///  Tests verify that sorting and injected clocks are declared rather than hidden.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { normalizedFields: string[]; note: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct FixtureNormalization {
    /// Output fields the capture normalized.
    pub normalized_fields: Vec<String>,
    /// Explanation of injected clocks and omitted paths.
    pub note: String,
}

/// What:
///  The captured constants at the top of `leftover_cases.json`.
/// Why:
///  The abandonment age must match both TypeScript and the production declaration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { SCRATCH_TREE_ABANDONED_AFTER_MS: number }
/// ```
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeftoverConstants {
    /// The TypeScript abandonment age in milliseconds.
    #[serde(rename = "SCRATCH_TREE_ABANDONED_AFTER_MS")]
    pub scratch_tree_abandoned_after_milliseconds: u64,
}

/// What:
///  One captured `classifyLeftovers` input and its sorted output.
/// Why:
///  The classifier tests replay every unit-test case and rejected-entry case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; input: string[]; output: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClassifyCase {
    /// Case name from the capture.
    pub name: String,
    /// Relative entries supplied to the classifier.
    pub input: Vec<String>,
    /// Sorted distinct roots the reference returned.
    pub output: Vec<String>,
}

/// What:
///  A real nested common-directory listing and its expected identities.
/// Why:
///  The walker test materializes this tree and compares the observation identities.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; entries: string[]; output: string[]; observationIdentities: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct NestedLeftovers {
    /// Case name from the capture.
    pub name: String,
    /// Recursive relative entries read from the disposable tree.
    pub entries: Vec<String>,
    /// Classified leftover roots.
    pub output: Vec<String>,
    /// Root identities prefixed with `.git/` for observation.
    pub observation_identities: Vec<String>,
}

/// What:
///  A captured rejection outcome with a normalized error code.
/// Why:
///  The Rust tests check the same rejected names and operating-system error class.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; rejected: boolean; errorName?: string; errorCode?: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Rejection {
    /// Captured operation name.
    pub name: String,
    /// Whether the operation threw.
    pub rejected: bool,
    /// Error constructor name when it threw.
    #[serde(default)]
    pub error_name: Option<String>,
    /// Error code when it threw.
    #[serde(default)]
    pub error_code: Option<String>,
}

/// What:
///  The missing-root ageing result.
/// Why:
///  A repository without scratch folders must age successfully.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { rejected: boolean }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct AgeMissingRoots {
    /// Whether ageing rejected the missing roots.
    pub rejected: bool,
}

/// What:
///  The scratch tree names remaining at the collection deadline.
/// Why:
///  Tests compare the wait's returned tree names with the reference order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { names: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RemainingTrees {
    /// Tree names still present.
    pub names: Vec<String>,
}

/// What:
///  The captured scratch ageing and collection observations.
/// Why:
///  Fixed clock cases pin the exact aged timestamp and the ignored entries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { fixedNowMilliseconds: number; ... }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ScratchAge {
    /// Injected fixed `Date.now` value.
    pub fixed_now_milliseconds: u64,
    /// Fixed timestamp assigned to unrelated entries.
    pub kept_time_milliseconds: u64,
    /// Captured abandonment age in milliseconds.
    pub scratch_tree_abandoned_after_milliseconds: u64,
    /// Current scratch tree mtime relative to the fixed clock.
    pub current_tree_mtime_offset_milliseconds: i64,
    /// Earlier scratch tree mtime relative to the fixed clock.
    pub earlier_tree_mtime_offset_milliseconds: i64,
    /// Exact age of each aged tree at the fixed clock.
    pub aged_tree_age_milliseconds: u64,
    /// Age beyond the abandonment threshold.
    pub aged_tree_age_beyond_abandonment_milliseconds: u64,
    /// Unchanged mtime of an unrelated entry.
    pub unrelated_entry_mtime_milliseconds: u64,
    /// Unchanged mtime of a non-directory entry with a scratch tree prefix.
    pub service_file_mtime_milliseconds: u64,
    /// First wait result after removing the trees.
    pub collected_after_removal: Vec<String>,
    /// Second wait result after removing the trees.
    pub collected_after_removal_second: Vec<String>,
    /// Missing-root ageing result.
    pub age_missing_roots: AgeMissingRoots,
    /// Wait result when the scratch roots are missing.
    pub collected_from_missing: Vec<String>,
    /// Names returned while the trees remain at the deadline.
    pub remaining_trees: RemainingTrees,
    /// Captured rejected scratch root cases.
    pub rejections: Vec<Rejection>,
}

/// What:
///  The committed `leftover_cases.json` document.
/// Why:
///  Classification and scratch ageing tests share one typed reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// LeftoverFixture
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct LeftoverFixture {
    /// Fixture schema version.
    pub schema_version: u32,
    /// Captured TypeScript source revision and files.
    pub source: FixtureSource,
    /// Recorded normalization limits.
    pub normalization: FixtureNormalization,
    /// Captured constants.
    pub constants: LeftoverConstants,
    /// Classification cases.
    pub classify_leftovers: Vec<ClassifyCase>,
    /// Real nested-directory classification case.
    pub nested_leftovers: NestedLeftovers,
    /// Scratch ageing and collection cases.
    pub scratch_age: ScratchAge,
}

/// What:
///  One captured `holdsSocket` expectation.
/// Why:
///  The connection tests map each named process state to the captured boolean.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; expected: boolean }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HoldsSocketCase {
    /// Case name from the capture.
    pub name: String,
    /// Expected boolean result.
    pub expected: bool,
}

/// What:
///  One captured `waitForConnection` expectation.
/// Why:
///  The connection tests map each process state to the captured outcome word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; pidKind: string; isSettled: boolean; output: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WaitConnectionCase {
    /// Case name from the capture.
    pub name: String,
    /// Description of the process state used as input.
    pub pid_kind: String,
    /// Whether the supplied settlement callback reported settled.
    pub is_settled: bool,
    /// Captured outcome word.
    pub output: String,
}

/// What:
///  The committed `client_connection_cases.json` document.
/// Why:
///  The connection tests read the captured constants and cases together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ClientConnectionFixture
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ClientConnectionFixture {
    /// Fixture schema version.
    pub schema_version: u32,
    /// Captured TypeScript source revision and files.
    pub source: FixtureSource,
    /// Recorded normalization limits.
    pub normalization: FixtureNormalization,
    /// Captured connection timeout in milliseconds.
    pub connection_timeout_milliseconds: u64,
    /// Captured socket observations.
    pub holds_socket: Vec<HoldsSocketCase>,
    /// Captured wait outcomes.
    pub wait_for_connection: Vec<WaitConnectionCase>,
}

/// What:
///  Captured `holdAt` and `releaseAt` marker files.
/// Why:
///  The barrier tests compare the exact file names and empty contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { files: Record<string, string> }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HoldAndRelease {
    /// Marker file names and their contents.
    pub files: BTreeMap<String, String>,
}

/// What:
///  One captured `reached` case.
/// Why:
///  The barrier tests verify the marker path,
///  timeout and settlement callback supplied to the waiter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; markerPresent: boolean; isSettled: boolean; output: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ReachedCase {
    /// Case name from the capture.
    pub name: String,
    /// Whether the marker file exists in the case.
    pub marker_present: bool,
    /// Whether the settlement callback reports settled.
    pub is_settled: bool,
    /// Captured outcome word.
    pub output: String,
}

/// What:
///  One captured `settleWithin` case.
/// Why:
///  The barrier tests verify the settle window result and request shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name: string; isSettled: boolean; windowMs: number; output: boolean }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettleWithinCase {
    /// Case name from the capture.
    pub name: String,
    /// Whether the settlement callback reports settled.
    pub is_settled: bool,
    /// Settle window length in milliseconds.
    pub window_ms: u64,
    /// Captured boolean result.
    pub output: bool,
}

/// What:
///  The committed `barrier_cases.json` document.
/// Why:
///  The barrier tests read the captured constant,
///  files,
///  outcomes and rejections together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// BarrierFixture
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct BarrierFixture {
    /// Fixture schema version.
    pub schema_version: u32,
    /// Captured TypeScript source revision and files.
    pub source: FixtureSource,
    /// Recorded normalization limits.
    pub normalization: FixtureNormalization,
    /// Captured barrier timeout in milliseconds.
    pub barrier_timeout_milliseconds: u64,
    /// Captured hold and release files.
    pub hold_and_release: HoldAndRelease,
    /// Captured reached cases.
    pub reached: Vec<ReachedCase>,
    /// Captured settle window cases.
    pub settle_within: Vec<SettleWithinCase>,
    /// Captured rejections.
    pub rejections: Vec<Rejection>,
}

/// What:
///  Read the committed leftover fixture document.
/// Why:
///  Tests include the exact captured bytes at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('leftover_cases.json', 'utf8'))
/// ```
pub fn leftover_fixture() -> LeftoverFixture {
    // What: Deserialize the included JSON into the typed fixture record.
    // Why: A malformed committed fixture fails once with a clear message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(readFileSync(..., 'utf8'));
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-leftovers/leftover_cases.json"
    ))
    .expect("the leftover reference fixture is valid JSON");
}

/// What:
///  Read the committed client connection fixture document.
/// Why:
///  Tests include the exact captured bytes at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('client_connection_cases.json', 'utf8'))
/// ```
pub fn client_connection_fixture() -> ClientConnectionFixture {
    // What: Deserialize the included JSON into the typed fixture record.
    // Why: A malformed committed fixture fails once with a clear message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(readFileSync(..., 'utf8'));
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-leftovers/client_connection_cases.json"
    ))
    .expect("the client connection reference fixture is valid JSON");
}

/// What:
///  Read the committed barrier fixture document.
/// Why:
///  Tests include the exact captured bytes at compile time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('barrier_cases.json', 'utf8'))
/// ```
pub fn barrier_fixture() -> BarrierFixture {
    // What: Deserialize the included JSON into the typed fixture record.
    // Why: A malformed committed fixture fails once with a clear message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(readFileSync(..., 'utf8'));
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/concurrent-leftovers/barrier_cases.json"
    ))
    .expect("the barrier reference fixture is valid JSON");
}

/// What:
///  Create one disposable directory under the crate build directory.
/// Why:
///  Test fixtures stay inside the package build tree instead of system temporary folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await mkdtempDisposable(join(manifestDir, 'target', prefix));
/// ```
pub fn scratch_directory(prefix: &str) -> TempDir {
    // What: Make sure the target directory exists.
    // Why: Tempdir cannot create its folder under an absent parent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await mkdir(parent, { recursive: true });
    // ```
    let parent: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(parent.as_path()).expect("the build directory is created");
    // What: Create one uniquely named disposable folder.
    // Why: Parallel tests must not share fixture state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return await mkdtempDisposable(join(parent, prefix));
    // ```
    return Builder::new()
        .prefix(prefix)
        .tempdir_in(parent.as_path())
        .expect("the disposable fixture folder is created");
}

/// What:
///  Whether an operating-system error message names the captured error code.
/// Why:
///  Rust formats errors as text while the fixture records the TypeScript error code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// error.code === expectedCode
/// ```
pub fn error_mentions_code(
    message: &str,
    expected_code: &str,
) -> bool {
    // What: Match the captured code to the operating system's message phrase.
    // Why: The boundary returns a plain string rather than a structured error code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return message.toLowerCase().includes(phrase(expectedCode));
    // ```
    let lowered: String = message.to_ascii_lowercase();
    let phrase: &str = match expected_code {
        "ENOTDIR" => "not a directory",
        "ENOENT" => "no such file or directory",
        _ => return false,
    };
    // What: Report whether the message contains the phrase.
    // Why: Tests can compare the rejection class without depending on path spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return lowered.includes(phrase);
    // ```
    return lowered.contains(phrase);
}
