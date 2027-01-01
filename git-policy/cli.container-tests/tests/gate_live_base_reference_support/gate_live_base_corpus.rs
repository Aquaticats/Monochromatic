//! What:
//!  Typed readers for the committed gate live base reference corpus.
//! Why:
//!  The captured TypeScript cases are the oracle for the live layers,
//!  and typed records keep every fixture branch explicit without JSON value probing.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import cases from './fixtures/gate-live-base/cases/test-base-layers.json';
//! ```

/// Import serde's derive macro.
///
/// What:
///     `Deserialize` maps JSON fields onto the record structs below;
///     its sibling a manual parser would duplicate every field lookup.
/// Why:
///     the fixture shapes stay typed at the test boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // type Case = { name: string; ... }
/// ```
use serde::Deserialize;
/// Import serde's owned deserialization trait.
///
/// What:
///     `DeserializeOwned` lets `read_fixture_json` deserialize any record without borrowing input;
///     its sibling `Deserialize<'de>` would tie the return value to a local buffer.
/// Why:
///     one generic reader serves every fixture type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON.parse(text) as T
/// ```
use serde::de::DeserializeOwned;
/// Import ordered environment maps from fixture JSON.
///
/// What:
///     `BTreeMap` owns explicit `NAME=value` pairs in key order;
///     its sibling `HashMap` would not preserve order in comparisons.
/// Why:
///     explicit environment cases compare the exact map a request carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Record<string, string>
/// ```
use std::collections::BTreeMap;
/// Import filesystem reading for fixture files.
///
/// What:
///     `std::fs` reads each committed fixture as bytes or text;
///     its sibling `tokio::fs` needs an asynchronous test.
/// Why:
///     the corpus reader is synchronous between test steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { readFileSync } from 'node:fs';
/// ```
use std::fs;
/// Import path types for fixture lookup.
///
/// What:
///     `Path` and `PathBuf` build the fixture folder path;
///     their sibling `String` would lose path joining rules.
/// Why:
///     every fixture path resolves from the package manifest directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// The folder holding the committed gate live base corpus.
///
/// What:
///     `fixture_root` joins the package manifest directory with `fixtures/gate-live-base`;
///     its sibling `env!("CARGO_MANIFEST_DIR")` alone would point at the package root.
/// Why:
///     nextest may run from another directory,
///     so fixture paths cannot be relative.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// join(import.meta.dirname, 'fixtures/gate-live-base')
/// ```
pub fn fixture_root() -> PathBuf {
    // What: joins the package manifest directory and the fixture folder name.
    // Why:  Fixture reads do not depend on the test process's working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return join(packageRoot, 'fixtures/gate-live-base');
    // ```
    return Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures/gate-live-base");
}

/// Read one fixture file as exact bytes.
///
/// What:
///     `read_fixture_bytes` joins the fixture root with the relative path and reads bytes;
///     its sibling `read_to_string` would reject non-UTF-8 artifacts.
/// Why:
///     digest verification hashes exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// readFileSync(join(fixtureRoot, path))
/// ```
pub fn read_fixture_bytes(relative_path: &str) -> Vec<u8> {
    // What: `path` is the absolute fixture file path.
    // Why:  The read needs the joined path from the fixture root.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const path = join(fixtureRoot(), relative_path);
    // ```
    let path: PathBuf = fixture_root().join(relative_path);
    // What: returns the file bytes or fails the test with the path.
    // Why:  A missing fixture file is a corpus defect.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return fs.readFileSync(path);
    // ```
    return fs::read(path.as_path()).expect("fixture file is readable");
}

