//! What:
//!  The JSON report document a latency run writes when `--output` is given.
//! Why:
//!  its field order,
//!  nested report field order and JavaScript number spelling are part of the captured output.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const document = { schemaVersion: 3, date: ..., binary: ..., ..., failures, report, evidence };
//! await writeFile(values.output, `${JSON.stringify(document, undefined, 2)}\n`);
//! ```

/// What:
///  The scenario report records the document embeds.
/// Why:
///  the report list keeps its scenario order and statistics fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioKind, ScenarioReport, SampleFailure } from './native-perf-measure.ts';
/// ```
use crate::latency_judging::{
    COMMIT_DELTA_BOUND_MILLISECONDS,
    COMMIT_DELTA_NATIVE_FACTOR,
    FORWARDED_BOUND_MILLISECONDS,
};
/// What:
///  `SampleSummary`,
///  `PairedDeltaSummary`,
///  `PairedRound` and `ScenarioReport` are the nested report records.
/// Why:
///  their field order and number spelling define the output artifact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioReport } from './native-perf-measure.ts';
/// import type { PairedDeltaSummary, PairedRound, SampleSummary } from './native-perf-statistics.ts';
/// ```
use crate::latency_scenario_report::{
    SampleFailure,
    ScenarioReport,
};
/// What:
///  The statistics records read by the report wrappers.
/// Why:
///  each nested record has its own field order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PairedDeltaSummary, PairedRound, SampleSummary } from './native-perf-statistics.ts';
/// ```
use crate::latency_statistics::{
    PairedDeltaSummary,
    PairedRound,
    SampleSummary,
};
/// What:
///  `MeasureGitError` is the shared failure returned while writing the report.
/// Why:
///  file and JSON write failures propagate through the program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // throw error;
/// ```
use crate::measure_git_error::MeasureGitError;
/// What:
///  `Evidence` is the collected timing records and landing lines.
/// Why:
///  the document embeds the evidence object last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Evidence } from './native-perf-evidence.ts';
/// ```
use crate::measure_git_evidence::Evidence;
/// What:
///  `JsFloat` writes whole numbers without a fractional part.
/// Why:
///  scenario report milliseconds serialize as JavaScript numbers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
use crate::measure_git_json::JsFloat;
/// What:
///  `Serialize` is serde's trait:
///  a type that implements it describes itself as JSON.
///  Its sibling `Deserialize` rebuilds a value from JSON text.
/// Why:
///  the wrapper structs below implement `Serialize`,
///  so the report bytes come from one writer that keeps declared field order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface Serialize { serialize(serializer: Serializer): void }
/// ```
use serde::Serialize;
/// What:
///  `Serialize`,
///  `Serializer` and `SerializeStruct` write each record in field order.
///  Their sibling `SerializeMap` is not used because structs keep declared order.
/// Why:
///  the document bytes match the reference JSON order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Serialize } from 'serde';
/// ```
use serde::ser::{
    SerializeSeq,
    SerializeStruct,
    Serializer,
};
/// What:
///  `Path` names the measured binary path printed in the document.
/// Why:
///  the document records the resolved wrapper path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(values.binary)
/// ```
use std::path::Path;

/// What:
///  `JsFloatList` writes a list of numbers with JavaScript spelling.
/// Why:
///  raw sample arrays print whole milliseconds without `.0`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(samples)
/// ```
struct JsFloatList<'a>(
    /// The raw millisecond samples in measurement order,
    /// each written as a JavaScript number.
    &'a [f64],
);

/// What:
///  `impl Serialize for JsFloatList` writes each number through `JsFloat`.
/// Why:
///  every sample array uses one number spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// samples.map(JSON.stringify)
/// ```
impl Serialize for JsFloatList<'_> {
    /// What:
    ///  Serialize the array in input order.
    /// Why:
    ///  raw arrays keep measurement order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(values);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `sequence` writes the JSON array.
        // Why:  each value becomes one JSON number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sequence: number[] = [];
        // ```
        let mut sequence = serializer.serialize_seq(Some(self.0.len()))?;
        for value in self.0 {
            // `value` borrows one number; `JsFloat` wraps a copy for serialization.
            sequence.serialize_element(&JsFloat(*value))?;
        }
        // What: Close the JSON array.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sequence;
        // ```
        return sequence.end();
    }
}

/// What:
///  `JsSampleSummary` writes one side's median,
///  p95 and deviation in reference order.
/// Why:
///  the report JSON object order is compared byte for byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ median, p95, medianAbsoluteDeviation })
/// ```
struct JsSampleSummary<'a>(
    /// The median,
    /// p95 and deviation of one report side,
    /// written under those three keys.
    &'a SampleSummary,
);

