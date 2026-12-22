//! What:
//!  Typed readers and a recording stand-in for the shared-file hunk fixture tests.
//! Why:
//!  Both test files read the same captured TypeScript corpus and build the same attempt records and barrier calls.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // attemptOf, preparedArrivals, fixture JSON readers
//! ```

/// Import the borrowed-cell type that records barrier calls in tests.
/// What:
///     `RefCell` gives interior mutability checked at run time and is a sibling of `Cell` and `Mutex`.
/// Why:
///     The barrier trait methods take `&self`,
///     while the test stand-in records what the shared-file helpers passed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const calls = { capturedText: [] };
/// ```
use std::cell::RefCell;
/// Import the keyed map type used for intended prepared text.
/// What:
///     `BTreeMap` owns string keys and values with deterministic order,
///     and is a sibling of `HashMap` and `Vec`.
/// Why:
///     The barrier helper's intended-text argument is a label map that tests compare by content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type IntendedByLabel = ReadonlyMap<string, string>;
/// ```
use std::collections::BTreeMap;

/// Import the deserializer trait for fixture documents.
/// What:
///     `Deserialize` derives typed records from the committed JSON fixture shapes.
/// Why:
///     The captured TypeScript corpus is read by field name without ad hoc string lookups.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(text);
/// ```
use serde::Deserialize;

/// Import the expectation record shape stored in the fixture.
/// What:
///     `ExpectationObservation` carries one expectation's name,
///     holds flag and detail.
/// Why:
///     Captured barrier results and scenario expectations use this shared record type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ExpectationObservation } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the ledger records built from fixture attempt inputs.
/// What:
///     `AttemptMode`,
///     `AttemptRecord`,
///     `CapturedBytes`,
///     `CapturedPath` and `ProcessOutcome` are the attempt fields the captured fixture describes.
/// Why:
///     The expectation helpers read labels,
///     selected paths,
///     captured bytes and settled outcomes from these records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    CapturedBytes,
    CapturedPath,
    ProcessOutcome,
};
/// Import the shared-file path and content record.
/// What:
///     `SHARED_PATH` is the path every fixture attempt captures,
///     and `SharedHunkContent` is the intended text record.
/// Why:
///     Fixture attempts and reconstructed content use the same constants and type as the module under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SHARED_PATH, type SharedHunkContent } from './shared-file-hunk-fixture.ts';
/// ```
use crate::scenario_file_hunks::{
    SHARED_PATH,
    SharedHunkContent,
};
/// Import the integration trait implemented by the recording stand-in.
/// What:
///     `SharedFilePreparationChecks` is the typed barrier expectation boundary.
/// Why:
///     Tests pass recorded barrier results through this trait without duplicating the barrier module's logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SharedFilePreparationChecks } from './shared-file-hunk-expectations-fixture.ts';
/// ```
use crate::scenario_file_hunks_expectations::SharedFilePreparationChecks;

/// What:
///  One expected shared hunk content record from the fixture.
/// Why:
///  JSON fixture objects deserialize into a record whose strings convert to the source content type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExpectedSharedHunkContent = Readonly<{ first: string; second: string; combined: string }>;
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExpectedSharedHunkContent {
    /// What:
    ///  Expected text with the first agent's hunk only.
    /// Why:
    ///  The fixture oracle stores this text as JSON text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// first: string;
    /// ```
    pub first: String,
    /// What:
    ///  Expected text with the second agent's hunk only.
    /// Why:
    ///  The fixture oracle stores the independent second preparation.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// second: string;
    /// ```
    pub second: String,
    /// What:
    ///  Expected text with both hunks applied.
    /// Why:
    ///  The fixture oracle stores the combined branch text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// combined: string;
    /// ```
    pub combined: String,
}

/// What:
///  Conversion from the fixture content record into the source content record.
/// Why:
///  Expectation helpers take the source type with owned fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // JSON record -> SharedHunkContent
/// ```
impl ExpectedSharedHunkContent {
    /// What:
    ///  Convert the fixture record into the source content record.
    /// Why:
    ///  Expectation helpers take the source type with owned fields.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { first: this.first, second: this.second, combined: this.combined };
    /// ```
    pub(crate) fn to_content(&self) -> SharedHunkContent {
        // What: Clone each fixture string into the source content record.
        // Why: The fixture case stays available after the conversion.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { first: { ...this.first }, ... };
        // ```
        return SharedHunkContent {
            first: self.first.clone(),
            second: self.second.clone(),
            combined: self.combined.clone(),
        };
    }
}