/// Read one fixture JSON file into a typed record.
///
/// What:
///     `read_fixture_json` reads the file bytes and deserializes one `T`;
///     its sibling returning `serde_json::Value` would defer field checks to each test.
/// Why:
///     typed records keep every branch and field explicit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync(path, 'utf8')) as T
/// ```
pub fn read_fixture_json<T: DeserializeOwned>(relative_path: &str) -> T {
    // What: `bytes` holds the exact fixture bytes.
    // Why:  `serde_json::from_slice` reads JSON directly from them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = readFixtureBytes(relative_path);
    // ```
    let bytes: Vec<u8> = read_fixture_bytes(relative_path);
    // What: returns the parsed record or panics with the fixture path.
    // Why:  A malformed fixture must fail the test run visibly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(Buffer.from(bytes).toString('utf8'));
    // ```
    return serde_json::from_slice(bytes.as_slice())
        .unwrap_or_else(|error| panic!("fixture {relative_path} parses: {error}"));
}

/// What one fixture case answered,
/// accepted or refused.
///
/// What:
///     `FixtureOutcome<T>` is either a typed value or a named error with a message;
///     its sibling two separate maps would let a case carry both answers.
/// Why:
///     success and every rejection path share one typed shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Outcome<T> = { ok: true; value: T } | { ok: false; name: string; message: string };
/// ```
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FixtureOutcome<T> {
    /// The operation returned one value.
    Value {
        /// The typed answer captured from TypeScript.
        value: T,
    },
    /// The operation refused with one named error.
    Error {
        /// The TypeScript-style error class name.
        name: String,
        /// The exact refusal sentence.
        message: String,
    },
}

/// The test base layers fixture document.
///
/// What:
///     `TestBaseLayersFixture` holds every captured `runCommand` case;
///     its sibling a bare list would lose the document boundary.
/// Why:
///     one reader parses the whole corpus file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestBaseLayersFixture = { cases: TestBaseLayerCase[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestBaseLayersFixture {
    /// All recorded test base command cases.
    pub cases: Vec<TestBaseLayerCase>,
}

/// One captured test base command case.
///
/// What:
///     `TestBaseLayerCase` holds the name,
///     request inputs and expected outcome;
///     its sibling inline values would make the document unreadable.
/// Why:
///     the replay asserts one named case at a time.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestBaseLayerCase = { name: string; input: TestBaseLayerInput; outcome: FixtureOutcome<LayerValue> };
/// ```
#[derive(Debug, Deserialize)]
pub struct TestBaseLayerCase {
    /// The case's readable name.
    pub name: String,
    /// The command request the case runs.
    pub input: TestBaseLayerInput,
    /// The captured answer or refusal.
    pub outcome: FixtureOutcome<LayerValue>,
}

/// What one captured test base command requested.
///
/// What:
///     `TestBaseLayerInput` holds the program role,
///     arguments,
///     capture flag,
///     explicit environment,
///     deadline and allow-failure switch;
///     its sibling the Rust request alone would lose the program-role token.
/// Why:
///     the program role maps to the stand-in symlink or missing name per platform.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestBaseLayerInput = { programKind: string; args: string[]; capture: boolean; environment: Record<string, string> | null; deadlineMilliseconds: number | null; allowFailure: boolean };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TestBaseLayerInput {
    /// The program role token,
    /// such as `fixture-node` or `node-on-path`.
    pub program_kind: String,
    /// The complete argument array.
    pub args: Vec<String>,
    /// Whether both output streams are captured.
    pub capture: bool,
    /// Explicit child environment pairs,
    /// or nothing to inherit.
    pub environment: Option<BTreeMap<String, String>>,
    /// Optional deadline in milliseconds.
    pub deadline_milliseconds: Option<u64>,
    /// Whether a nonzero exit is accepted as an outcome.
    pub allow_failure: bool,
}

/// What one captured test base command answered.
///
/// What:
///     `LayerValue` holds optional exit status and signal name plus both streams;
///     its sibling `TestBaseCommandOutcome` has the same fields but fixture parsing stays separate.
/// Why:
///     the test compares normalized text against the recorded record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type LayerValue = { status: number | null; signal: string | null; stdout: string; stderr: string };
/// ```
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct LayerValue {
    /// Exit status when the child exited by itself.
    pub status: Option<i32>,
    /// Signal name when a signal ended the child.
    pub signal: Option<String>,
    /// Captured standard output text.
    pub stdout: String,
    /// Captured standard error text.
    pub stderr: String,
}