/// What:
///  `impl Serialize for JsSampleSummary` writes the three summary fields.
/// Why:
///  both report sides use the same shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(summary)
/// ```
impl Serialize for JsSampleSummary<'_> {
    /// What:
    ///  Serialize the summary fields in order.
    /// Why:
    ///  the field names and number spelling are caught by the fixture corpus.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(summary);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `structure` writes the three named fields.
        // Why:  serde writes them in declaration order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const object = { median: ..., p95: ..., medianAbsoluteDeviation: ... };
        // ```
        let mut structure = serializer.serialize_struct("SampleSummary", 3)?;
        structure.serialize_field("median", &JsFloat(self.0.median))?;
        structure.serialize_field("p95", &JsFloat(self.0.p95))?;
        structure.serialize_field(
            "medianAbsoluteDeviation",
            &JsFloat(self.0.median_absolute_deviation),
        )?;
        // What: Close the summary object.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return object;
        // ```
        return structure.end();
    }
}

/// What:
///  `JsPairedDeltaSummary` writes the paired delta median,
///  p95 and maximum.
/// Why:
///  commit report lines and documents use that summary object.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ median, p95, maximum })
/// ```
struct JsPairedDeltaSummary<'a>(
    /// The paired delta summary whose median,
    /// p95 and maximum are written,
    /// with the third key spelled `maximum`.
    &'a PairedDeltaSummary,
);

/// What:
///  `impl Serialize for JsPairedDeltaSummary` writes the three paired-delta fields.
/// Why:
///  the maximum field name differs from the sample summary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(pairedDelta)
/// ```
impl Serialize for JsPairedDeltaSummary<'_> {
    /// What:
    ///  Serialize median,
    ///  p95 and maximum in order.
    /// Why:
    ///  the judge and document fixtures read those exact keys.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(pairedDelta);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `structure` writes the three paired-delta fields.
        // Why:  struct field order matches the reference object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const object = { median: ..., p95: ..., maximum: ... };
        // ```
        let mut structure = serializer.serialize_struct("PairedDeltaSummary", 3)?;
        structure.serialize_field("median", &JsFloat(self.0.median))?;
        structure.serialize_field("p95", &JsFloat(self.0.p95))?;
        structure.serialize_field("maximum", &JsFloat(self.0.maximum))?;
        // What: Close the paired-delta object.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return object;
        // ```
        return structure.end();
    }
}

/// What:
///  `JsPairedRound` writes one paired round's number,
///  direct and wrapped times.
/// Why:
///  the commit judge reads those round objects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify({ round, direct, wrapped })
/// ```
struct JsPairedRound<'a>(
    /// One measured round:
    /// its round number and the direct and wrapped millisecond times.
    &'a PairedRound,
);

/// What:
///  `impl Serialize for JsPairedRound` writes the three round fields.
/// Why:
///  the round field names are pinned by the fixture corpus.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(round)
/// ```
impl Serialize for JsPairedRound<'_> {
    /// What:
    ///  Serialize the round number and both millisecond values.
    /// Why:
    ///  the paired round object keeps its recorded order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(round);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `structure` writes round, direct and wrapped.
        // Why:  the judge and fixtures read those three keys.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const object = { round: ..., direct: ..., wrapped: ... };
        // ```
        let mut structure = serializer.serialize_struct("PairedRound", 3)?;
        structure.serialize_field("round", &self.0.round)?;
        structure.serialize_field("direct", &JsFloat(self.0.direct))?;
        structure.serialize_field("wrapped", &JsFloat(self.0.wrapped))?;
        // What: Close the round object.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return object;
        // ```
        return structure.end();
    }
}

/// What:
///  `JsPairedRoundList` writes the ordered paired-round array.
/// Why:
///  each round uses the JavaScript number spelling.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(pairedRounds)
/// ```
struct JsPairedRoundList<'a>(
    /// Every paired round in measurement order,
    /// written as a JSON array.
    &'a [PairedRound],
);

/// What:
///  `impl Serialize for JsPairedRoundList` writes each round in order.
/// Why:
///  the judge checks rounds in the order they were measured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(rounds)
/// ```
impl Serialize for JsPairedRoundList<'_> {
    /// What:
    ///  Serialize every paired round through `JsPairedRound`.
    /// Why:
    ///  round order is the wrapped measurement order.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(rounds);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `sequence` writes the JSON array of rounds.
        // Why:  every round becomes one object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sequence: object[] = [];
        // ```
        let mut sequence = serializer.serialize_seq(Some(self.0.len()))?;
        for round in self.0 {
            // `round` borrows one paired round for the wrapper.
            sequence.serialize_element(&JsPairedRound(round))?;
        }
        // What: Close the round array.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sequence;
        // ```
        return sequence.end();
    }
}