/// What:
///  One inclusive start range deserialized from the hunk fixture.
/// Why:
///  The constants fixture stores the same `{ min, max }` objects as the TypeScript source.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Range = { min: number; max: number };
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
pub(crate) struct HunkRangeFixture {
    /// What:
    ///  Smallest start in the range.
    /// Why:
    ///  The test compares it with the Rust constant's `min`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// min: number;
    /// ```
    pub min: usize,
    /// What:
    ///  Largest start in the range.
    /// Why:
    ///  The test compares it with the Rust constant's `max`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// max: number;
    /// ```
    pub max: usize,
}

/// What:
///  The captured constants object of the hunk fixture.
/// Why:
///  One test compares every exported TypeScript constant with its Rust counterpart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const constants = fixture.constants;
/// ```
#[derive(Debug, Deserialize)]
pub(crate) struct HunkConstantsFixture {
    /// What:
    ///  Captured `SHARED_PATH` value.
    /// Why:
    ///  The source constant must keep the same repository path.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// SHARED_PATH: string;
    /// ```
    #[serde(rename = "SHARED_PATH")]
    pub shared_path: String,
    /// What:
    ///  Captured `SHARED_LINES` value.
    /// Why:
    ///  The source constant must keep the same line count.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// SHARED_LINES: number;
    /// ```
    #[serde(rename = "SHARED_LINES")]
    pub shared_lines: usize,
    /// What:
    ///  Captured `HUNK_LINES` value.
    /// Why:
    ///  The source constant must keep the same hunk width.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// HUNK_LINES: number;
    /// ```
    #[serde(rename = "HUNK_LINES")]
    pub hunk_lines: usize,
    /// What:
    ///  Captured `FIRST_HUNK` range.
    /// Why:
    ///  The source constant must keep the same seeded first starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// FIRST_HUNK: { min: number; max: number };
    /// ```
    #[serde(rename = "FIRST_HUNK")]
    pub first_hunk: HunkRangeFixture,
    /// What:
    ///  Captured `FAR_HUNK` range.
    /// Why:
    ///  The source constant must keep the same seeded far starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// FAR_HUNK: { min: number; max: number };
    /// ```
    #[serde(rename = "FAR_HUNK")]
    pub far_hunk: HunkRangeFixture,
    /// What:
    ///  Captured `LINE_SUFFIX_MAX` value.
    /// Why:
    ///  The source constant must keep the same seeded line suffix bound.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// LINE_SUFFIX_MAX: number;
    /// ```
    #[serde(rename = "LINE_SUFFIX_MAX")]
    pub line_suffix_max: usize,
    /// What:
    ///  Captured `FIRST_AGENT_LABEL` value.
    /// Why:
    ///  The source constant must keep the first agent's label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// FIRST_AGENT_LABEL: string;
    /// ```
    #[serde(rename = "FIRST_AGENT_LABEL")]
    pub first_agent_label: String,
    /// What:
    ///  Captured `SECOND_AGENT_LABEL` value.
    /// Why:
    ///  The source constant must keep the second agent's label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// SECOND_AGENT_LABEL: string;
    /// ```
    #[serde(rename = "SECOND_AGENT_LABEL")]
    pub second_agent_label: String,
}

/// What:
///  One captured `overlappingSecondStart` row.
/// Why:
///  The test checks the Rust helper on boundary and out-of-range starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { firstFrom: number; secondFrom: number }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct OverlappingSecondStartFixture {
    /// What:
    ///  First agent start passed to the helper.
    /// Why:
    ///  The row's expected second start is relative to this value.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// firstFrom: number;
    /// ```
    pub first_from: usize,
    /// What:
    ///  Expected second agent start.
    /// Why:
    ///  The test compares the Rust helper's result with this captured number.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// secondFrom: number;
    /// ```
    pub second_from: usize,
}

/// What:
///  One captured `editSharedHunk` row.
/// Why:
///  The test checks unchanged lines,
///  rewritten lines and empty or clipped bases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { baseLines: string[]; from: number; label: string; expected: string[] }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct EditSharedHunkFixture {
    /// What:
    ///  Base lines passed to the helper.
    /// Why:
    ///  Every output line corresponds to one input line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// baseLines: string[];
    /// ```
    pub base_lines: Vec<String>,
    /// What:
    ///  First line index the edit would rewrite.
    /// Why:
    ///  The helper clips the hunk when this start is outside the base.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// from: number;
    /// ```
    pub from: usize,
    /// What:
    ///  Label appended to rewritten lines.
    /// Why:
    ///  The label can contain spaces and underscores in captured rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
    /// What:
    ///  Expected edited lines.
    /// Why:
    ///  The test compares the Rust output with these captured strings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expected: string[];
    /// ```
    pub expected: Vec<String>,
}

