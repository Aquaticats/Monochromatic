//! What:
//!  The ordered record of a run's failed samples and scenario reports.
//! Why:
//!  The benchmark records each scenario's measurement as it finishes,
//!  keeps scenario order,
//!  and later reads the whole set for judging and JSON output.
//!  A per-run record keeps that state with its owner instead of a process global.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { record, recorded } from './native-perf-record.ts';
//! ```

/// What:
///  The measurement shapes the recorder keeps.
/// Why:
///  A measurement carries failed samples and an optional report entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SampleFailure, ScenarioMeasurement, ScenarioReport } from './native-perf-measure.ts';
/// ```
use crate::latency_scenario_report::{
    SampleFailure,
    ScenarioMeasurement,
    ScenarioReport,
};
/// What:
///  `serde` derives the JSON reader and writer for the recorded report shape.
///  Its sibling `std::fmt::Display` would print a different shape.
/// Why:
///  The fixture corpus reads and compares the same `failures` and `report` keys.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Serialize, Deserialize } from 'serde';
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///  `RecordedScenarios` holds every failed sample and every report recorded so far.
///       `failures`,
///  `report` are owned `Vec` lists (siblings `&[T]`);
///  ownership lets a reader keep the snapshot after the recorder moves on.
/// Why:
///  The verdict and JSON document read the same two ordered lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Recorded = { readonly failures: readonly SampleFailure[]; readonly report: readonly ScenarioReport[] };
/// ```
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecordedScenarios {
    /// Failed samples of every scenario in the order the scenarios ran.
    pub failures: Vec<SampleFailure>,
    /// Reports of scenarios with at least one paired round,
    /// in run order.
    pub report: Vec<ScenarioReport>,
}

/// What:
///  `LatencyRecord` accumulates one benchmark run's failures and reports.
///       Its fields are owned `Vec` lists (siblings `&mut Vec<T>`,
///  arrays);
///  the recorder owns them for the run's lifetime.
/// Why:
///  Scenario order must survive until the verdict and output are built,
///  and a measurement without a report entry contributes only its failures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const failures: SampleFailure[] = [];
/// const report: ScenarioReport[] = [];
/// ```
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LatencyRecord {
    /// Failed samples accumulated in scenario order.
    failures: Vec<SampleFailure>,
    /// Reports accumulated in scenario order.
    report: Vec<ScenarioReport>,
}

/// What:
///  `impl LatencyRecord` constructs a recorder and reads its state.
/// Why:
///  One benchmark run owns one recorder,
///  and tests can create a fresh one instead of resetting process state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No class: the TypeScript module owns one pair of arrays.
/// ```
impl LatencyRecord {
    /// What:
    ///  Create an empty recorder for one run.
    /// Why:
    ///  A run starts with no failures and no reports.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// const recorder = { failures: [], report: [] };
    /// ```
    pub fn new() -> LatencyRecord {
        return LatencyRecord {
            failures: Vec::<SampleFailure>::new(),
            report: Vec::<ScenarioReport>::new(),
        };
    }

    /// What:
    ///  Keep one scenario's failed samples and,
    ///  when present,
    ///  its report.
    /// Why:
    ///  Failures always append and a measurement without an entry adds no report.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// failures.push(...measurement.failures);
    /// if (measurement.entry !== undefined) report.push(measurement.entry);
    /// ```
    pub fn record(
        &mut self,
        measurement: ScenarioMeasurement,
    ) {
        // What: Destructure the measurement into its owned failure list and optional entry.
        // Why:  both pieces move into the recorder without cloning.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const { failures, entry } = measurement;
        // ```
        let ScenarioMeasurement {
            failures,
            entry,
        } = measurement;
        // What: `extend` appends every failed sample of this scenario in order.
        // Why:  the verdict later prints failures in the order the scenarios ran.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // failures.push(...failures);
        // ```
        self.failures.extend(failures);
        // What: `if let Some(...)` appends only a present report entry.
        // Why:  a scenario with no paired round produces no report.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entry !== undefined) report.push(entry);
        // ```
        if let Some(report_entry) = entry {
            self.report.push(report_entry);
        }
    }

    /// What:
    ///  Return a snapshot of the failures and reports recorded so far.
    /// Why:
    ///  The benchmark reads both lists once after every scenario ran.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return { failures, report };
    /// ```
    pub fn recorded(&self) -> RecordedScenarios {
        // What: `.clone()` duplicates both owned lists so the snapshot is independent.
        // Why:  callers keep the recorded state while the recorder still owns its lists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { failures: [...failures], report: [...report] };
        // ```
        return RecordedScenarios {
            failures: self.failures.clone(),
            report: self.report.clone(),
        };
    }
}

/// Controls for the ordered scenario record stay out of release builds.
#[cfg(test)]
#[path = "latency_recording_tests.rs"]
mod tests;
