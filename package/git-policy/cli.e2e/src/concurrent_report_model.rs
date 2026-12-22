//! What:
//!  The scenario report and JSONL policy event records shared by the
//!  concurrent report formatter and JSONL policy-event parser.
//! Why:
//!  These explicit types keep the TypeScript field names and shapes so
//!  captured fixtures and later invariant checkers read the same records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import type { ScenarioResult } from './scenario-model-fixture.ts';
//! import type { EventExtraction, PolicyEvent } from './jsonl-event-fixture.ts';
//! ```

/// Import the serialization and deserialization traits used by every record.
/// What:
///     `serde` maps these Rust structs to the captured JSON field names.
/// Why:
///     Fixture rows are parsed and produced through the same field names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: JSON.parse(text) as Row; JSON.stringify(row);
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  Scenario family from the TypeScript scenario result.
/// Why:
///  Summary keys and report outputs distinguish baseline from concurrency runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioGroup = 'baseline' | 'concurrency';
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ScenarioGroup {
    /// A baseline scenario proving the harness.
    Baseline,
    /// A concurrency scenario exercising the design.
    Concurrency,
}

/// Methods for reading a scenario group's canonical name.
impl ScenarioGroup {
    /// What:
    ///  Return `baseline` or `concurrency` as the report summary prints it.
    /// Why:
    ///  Summary grouping joins this name with the status name.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// group // 'baseline' | 'concurrency'
    /// ```
    pub fn as_str(&self) -> &'static str {
        return match self {
            Self::Baseline => "baseline",
            Self::Concurrency => "concurrency",
        };
    }
}

/// What:
///  Outcome of one scenario run.
/// Why:
///  The formatter prints its uppercase label and `runPassed` accepts only pass and skip.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioStatus = 'error' | 'fail' | 'pass' | 'skip';
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ScenarioStatus {
    /// The harness itself failed.
    Error,
    /// An invariant was violated.
    Fail,
    /// All invariants held.
    Pass,
    /// The scenario did not apply.
    Skip,
}

/// Methods for reading a scenario status's canonical names.
impl ScenarioStatus {
    /// What:
    ///  Return the lowercase status word used in summary keys.
    /// Why:
    ///  The summary key is the group and status names joined by a space.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// status // 'error' | 'fail' | 'pass' | 'skip'
    /// ```
    pub fn as_str(&self) -> &'static str {
        return match self {
            Self::Error => "error",
            Self::Fail => "fail",
            Self::Pass => "pass",
            Self::Skip => "skip",
        };
    }

    /// What:
    ///  Return the uppercase status label padded by the report width.
    /// Why:
    ///  The report aligns the status column to five characters.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// status.toUpperCase().padEnd(5)
    /// ```
    pub fn padded_label(&self) -> &'static str {
        return match self {
            Self::Error => "ERROR",
            Self::Fail => "FAIL ",
            Self::Pass => "PASS ",
            Self::Skip => "SKIP ",
        };
    }
}

/// What:
///  One violated invariant.
/// Why:
///  Report lines name the invariant,
///  subject and observed detail.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Violation = { invariant: string; subject: string; detail: string };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct Violation {
    /// Invariant name.
    pub invariant: String,
    /// Attempt,
    /// command or path concerned.
    pub subject: String,
    /// What was observed.
    pub detail: String,
}

/// What:
///  One attempt summary printed beside a scenario result.
/// Why:
///  The report prints its exit code or killed flag and optional note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type AttemptSummary = { label: string; exitCode: number; killed: boolean; note?: string };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptSummary {
    /// Unique label within the scenario.
    pub label: String,
    /// Process exit code,
    /// or `-1` when the harness killed it.
    pub exit_code: f64,
    /// Whether the harness killed the process group on purpose.
    pub killed: bool,
    /// Optional last failure note,
    /// absent when there is none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// What:
///  Result of one scenario on one Git version.
/// Why:
///  The report formatter consumes every field and summary grouping reads group and status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ScenarioResult = {
///   name: string; group: ScenarioGroup; gitVersion: string; status: ScenarioStatus;
///   violations: readonly Violation[]; durationMs: number; detail?: string;
///   workload?: string; attempts: readonly AttemptSummary[];
/// };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScenarioResult {
    /// Scenario name.
    pub name: String,
    /// Family the scenario belongs to.
    pub group: ScenarioGroup,
    /// Git version under test.
    pub git_version: String,
    /// Scenario verdict.
    pub status: ScenarioStatus,
    /// Violated invariants in checker order.
    pub violations: Vec<Violation>,
    /// Wall-clock duration in milliseconds.
    pub duration_ms: f64,
    /// Skip reason or harness error,
    /// when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
    /// Workload digest,
    /// absent for skipped scenarios.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workload: Option<String>,
    /// Attempt outcomes for the report.
    pub attempts: Vec<AttemptSummary>,
}

/// What:
///  One decoded JSONL policy event.
/// Why:
///  Extraction preserves event order and optional fields so the exit
///  contract checker reads the same record as the TypeScript oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PolicyEvent = { sequence: number; type: string; severity?: string; code?: string; oid?: string };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PolicyEvent {
    /// Invocation-local sequence number.
    pub sequence: f64,
    /// Event type such as `finding` or `engine-failure`.
    #[serde(rename = "type")]
    pub event_type: String,
    /// Finding severity when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub severity: Option<String>,
    /// Event code when present.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    /// Landed commit object name for `commit-landed`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oid: Option<String>,
}

/// What:
///  Decoded events plus problem lines found while extracting stderr.
/// Why:
///  The parser returns both decoded events and decoding issues in one value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type EventExtraction = { events: readonly PolicyEvent[]; issues: readonly string[] };
/// ```
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct EventExtraction {
    /// Events in emission order.
    pub events: Vec<PolicyEvent>,
    /// Problems found while decoding.
    pub issues: Vec<String>,
}

/// Read an optional JSON string field from a parsed object.
/// What:
///     Returns `Some(text)` only when the field exists and is a JSON string.
/// Why:
///     Optional event fields ignore present values of other types as TypeScript does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// typeof fields[name] === 'string' ? fields[name] : undefined
/// ```
pub fn optional_string_field(
    object: &serde_json::Map<String, serde_json::Value>,
    name: &str,
) -> Option<String> {
    return object
        .get(name)
        .and_then(serde_json::Value::as_str)
        .map(String::from);
}