/// What:
///  One captured `sharedHunkContent` row.
/// Why:
///  The test checks the two independent preparations and their combined text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { id: string; baseLines: string[]; firstFrom: number; secondFrom: number; expected: SharedHunkContent }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SharedHunkContentFixture {
    /// What:
    ///  Case identifier printed in assertion failures.
    /// Why:
    ///  A failing row needs its name in the nextest output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: string;
    /// ```
    pub id: String,
    /// What:
    ///  Base lines before either agent edits.
    /// Why:
    ///  Both hunks are prepared from this same base.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// baseLines: string[];
    /// ```
    pub base_lines: Vec<String>,
    /// What:
    ///  First agent hunk start.
    /// Why:
    ///  The first prepared text edits this window.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// firstFrom: number;
    /// ```
    pub first_from: usize,
    /// What:
    ///  Second agent hunk start.
    /// Why:
    ///  The second prepared text edits this window and the combined text applies it on the first.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// secondFrom: number;
    /// ```
    pub second_from: usize,
    /// What:
    ///  Expected three prepared texts.
    /// Why:
    ///  The test compares every field with the captured output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expected: SharedHunkContent;
    /// ```
    pub expected: ExpectedSharedHunkContent,
}

/// What:
///  One captured `linesOf` row.
/// Why:
///  The test checks splitting on canonical,
///  empty,
///  CRLF and Unicode text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { id: string; text: string; expected: string[] }
/// ```
#[derive(Debug, Deserialize)]
pub(crate) struct LinesOfFixture {
    /// What:
    ///  Case identifier printed in assertion failures.
    /// Why:
    ///  A failing row needs its name in the nextest output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: string;
    /// ```
    pub id: String,
    /// What:
    ///  Text passed to the line splitter.
    /// Why:
    ///  The splitter's trailing-LF rule is checked per text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// text: string;
    /// ```
    pub text: String,
    /// What:
    ///  Expected split lines.
    /// Why:
    ///  The test compares the Rust result with these captured strings.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expected: string[];
    /// ```
    pub expected: Vec<String>,
}

/// What:
///  The captured hunk fixture document.
/// Why:
///  The test reads every constant and pure helper vector from one committed oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile('hunk-cases.json', 'utf8'));
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct HunkFixture {
    /// What:
    ///  Captured source constant values.
    /// Why:
    ///  The constants test compares every field with its Rust counterpart.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// constants: Record<string, unknown>;
    /// ```
    pub constants: HunkConstantsFixture,
    /// What:
    ///  Captured overlapping start rows.
    /// Why:
    ///  The helper test checks every row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// overlappingSecondStart: { firstFrom: number; secondFrom: number }[];
    /// ```
    pub overlapping_second_start: Vec<OverlappingSecondStartFixture>,
    /// What:
    ///  Captured shared hunk edit rows.
    /// Why:
    ///  The edit test checks every row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// editSharedHunk: EditSharedHunkRow[];
    /// ```
    pub edit_shared_hunk: Vec<EditSharedHunkFixture>,
    /// What:
    ///  Captured shared hunk content rows.
    /// Why:
    ///  The content test checks every row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sharedHunkContent: SharedHunkContentRow[];
    /// ```
    pub shared_hunk_content: Vec<SharedHunkContentFixture>,
    /// What:
    ///  Captured line splitting rows.
    /// Why:
    ///  The splitter test checks every row.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// linesOf: LinesOfRow[];
    /// ```
    pub lines_of: Vec<LinesOfFixture>,
}

/// What:
///  One fixture attempt input.
/// Why:
///  The test builds the complete ledger record from the same fields as the TypeScript `attemptOf`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; exitCode: number; captured: string; stderr: string }
/// ```
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct AttemptFixture {
    /// What:
    ///  Attempt label.
    /// Why:
    ///  Expectation failure details and intended text lookup key attempts by label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
    /// What:
    ///  Settled exit code.
    /// Why:
    ///  Scenarios branch on zero and non-zero exits.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// exitCode: number;
    /// ```
    pub exit_code: f64,
    /// What:
    ///  Captured text for the shared path.
    /// Why:
    ///  The captured bytes are compared with the intended prepared text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// captured: string;
    /// ```
    pub captured: String,
    /// What:
    ///  Captured standard error.
    /// Why:
    ///  Conflict and failure details read the stderr finding and its last line.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// stderr: string;
    /// ```
    pub stderr: String,
}