/// What:
///  `JsScenarioReport` writes one scenario report with the reference field order and numbers.
/// Why:
///  the report document embeds these objects unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(report)
/// ```
struct JsScenarioReport<'a>(
    /// The scenario report whose identity,
    /// statistics and raw sample arrays are written as one object.
    &'a ScenarioReport,
);

/// What:
///  `impl Serialize for JsScenarioReport` writes all report fields in order.
/// Why:
///  field order and number spelling are part of the output artifact.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(report)
/// ```
impl Serialize for JsScenarioReport<'_> {
    /// What:
    ///  Serialize the scenario report fields.
    /// Why:
    ///  the document's report entry matches the fixture text.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(report);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `structure` writes the eleven report fields.
        // Why:  every field name follows the captured camelCase shape.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const object = { scenario: ..., kind: ..., direct: ..., wrapped: ..., addedMedianMilliseconds: ..., addedP95Milliseconds: ..., pairedDelta: ..., pairedRounds: ..., rawDirect: ..., rawWrapped: ..., rawPairedDeltas: ... };
        // ```
        let mut structure = serializer.serialize_struct("ScenarioReport", 11)?;
        structure.serialize_field("scenario", &self.0.scenario)?;
        structure.serialize_field("kind", &self.0.kind)?;
        structure.serialize_field("direct", &JsSampleSummary(&self.0.direct))?;
        structure.serialize_field("wrapped", &JsSampleSummary(&self.0.wrapped))?;
        structure.serialize_field(
            "addedMedianMilliseconds",
            &JsFloat(self.0.added_median_milliseconds),
        )?;
        structure.serialize_field(
            "addedP95Milliseconds",
            &JsFloat(self.0.added_p95_milliseconds),
        )?;
        structure.serialize_field("pairedDelta", &JsPairedDeltaSummary(&self.0.paired_delta))?;
        structure.serialize_field("pairedRounds", &JsPairedRoundList(&self.0.paired_rounds))?;
        structure.serialize_field("rawDirect", &JsFloatList(&self.0.raw_direct))?;
        structure.serialize_field("rawWrapped", &JsFloatList(&self.0.raw_wrapped))?;
        structure.serialize_field("rawPairedDeltas", &JsFloatList(&self.0.raw_paired_deltas))?;
        // What: Close the scenario report object.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return object;
        // ```
        return structure.end();
    }
}

/// What:
///  `JsScenarioReportList` writes the ordered report list.
/// Why:
///  the program prints and stores reports in scenario order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(report)
/// ```
struct JsScenarioReportList<'a>(
    /// Every scenario report in scenario order,
    /// written as the document's `report` array.
    &'a [ScenarioReport],
);

/// What:
///  `impl Serialize for JsScenarioReportList` serializes each report through `JsScenarioReport`.
/// Why:
///  the report array keeps scenario order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(report)
/// ```
impl Serialize for JsScenarioReportList<'_> {
    /// What:
    ///  Serialize each scenario report in order.
    /// Why:
    ///  verdict and report lines read the same sequence.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(report);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `sequence` writes the report array.
        // Why:  each entry is one scenario report object.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const sequence: object[] = [];
        // ```
        let mut sequence = serializer.serialize_seq(Some(self.0.len()))?;
        for report in self.0 {
            // `report` borrows one scenario report for the wrapper.
            sequence.serialize_element(&JsScenarioReport(report))?;
        }
        // What: Close the report array.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return sequence;
        // ```
        return sequence.end();
    }
}

/// What:
///  `ReportDocument` is the complete report JSON document of schema version three.
/// Why:
///  the output artifact and fixture document comparison read one record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ReportDocument = { schemaVersion: 3; date: string; binary: string; samplesPerScenario: number; forwardedBoundMilliseconds: number; commitDeltaBoundMilliseconds: number; commitDeltaNativeFactor: number; platform: string; failures: readonly SampleFailure[]; report: readonly ScenarioReport[]; evidence: Evidence };
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct ReportDocument {
    /// Document schema version,
    /// equal to three.
    pub schema_version: u32,
    /// UTC timestamp with milliseconds.
    pub date: String,
    /// Resolved wrapper binary path.
    pub binary: String,
    /// Samples per scenario.
    pub samples_per_scenario: i64,
    /// Forwarded added-p95 bound in milliseconds.
    pub forwarded_bound_milliseconds: i64,
    /// Commit delta bound floor in milliseconds.
    pub commit_delta_bound_milliseconds: i64,
    /// Factor applied to a commit round's native time.
    pub commit_delta_native_factor: i64,
    /// Reference platform word.
    pub platform: String,
    /// Every failed sample in scenario order.
    pub failures: Vec<SampleFailure>,
    /// Every scenario report in run order.
    pub report: Vec<ScenarioReport>,
    /// Timing and service evidence collected before cleanup.
    pub evidence: Evidence,
}