/// The gate command fixture document.
///
/// What:
///     `GateCommandFixture` holds every captured `runGateCommand` and `runGateCommandOrThrow` case;
///     its sibling a bare list would lose the document boundary.
/// Why:
///     one reader parses the whole corpus file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandFixture = { cases: GateCommandCase[] };
/// ```
#[derive(Debug, Deserialize)]
pub struct GateCommandFixture {
    /// All recorded gate command cases.
    pub cases: Vec<GateCommandCase>,
}

/// One captured gate command case.
///
/// What:
///     `GateCommandCase` holds the name,
///     operation,
///     request and outcome;
///     its sibling inline values would hide which operation ran.
/// Why:
///     the replay selects `run` or `runOrThrow` from the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandCase = { name: string; operation: string; input: GateCommandInput; outcome: FixtureOutcome<GateCommandValue> };
/// ```
#[derive(Debug, Deserialize)]
pub struct GateCommandCase {
    /// The case's readable name.
    pub name: String,
    /// Either `run` or `runOrThrow`.
    pub operation: String,
    /// The command request inputs.
    pub input: GateCommandInput,
    /// The captured answer or refusal.
    pub outcome: FixtureOutcome<GateCommandValue>,
}

/// What one captured gate command requested.
///
/// What:
///     `GateCommandInput` holds the program role,
///     arguments,
///     deadline,
///     explicit environment and optional working directory token;
///     its sibling the runtime request would lose the program-role token.
/// Why:
///     the replay builds one `GateCommandRequest` from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandInput = { programKind: string; args: string[]; deadlineMilliseconds: number; environment: Record<string, string> | null; workingDirectory: string | null };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GateCommandInput {
    /// The program role token.
    pub program_kind: String,
    /// The complete argument array.
    pub args: Vec<String>,
    /// How long the command may run in milliseconds.
    pub deadline_milliseconds: u64,
    /// Explicit child environment pairs,
    /// or nothing to inherit.
    pub environment: Option<BTreeMap<String, String>>,
    /// The `<working-directory>` token or nothing for the inherited directory.
    pub working_directory: Option<String>,
}

/// What one captured gate command answered.
///
/// What:
///     `GateCommandValue` holds status,
///     streams,
///     timeout flag and optional problem text;
///     its sibling a struct without the problem field would hide start and signal failures.
/// Why:
///     the replay compares all five outcome fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type GateCommandValue = { status: number; stdout: string; stderr: string; timedOut: boolean; problem: string | null };
/// ```
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct GateCommandValue {
    /// Exit status or minus one when no exit code was given.
    pub status: i32,
    /// Captured standard output text.
    pub stdout: String,
    /// Captured standard error text.
    pub stderr: String,
    /// Whether the deadline stopped the command.
    pub timed_out: bool,
    /// Why the command never ran to an exit,
    /// when it did not.
    pub problem: Option<String>,
}

/// The test selection fixture document.
///
/// What:
///     `SelectionFixture` holds constants,
///     crate inputs,
///     direct selection cases and pass-one cases;
///     its sibling separate files would split one shared crate fixture.
/// Why:
///     direct selection and pass one share the synthetic crate inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SelectionFixture = { constants; crateInputs; directCases; passOneCases };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionFixture {
    /// Recorded constants such as the slow test target list.
    pub constants: SelectionConstants,
    /// Crate source fixtures keyed by materialized relative path.
    pub crate_inputs: BTreeMap<String, String>,
    /// Direct `selectTestsArguments` cases.
    pub direct_cases: Vec<DirectCase>,
    /// Pass-one cases over the synthetic crate.
    pub pass_one_cases: Vec<PassOneCase>,
}