/// What:
///  One fixture preparation arrival entry.
/// Why:
///  The recording stand-in passes these entries to the barrier expectation check.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; arrival: 'marker' | 'settled' | 'timeout' }
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub(crate) struct ArrivalFixture {
    /// What:
    ///  Agent label of the arrival entry.
    /// Why:
    ///  The barrier detail names a missed agent by this label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
    /// What:
    ///  Arrival word recorded for that agent.
    /// Why:
    ///  Only `marker` means the agent reached the preparation marker.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arrival: 'marker' | 'settled' | 'timeout';
    /// ```
    pub arrival: String,
}

/// What:
///  One captured run of the shared-file expectations.
/// Why:
///  The test replays both positive and planted runs and compares the full captured list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SharedHunkRunFixture = SharedHunkRun & { id: string; kind: string; expected: Expectations };
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExpectationRunFixture {
    /// What:
    ///  Case identifier printed in assertion failures.
    /// Why:
    ///  A failing row needs its name in the nextest output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: string;
    /// ```
    pub id: String,
    /// What:
    ///  Expectation function family word.
    /// Why:
    ///  `nonOverlapping` chooses the non-overlapping helper and `overlap` the overlap helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// kind: 'nonOverlapping' | 'overlap';
    /// ```
    pub kind: String,
    /// What:
    ///  First agent hunk start used for the captured content.
    /// Why:
    ///  The test recomputes content from the same base and starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// firstFrom: number;
    /// ```
    pub first_from: usize,
    /// What:
    ///  Second agent hunk start used for the captured content.
    /// Why:
    ///  The test recomputes content from the same base and starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// secondFrom: number;
    /// ```
    pub second_from: usize,
    /// What:
    ///  Attempt inputs in agent order.
    /// Why:
    ///  The test rebuilds both finished attempt records from them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempts: AttemptInput[];
    /// ```
    pub attempts: Vec<AttemptFixture>,
    /// What:
    ///  Preparation arrival inputs in agent order.
    /// Why:
    ///  The test rebuilds the barrier call's arrival arguments from them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arrivals: PreparedArrivalEntry[];
    /// ```
    pub arrivals: Vec<ArrivalFixture>,
    /// What:
    ///  Branch tip text after both agents finished.
    /// Why:
    ///  The tip expectations compare this text with the prepared content.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// tip: string;
    /// ```
    pub tip: String,
    /// What:
    ///  Captured intended combined content.
    /// Why:
    ///  The test checks its recomputed Rust content against this oracle and passes it through the run.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// content: SharedHunkContent;
    /// ```
    pub content: ExpectedSharedHunkContent,
    /// What:
    ///  Captured barrier arrival expectation result.
    /// Why:
    ///  The recording stand-in returns this result to the module under test.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparedAttemptsExpectation: ExpectationObservation;
    /// ```
    pub prepared_attempts_expectation: ExpectationObservation,
    /// What:
    ///  Captured barrier captured-text expectation result.
    /// Why:
    ///  The recording stand-in returns this result for the captured-text call.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// capturedTextExpectation: ExpectationObservation;
    /// ```
    pub captured_text_expectation: ExpectationObservation,
    /// What:
    ///  Full captured expectation list for the run.
    /// Why:
    ///  The test compares the Rust composition record by record with this oracle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expected: Expectations;
    /// ```
    pub expected: Vec<ExpectationObservation>,
}