/// What:
///  `impl Serialize for ReportDocument` writes the eleven document fields in reference order.
/// Why:
///  the report JSON bytes are compared directly with the captured document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(document, undefined, 2)
/// ```
impl Serialize for ReportDocument {
    /// What:
    ///  Serialize the report document with wrapped report and evidence fields.
    /// Why:
    ///  nested numbers print with JavaScript spelling.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return JSON.stringify(document, undefined, 2);
    /// ```
    fn serialize<S: Serializer>(
        &self,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        // What: `structure` writes the document's named fields in order.
        // Why:  serde preserves the order of `serialize_field` calls.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const document = { schemaVersion: 3, date: ..., ... };
        // ```
        let mut structure = serializer.serialize_struct("ReportDocument", 11)?;
        structure.serialize_field("schemaVersion", &self.schema_version)?;
        structure.serialize_field("date", &self.date)?;
        structure.serialize_field("binary", &self.binary)?;
        structure.serialize_field("samplesPerScenario", &self.samples_per_scenario)?;
        structure.serialize_field(
            "forwardedBoundMilliseconds",
            &self.forwarded_bound_milliseconds,
        )?;
        structure.serialize_field(
            "commitDeltaBoundMilliseconds",
            &self.commit_delta_bound_milliseconds,
        )?;
        structure.serialize_field("commitDeltaNativeFactor", &self.commit_delta_native_factor)?;
        structure.serialize_field("platform", &self.platform)?;
        structure.serialize_field("failures", &self.failures)?;
        structure.serialize_field("report", &JsScenarioReportList(&self.report))?;
        structure.serialize_field("evidence", &self.evidence)?;
        // What: Close the document object.
        // Why:  serde requires the closing end call.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return document;
        // ```
        return structure.end();
    }
}

/// What:
///  Return the reference platform word for this operating system.
/// Why:
///  the document's `platform` field matches `process.platform`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.platform
/// ```
pub fn platform_name() -> String {
    // What: Match the Rust operating-system constant to Node's platform words.
    // Why:  Linux is the supported capture platform and other names stay close to Node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return process.platform;
    // ```
    return match std::env::consts::OS {
        "macos" => String::from("darwin"),
        "windows" => String::from("win32"),
        other => String::from(other),
    };
}

/// What:
///  Build one report document from a finished run's recorded state and evidence.
/// Why:
///  the program and fixture replay share the exact document shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const document = { schemaVersion: 3, date, binary, samplesPerScenario, forwardedBoundMilliseconds: ..., commitDeltaBoundMilliseconds: ..., commitDeltaNativeFactor: ..., platform: process.platform, failures, report, evidence };
/// ```
pub fn build_document(
    date: String,
    binary: &Path,
    samples: i64,
    failures: Vec<SampleFailure>,
    report: Vec<ScenarioReport>,
    evidence: Evidence,
) -> ReportDocument {
    // What: Build the document with the bounds converted to their whole JSON numbers.
    // Why:
    //  the captured document prints 2000, 5000 and 2 without decimal fractions.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { schemaVersion: 3, date, binary, samplesPerScenario: samples, forwardedBoundMilliseconds: FORWARDED_BOUND_MILLISECONDS, commitDeltaBoundMilliseconds: COMMIT_DELTA_BOUND_MILLISECONDS, commitDeltaNativeFactor: COMMIT_DELTA_NATIVE_FACTOR, platform: process.platform, failures, report, evidence };
    // ```
    return ReportDocument {
        schema_version: 3,
        date,
        binary: binary.to_string_lossy().into_owned(),
        samples_per_scenario: samples,
        forwarded_bound_milliseconds: FORWARDED_BOUND_MILLISECONDS as i64,
        commit_delta_bound_milliseconds: COMMIT_DELTA_BOUND_MILLISECONDS as i64,
        commit_delta_native_factor: COMMIT_DELTA_NATIVE_FACTOR as i64,
        platform: platform_name(),
        failures,
        report,
        evidence,
    };
}

/// What:
///  Serialize one report document with two-space indentation and a trailing newline.
/// Why:
///  the reference writes pretty JSON followed by one newline.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// `${JSON.stringify(document, undefined, 2)}\n`
/// ```
pub fn serialize_document(document: &ReportDocument) -> Result<String, MeasureGitError> {
    // What: `body` is the pretty JSON text without the final newline.
    // Why:  serde_json's pretty printer uses two spaces like the reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const body = JSON.stringify(document, undefined, 2);
    // ```
    let body: String = serde_json::to_string_pretty(document)?;
    // What: Append the reference's trailing newline.
    // Why:  the captured document text ends with one newline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return `${body}\n`;
    // ```
    return Ok(format!("{body}\n"));
}