/// Constants recorded in the selection fixture.
///
/// What:
///     `SelectionConstants` holds the slow target names pass one excludes;
///     its sibling a bare list would lose the constant's name.
/// Why:
///     the replay compares the ported constant with the captured one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SelectionConstants = { slowTestTargets: string[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectionConstants {
    /// Test targets pass one leaves out.
    pub slow_test_targets: Vec<String>,
}

/// One direct test-selection case.
///
/// What:
///     `DirectCase` holds the name,
///     command input and expected command or error;
///     its sibling inline fields would hide the input shape.
/// Why:
///     the replay calls the live selection layer with one input record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectCase = { name: string; input: DirectInput; outcome: FixtureOutcome<DirectValue> };
/// ```
#[derive(Debug, Deserialize)]
pub struct DirectCase {
    /// The case's readable name.
    pub name: String,
    /// The command and filterset input.
    pub input: DirectInput,
    /// The captured command or refusal.
    pub outcome: FixtureOutcome<DirectValue>,
}

/// Input of one direct test-selection case.
///
/// What:
///     `DirectInput` holds the campaign command and filterset text;
///     its sibling two positional values would invite swaps.
/// Why:
///     the live selection layer takes exactly these two inputs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectInput = { command: string[]; filterset: string };
/// ```
#[derive(Debug, Deserialize)]
pub struct DirectInput {
    /// The campaign command words.
    pub command: Vec<String>,
    /// The nextest filterset expression.
    pub filterset: String,
}

/// Value of one successful direct selection.
///
/// What:
///     `DirectValue` holds the rewritten command array;
///     its sibling a tuple would lose the field name.
/// Why:
///     one captured answer is the complete command list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type DirectValue = { command: string[] };
/// ```
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct DirectValue {
    /// The command with the selection options inserted.
    pub command: Vec<String>,
}

/// One pass-one case over the synthetic crate.
///
/// What:
///     `PassOneCase` holds the name,
///     scopes and command input,
///     and expected result or refusal;
///     its sibling direct validation cases would lose the crate context.
/// Why:
///     the replay materializes the crate once and walks these cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOneCase = { name: string; input: PassOneInput; outcome: FixtureOutcome<PassOneValue> };
/// ```
#[derive(Debug, Deserialize)]
pub struct PassOneCase {
    /// The case's readable name.
    pub name: String,
    /// The pass-one input.
    pub input: PassOneInput,
    /// The captured pass-one answer or refusal.
    pub outcome: FixtureOutcome<PassOneValue>,
}

/// Input of one pass-one case.
///
/// What:
///     `PassOneInput` holds mutated file scopes and the campaign command;
///     its sibling positional arguments would hide which list is scopes.
/// Why:
///     the replay builds the ported `PassOneInput` from these fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOneInput = { scopes: string[]; command: string[] };
/// ```
#[derive(Debug, Deserialize)]
pub struct PassOneInput {
    /// Literal `--file` scopes relative to the crate directory.
    pub scopes: Vec<String>,
    /// Campaign command words the selection extends.
    pub command: Vec<String>,
}

/// One successful pass-one answer.
///
/// What:
///     `PassOneValue` holds the rewritten command,
///     scanned scope and filterset;
///     its sibling separate records would lose which filterset the command carries.
/// Why:
///     the replay compares all three parts of the answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PassOneValue = { command: string[]; scope: ScopeRecord; filterset: string };
/// ```
#[derive(Debug, Deserialize, PartialEq, Eq)]
pub struct PassOneValue {
    /// The campaign command with the test selection added.
    pub command: Vec<String>,
    /// The scanned module scope.
    pub scope: ScopeRecord,
    /// The nextest filterset expression.
    pub filterset: String,
}

/// The captured test scope fields.
///
/// What:
///     `ScopeRecord` holds library modules,
///     their count,
///     test targets and mutated modules;
///     its sibling the ported `TestScope` has the same fields but fixture parsing stays separate.
/// Why:
///     the replay compares each scope field with the captured record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScopeRecord = { libraryModules: string[]; libraryModuleCount: number; testTargets: string[]; mutatedModules: string[] };
/// ```
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ScopeRecord {
    /// Top-level library modules in scope.
    pub library_modules: Vec<String>,
    /// Count of all top-level library modules.
    pub library_module_count: u64,
    /// Test targets that reach the scope.
    pub test_targets: Vec<String>,
    /// Top-level modules holding mutated files.
    pub mutated_modules: Vec<String>,
}