/// What:
///  One captured standalone `preparedContentExpectation` case.
/// Why:
///  The exported helper is compared directly as well as through the two scenario expectation lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { id: string; content: SharedHunkContent; attempts: AttemptInput[]; capturedTextExpectation: ExpectationObservation; expected: ExpectationObservation }
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PreparedContentFixture {
    /// What:
    ///  Case identifier printed in assertion failures.
    /// Why:
    ///  A failing row needs its name in the nextest output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// id: string;
    /// ```
    pub id: String,
    /// What:
    ///  Captured intended content.
    /// Why:
    ///  The helper maps these fields by agent label.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// content: SharedHunkContent;
    /// ```
    pub content: ExpectedSharedHunkContent,
    /// What:
    ///  Attempt inputs judged by the helper.
    /// Why:
    ///  The test rebuilds the attempt records from them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attempts: AttemptInput[];
    /// ```
    pub attempts: Vec<AttemptFixture>,
    /// What:
    ///  Captured barrier captured-text expectation result.
    /// Why:
    ///  The recording stand-in returns this result to the helper.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// capturedTextExpectation: ExpectationObservation;
    /// ```
    pub captured_text_expectation: ExpectationObservation,
    /// What:
    ///  Captured helper result.
    /// Why:
    ///  The test compares the Rust result with this oracle.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expected: ExpectationObservation;
    /// ```
    pub expected: ExpectationObservation,
}

/// What:
///  The captured expectation fixture document.
/// Why:
///  The test reads the shared base lines,
///  all run cases and the standalone prepared-content cases from one oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile('expectation-cases.json', 'utf8'));
/// ```
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct ExpectationFixture {
    /// What:
    ///  Base lines used by every captured run.
    /// Why:
    ///  The test recomputes each run's content from these lines and the case starts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// sharedBaseLines: string[];
    /// ```
    pub shared_base_lines: Vec<String>,
    /// What:
    ///  Captured scenario expectation runs.
    /// Why:
    ///  The test checks each run's full expectation list.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// cases: SharedHunkRunFixture[];
    /// ```
    pub cases: Vec<ExpectationRunFixture>,
    /// What:
    ///  Captured standalone prepared-content cases.
    /// Why:
    ///  The test checks the exported helper directly.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparedContentCases: PreparedContentFixture[];
    /// ```
    pub prepared_content_cases: Vec<PreparedContentFixture>,
}

/// What:
///  One preparation arrival entry held by the recording stand-in.
/// Why:
///  The recording trait's associated arrival type stays local to the tests,
///  so the source module does not duplicate the barrier module's type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TestArrival = { label: string; arrival: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct TestArrival {
    /// What:
    ///  Agent label of the arrival entry.
    /// Why:
    ///  The recorded barrier arguments are checked against the fixture labels.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// label: string;
    /// ```
    pub label: String,
    /// What:
    ///  Arrival word recorded for that agent.
    /// Why:
    ///  The recorded barrier arguments preserve the captured arrival word.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// arrival: string;
    /// ```
    pub arrival: String,
}

/// What:
///  One recorded captured-text barrier call.
/// Why:
///  Tests assert the exact name,
///  path,
///  attempt order and intended-text map passed by the module under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type CapturedTextCall = { name: string; path: string; attemptLabels: string[]; intendedByLabel: ReadonlyMap<string, string> };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct CapturedTextCall {
    /// What:
    ///  Expectation name passed to the barrier helper.
    /// Why:
    ///  The composition must request `prepared-content-matches-intended`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// name: string;
    /// ```
    pub name: String,
    /// What:
    ///  Repository path passed to the barrier helper.
    /// Why:
    ///  Captured bytes are compared for `shared.txt`.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// path: string;
    /// ```
    pub path: String,
    /// What:
    ///  Attempt labels in the order passed to the helper.
    /// Why:
    ///  The failure detail order follows the attempt order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// attemptLabels: string[];
    /// ```
    pub attempt_labels: Vec<String>,
    /// What:
    ///  Intended text map keyed by agent label.
    /// Why:
    ///  The map must hold the first and second prepared texts.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// intendedByLabel: ReadonlyMap<string, string>;
    /// ```
    pub intended_by_label: BTreeMap<String, String>,
}

/// What:
///  Calls recorded by the stand-in for one test.
/// Why:
///  Tests inspect these after calling the module's expectation helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparationCalls = { preparedArrivals: [string, string][][]; capturedTextCalls: CapturedTextCall[] };
/// ```
#[derive(Debug, Default)]
struct PreparationCalls {
    /// What:
    ///  Label-and-arrival pairs from each prepared-attempts call.
    /// Why:
    ///  The test checks the arrival order and words the module passed.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparedArrivals: [string, string][][];
    /// ```
    prepared_arrivals: Vec<Vec<(String, String)>>,
    /// What:
    ///  Recorded captured-text helper calls.
    /// Why:
    ///  The test checks name,
    ///  path,
    ///  attempt labels and intended map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// capturedTextCalls: CapturedTextCall[];
    /// ```
    captured_text_calls: Vec<CapturedTextCall>,
}

/// What:
///  Barrier expectation stand-in that returns captured results and records calls.
/// Why:
///  This replays the expectation composition before the barrier module is connected,
///  without reimplementing the barrier helper logic inside the source module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingPreparationChecks { ... }
/// ```
#[derive(Debug)]
pub(crate) struct RecordedPreparationChecks {
    /// What:
    ///  Result returned from prepared-attempts expectation calls.
    /// Why:
    ///  `None` makes an unexpected call fail the test instead of passing silently.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparedAttemptsResult?: ExpectationObservation;
    /// ```
    prepared_attempts_result: Option<ExpectationObservation>,
    /// What:
    ///  Result returned from captured-text expectation calls.
    /// Why:
    ///  `None` makes an unexpected call fail the test instead of passing silently.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// capturedTextResult?: ExpectationObservation;
    /// ```
    captured_text_result: Option<ExpectationObservation>,
    /// What:
    ///  Mutable call log shared through `&self` trait methods.
    /// Why:
    ///  The stand-in records arguments while returning the configured captured result.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// calls = new PreparationCalls();
    /// ```
    calls: RefCell<PreparationCalls>,
}

/// What:
///  Inspection and construction of the recording barrier stand-in.
/// Why:
///  Tests configure captured results and read the arguments recorded through the trait.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// record.calls.preparedArrivals; record.calls.capturedTextCalls;
/// ```
impl RecordedPreparationChecks {
    /// What:
    ///  Build the stand-in with the captured barrier results to return.
    /// Why:
    ///  Each fixture case supplies its own captured helper outputs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// new RecordedPreparationChecks(preparedAttemptsResult, capturedTextResult);
    /// ```
    pub(crate) fn new(
        prepared_attempts_result: Option<ExpectationObservation>,
        captured_text_result: Option<ExpectationObservation>,
    ) -> Self {
        // What: Store both configured results and an empty call log.
        // Why: The trait methods return the configured values and record each invocation.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return new RecordedPreparationChecks(preparedAttemptsResult, capturedTextResult);
        // ```
        return Self {
            prepared_attempts_result,
            captured_text_result,
            calls: RefCell::new(PreparationCalls::default()),
        };
    }

    /// What:
    ///  Return the recorded prepared-attempts call arguments.
    /// Why:
    ///  Tests assert the module passed the run's arrivals in order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.calls.preparedArrivals;
    /// ```
    pub(crate) fn prepared_arrival_calls(&self) -> Vec<Vec<(String, String)>> {
        // What: Clone the recorded call list out of the borrowed cell.
        // Why: The test inspects the calls after the module's borrow has ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...this.calls.preparedArrivals];
        // ```
        return self.calls.borrow().prepared_arrivals.clone();
    }

    /// What:
    ///  Return the recorded captured-text call arguments.
    /// Why:
    ///  Tests assert the module passed the expected name,
    ///  path,
    ///  attempt labels and intended-text map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return this.calls.capturedTextCalls;
    /// ```
    pub(crate) fn captured_text_calls(&self) -> Vec<CapturedTextCall> {
        // What: Clone the recorded call list out of the borrowed cell.
        // Why: The test inspects the calls after the module's borrow has ended.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [...this.calls.capturedTextCalls];
        // ```
        return self.calls.borrow().captured_text_calls.clone();
    }
}

/// What:
///  Implementation of the shared-file barrier expectation trait for the recording stand-in.
/// Why:
///  The source module composes its expectations through this trait during fixture replay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RecordingPreparationChecks implements SharedFilePreparationChecks { ... }
/// ```
impl SharedFilePreparationChecks for RecordedPreparationChecks {
    /// What:
    ///  Use local test arrival entries as the trait's arrival type.
    /// Why:
    ///  The source module stays generic over the concrete barrier entry type.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Arrival = TestArrival;
    /// ```
    type Arrival = TestArrival;