/// The temporary context cleanup fixture document.
///
/// What:
///     `ContextFixture` holds the captured context creation and cleanup cases;
///     its sibling a bare list would lose the document boundary.
/// Why:
///     one reader parses the cleanup cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContextFixture = { cases: ContextCase[] };
/// ```
#[derive(Debug, Deserialize)]
pub struct ContextFixture {
    /// All recorded context cleanup cases.
    pub cases: Vec<ContextCase>,
}

/// One temporary context cleanup case.
///
/// What:
///     `ContextCase` holds the name,
///     prefix and body-failure switch,
///     plus expected observations;
///     its sibling inline booleans would hide the input.
/// Why:
///     the replay opens one context per case and checks cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContextCase = { name: string; input: ContextInput; outcome: ContextOutcome };
/// ```
#[derive(Debug, Deserialize)]
pub struct ContextCase {
    /// The case's readable name.
    pub name: String,
    /// The context input record.
    pub input: ContextInput,
    /// The captured observations.
    pub outcome: ContextOutcome,
}

/// Input of one temporary context cleanup case.
///
/// What:
///     `ContextInput` holds the context prefix and whether the body throws after opening it;
///     its sibling a bare prefix would lose the failure branch.
/// Why:
///     the replay exercises success and failure cleanup with the same opening step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContextInput = { prefix: string; bodyThrows: boolean };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContextInput {
    /// The prefix given to the temporary directory builder.
    pub prefix: String,
    /// Whether the body returns an error after opening the context.
    pub body_throws: bool,
}

/// What one temporary context cleanup case observed.
///
/// What:
///     `ContextOutcome` holds the existence and placement booleans plus any thrown sentence;
///     its sibling only a cleanup boolean would miss prefix and base creation faults.
/// Why:
///     the replay compares every observed cleanup fact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ContextOutcome = { existsWhileOpen: boolean; existsAfterClose: boolean; baseCreated: boolean; nameStartsWithPrefix: boolean; underBase: boolean; thrown: string | null };
/// ```
#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContextOutcome {
    /// Whether the context directory existed while the context was open.
    pub exists_while_open: bool,
    /// Whether the context directory still existed after the context closed.
    pub exists_after_close: bool,
    /// Whether opening the context created its base folder.
    pub base_created: bool,
    /// Whether the context folder's name starts with the requested prefix.
    pub name_starts_with_prefix: bool,
    /// Whether the context folder sits directly under the base folder.
    pub under_base: bool,
    /// The thrown body sentence,
    /// or nothing when the body succeeded.
    pub thrown: Option<String>,
}

/// The fixture index document.
///
/// What:
///     `IndexFixture` holds the recorded fixture file digests;
///     its sibling reading only paths would not detect altered corpus bytes.
/// Why:
///     one test proves the committed fixtures match their recorded digests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IndexFixture = { fixtureFiles: FixtureFileRecord[] };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IndexFixture {
    /// Every recorded fixture file.
    pub fixture_files: Vec<FixtureFileRecord>,
}

/// One recorded fixture file digest and size.
///
/// What:
///     `FixtureFileRecord` holds the relative path,
///     SHA-256 hex digest and byte count;
///     its sibling a path alone would not pin the content.
/// Why:
///     the digest test reads each file and compares both fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FixtureFileRecord = { path: string; sha256: string; bytes: number };
/// ```
#[derive(Debug, Deserialize)]
pub struct FixtureFileRecord {
    /// The fixture file path relative to the fixture folder.
    pub path: String,
    /// The recorded lowercase SHA-256 hex digest.
    pub sha256: String,
    /// The recorded byte length.
    pub bytes: u64,
}