    /// What:
    ///  Record the arrival arguments and return the captured result.
    /// Why:
    ///  The test checks the module forwarded the run's arrivals unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// preparedAttemptsExpectation(arrivals) { ... }
    /// ```
    fn prepared_attempts_expectation(
        &self,
        arrivals: &[Self::Arrival],
    ) -> ExpectationObservation {
        // What: Copy each arrival into a comparable label-and-word pair.
        // Why: The test later reads the recorded pairs without borrowing the input.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const entries = arrivals.map(entry => [entry.label, entry.arrival]);
        // ```
        let mut entries: Vec<(String, String)> = Vec::with_capacity(arrivals.len());
        for entry in arrivals {
            entries.push((entry.label.clone(), entry.arrival.clone()));
        }
        // What: Append the recorded pairs to the call log.
        // Why: The test checks this call happened once with the expected entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.calls.preparedArrivals.push(entries);
        // ```
        self.calls.borrow_mut().prepared_arrivals.push(entries);
        // What: Return the configured captured expectation result.
        // Why: The source module composes this result into its expectation list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.preparedAttemptsResult;
        // ```
        let configured: &ExpectationObservation = self
            .prepared_attempts_result
            .as_ref()
            .expect("prepared attempts expectation is configured for this case");
        return configured.clone();
    }

    /// What:
    ///  Record the captured-text arguments and return the captured result.
    /// Why:
    ///  The test checks the module passed the right name,
    ///  path,
    ///  attempts and intended map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// capturedTextExpectation({ name, path, attempts, intendedByLabel }) { ... }
    /// ```
    fn captured_text_expectation(
        &self,
        name: &str,
        path: &str,
        attempts: &[AttemptRecord],
        intended_by_label: &BTreeMap<String, String>,
    ) -> ExpectationObservation {
        // What: Copy the attempt labels in order.
        // Why: The recorded call shows the module preserved member order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const labels = attempts.map(attempt => attempt.label);
        // ```
        let mut attempt_labels: Vec<String> = Vec::with_capacity(attempts.len());
        for attempt in attempts {
            attempt_labels.push(attempt.label.clone());
        }
        // What: Build the recorded call record from the borrowed arguments.
        // Why: The test asserts each argument matches its expected value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const call = { name, path, attemptLabels: labels, intendedByLabel };
        // ```
        let call: CapturedTextCall = CapturedTextCall {
            name: name.to_owned(),
            path: path.to_owned(),
            attempt_labels,
            intended_by_label: intended_by_label.clone(),
        };
        // What: Append the call record to the log.
        // Why: The test checks this call happened once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.calls.capturedTextCalls.push(call);
        // ```
        self.calls.borrow_mut().captured_text_calls.push(call);
        // What: Return the configured captured expectation result.
        // Why: The source module returns this result without changing it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.capturedTextResult;
        // ```
        let configured: &ExpectationObservation = self
            .captured_text_result
            .as_ref()
            .expect("captured text expectation is configured for this case");
        return configured.clone();
    }
}

/// What:
///  Load the committed hunk fixture document.
/// Why:
///  Hunk constants and pure helper vectors compare against the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/scenario-file-hunks/hunk-cases.json', 'utf8'));
/// ```
pub(crate) fn load_hunk_fixture() -> HunkFixture {
    // What: Parse the committed JSON text with serde.
    // Why: The fixture file is compile-time data beside the crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-file-hunks/hunk-cases.json"
    ))
    .expect("the scenario file hunk fixture is JSON");
}

/// What:
///  Load the committed expectation fixture document.
/// Why:
///  Shared-file expectation runs compare against the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(await readFile('fixtures/scenario-file-hunks/expectation-cases.json', 'utf8'));
/// ```
pub(crate) fn load_expectation_fixture() -> ExpectationFixture {
    // What: Parse the committed JSON text with serde.
    // Why: The fixture file is compile-time data beside the crate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(text);
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-file-hunks/expectation-cases.json"
    ))
    .expect("the scenario file hunk expectation fixture is JSON");
}

/// What:
///  Build one complete attempt record from a fixture input.
/// Why:
///  The captured fixture stores concise attempt inputs while the expectations read the ledger record shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// attemptOf({ label, exitCode, captured, stderr })
/// ```
pub(crate) fn build_attempt(input: &AttemptFixture) -> AttemptRecord {
    // What: Build the single captured path holding the input bytes.
    // Why: Attempt records store Buffer-shaped bytes per selected path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const captured = [{ path: SHARED_PATH, bytes: Buffer.from(input.captured) }];
    // ```
    let captured: Vec<CapturedPath> = vec![CapturedPath {
        path: SHARED_PATH.to_owned(),
        bytes: Some(CapturedBytes(input.captured.as_bytes().to_vec())),
    }];
    // What: Return the complete ledger attempt with fixed fixture metadata.
    // Why: The expectation helpers read label,
    //  selected paths,
    //  captured bytes and the settled outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { label: input.label, token: `E2E-TOKEN-${input.label}`, mode: 'explicit', selectedPaths: [SHARED_PATH], captured, startedAt: 0, headBefore: 'seed-commit', expectedBranch: 'main', outcome: { exitCode: input.exitCode, stdout: '', stderr: input.stderr, durationMs: 1 }, killed: false, requiresRemote: true };
    // ```
    return AttemptRecord {
        label: input.label.clone(),
        token: format!("E2E-TOKEN-{}", input.label),
        mode: AttemptMode::Explicit,
        selected_paths: vec![SHARED_PATH.to_owned()],
        captured,
        started_at: 0.0,
        head_before: String::from("seed-commit"),
        expected_branch: String::from("main"),
        outcome: ProcessOutcome {
            exit_code: input.exit_code,
            signal: None,
            stdout: String::new(),
            stderr: input.stderr.clone(),
            duration_ms: 1.0,
        },
        killed: false,
        requires_remote: true,
    };
}

/// What:
///  Build the two attempts of one shared-file run in agent order.
/// Why:
///  `SharedHunkRun` stores the fixed two-attempt pair from the captured case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// return inputs.map(attemptOf);
/// ```
pub(crate) fn build_attempt_pair(inputs: &[AttemptFixture]) -> [AttemptRecord; 2] {
    // What: Read the first attempt input, failing clearly when the fixture is short.
    // Why: Every captured run names both agents in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const firstInput = inputs[0];
    // ```
    let first_input: &AttemptFixture = inputs
        .first()
        .expect("the shared-file case names the first attempt");
    // What: Read the second attempt input, failing clearly when the fixture is short.
    // Why: Every captured run names both agents in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const secondInput = inputs[1];
    // ```
    let second_input: &AttemptFixture = inputs
        .get(1)
        .expect("the shared-file case names the second attempt");
    // What: Build both attempt records in agent order.
    // Why: The expectation helpers read first and second attempts by position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [attemptOf(firstInput), attemptOf(secondInput)];
    // ```
    return [build_attempt(first_input), build_attempt(second_input)];
}

/// What:
///  Build all attempts of one fixture case in order.
/// Why:
///  The standalone prepared-content helper takes an attempt slice of any length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// inputs.map(attemptOf)
/// ```
pub(crate) fn build_attempts(inputs: &[AttemptFixture]) -> Vec<AttemptRecord> {
    // What: Collect one record per fixture attempt in input order.
    // Why: The helper filters attempts in the order it receives them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = [];
    // ```
    let mut attempts: Vec<AttemptRecord> = Vec::with_capacity(inputs.len());
    for input in inputs {
        attempts.push(build_attempt(input));
    }
    // What: Return the built attempt list.
    // Why: The test passes these records to `prepared_content_expectation`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return attempts;
    // ```
    return attempts;
}

/// What:
///  Build test arrival entries in captured order.
/// Why:
///  The recording trait expects its local arrival type rather than the fixture record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// arrivals.map(entry => ({ label: entry.label, arrival: entry.arrival }))
/// ```
pub(crate) fn build_arrivals(inputs: &[ArrivalFixture]) -> Vec<TestArrival> {
    // What: Collect one test arrival per fixture arrival in order.
    // Why: The barrier expectation detail order follows arrival order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const arrivals = [];
    // ```
    let mut arrivals: Vec<TestArrival> = Vec::with_capacity(inputs.len());
    for input in inputs {
        arrivals.push(TestArrival {
            label: input.label.clone(),
            arrival: input.arrival.clone(),
        });
    }
    // What: Return the built arrivals.
    // Why: The test places them in `SharedHunkRun`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return arrivals;
    // ```
    return arrivals;
}

/// What:
///  Find one captured expectation run by its case id.
/// Why:
///  The tests mirroring the TypeScript `it` cases name the run they judge.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// cases.find(testCase => testCase.id === id)
/// ```
pub(crate) fn find_run_case<'a>(
    fixture: &'a ExpectationFixture,
    id: &str,
) -> &'a ExpectationRunFixture {
    // What: Scan every captured run for the named id.
    // Why: A missing case must fail the test with its id rather than silently skip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const testCase of fixture.cases) if (testCase.id === id) return testCase;
    // ```
    for test_case in &fixture.cases {
        if test_case.id == id {
            return test_case;
        }
    }
    // What: Panic with the missing case id.
    // Why: The committed fixture must contain every named replay case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // throw new Error(`missing case ${id}`);
    // ```
    panic!("the scenario file hunk expectation fixture lacks case {id}");
}
