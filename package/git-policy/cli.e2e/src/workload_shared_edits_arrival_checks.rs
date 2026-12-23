//! What:
//!  Adapters from the shared-file expectation traits to the real preparation-barrier helpers.
//! Why:
//!  The already-merged scenario expectations take a trait so the parent supplies the barrier functions,
//!  and both shared-file scenarios use the same two barrier checks the TypeScript implementation imports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { preparedAttemptsExpectation, capturedTextExpectation } from './prepared-commit-barrier-fixture.ts';
//! ```

/// Import the sorted map used for intended captured text by agent label.
/// What:
///     `BTreeMap` owns string keys and values in sorted order and is a sibling of `HashMap` and `Vec`.
/// Why:
///     The shared-file preparation check looks one agent's intended text up by attempt label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ReadonlyMap<string, string>
/// ```
use std::collections::BTreeMap;

/// Import the expectation record returned by both barrier helpers.
/// What:
///     `ExpectationObservation` carries a name,
///     holds flag and failure detail.
/// Why:
///     The adapters return this existing record unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectation = { name: string; holds: boolean; detail: string };
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the finished attempt record read by the captured-text helper.
/// What:
///     `AttemptRecord` carries the agent label and captured entries.
/// Why:
///     Both barrier expectations inspect captured bytes and failure outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;
/// Import the already-merged preparation-barrier expectation functions.
/// What:
///     `prepared_attempts_expectation` checks marker arrivals,
///     and `captured_text_expectation` compares each attempt's captured text with its intended text.
/// Why:
///     Calling them directly avoids copying their names,
/// detail text and byte comparison.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { preparedAttemptsExpectation, capturedTextExpectation } from './prepared-commit-barrier-fixture.ts';
/// ```
use crate::scenario_arrival_barrier_expectations::{
    captured_text_expectation as barrier_captured_text_expectation,
    prepared_attempts_expectation as barrier_prepared_attempts_expectation,
};
/// Import the prepared barrier's arrival entry record.
/// What:
///     `PreparedArrivalEntry` stores the agent label and marker wait outcome.
/// Why:
///     The shared-file hunk run carries this concrete entry type in its arrivals list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedArrivalEntry = Readonly<{ label: string; arrival: PreparedArrival }>;
/// ```
use crate::concurrent_leftovers_barrier::MarkerWait as AdjacentMarkerWait;
/// What:
/// `MarkerWait` is the barrier's marker-wait verdict enum,
/// imported as `BarrierMarkerWait` because the adjacent-edit module has a same-named enum.
/// Why:
/// the adapter converts the adjacent module's wait verdict into this barrier module's type.
use crate::concurrent_process_markers::MarkerWait as BarrierMarkerWait;
/// What:
/// `PreparedArrivalEntry` is the prepared barrier's arrival entry record of one agent label and wait verdict,
/// imported as `BarrierArrivalEntry` because this module reads the adjacent module's same-named record.
/// Why:
/// the hunk adapter builds its arrival list out of these barrier entries.
use crate::scenario_arrival_barrier_prepared_commit::PreparedArrivalEntry as BarrierArrivalEntry;
/// Import the shared-file expectation trait this module implements.
/// What:
///     `SharedFilePreparationChecks` is the typed integration point for the hunk expectation composition.
/// Why:
///     The hunk scenario passes this adapter into the existing expectation functions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SharedFilePreparationChecks } from './shared-file-hunk-expectations-fixture.ts';
/// ```
use crate::scenario_file_hunks_expectations::SharedFilePreparationChecks;
/// Import the adjacent-edit expectation trait and its own arrival entry type.
/// What:
///     `PreparedBarrierExpectations` is the subsumption expectation integration point,
///     and `PreparedArrivalEntry` there is the adjacent module's own record.
/// Why:
///     The adjacent scenario needs a small conversion into the barrier helper's entry type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PreparedBarrierExpectations } from './subsumption-adjacent-edits-expectations-fixture.ts';
/// ```
use crate::scenario_neighbor_edits_adjacent_expectations::{
    PreparedArrivalEntry as AdjacentArrivalEntry,
    PreparedBarrierExpectations,
};

/// What:
///  Convert the adjacent module marker outcome into the barrier module marker outcome.
/// Why:
///  The two merged siblings define separate enums with the same three variant meanings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// marker // 'marker' | 'settled' | 'timeout'
/// ```
fn barrier_marker_wait(wait: AdjacentMarkerWait) -> BarrierMarkerWait {
    // What: Map each identical outcome word to the barrier module enum variant.
    // Why: The barrier expectation takes the barrier module entry type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return wait;
    // ```
    return match wait {
        AdjacentMarkerWait::Marker => BarrierMarkerWait::Marker,
        AdjacentMarkerWait::Settled => BarrierMarkerWait::Settled,
        AdjacentMarkerWait::Timeout => BarrierMarkerWait::Timeout,
    };
}

/// What:
///  Check adapter for the shared-file hunk pair scenarios.
/// Why:
///  The merged hunk expectation module asks the parent for the two barrier checks,
///  and this zero-sized type supplies them without adding logic.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checks = { preparedAttemptsExpectation, capturedTextExpectation };
/// ```
pub(crate) struct SharedHunkArrivalChecks;

/// What:
///  Implementation of the shared-file hunk expectation integration point.
/// Why:
///  Both far-apart and overlapping expectations use the same barrier checks in the same order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class SharedHunkArrivalChecks implements SharedFilePreparationChecks {}
/// ```
impl SharedFilePreparationChecks for SharedHunkArrivalChecks {
    /// What:
    ///  Use the prepared barrier's own arrival entry type.
    /// Why:
    ///  The hunk run stores exactly these entries and the barrier expectation accepts slices of them.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// type Arrival = PreparedArrivalEntry;
    /// ```
    type Arrival = BarrierArrivalEntry;

    /// What:
    ///  Delegate arrival checking to the merged barrier expectation helper.
    /// Why:
    ///  Expected names and failure detail text stay in the one barrier module.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return preparedAttemptsExpectation(arrivals);
    /// ```
    fn prepared_attempts_expectation(
        &self,
        arrivals: &[Self::Arrival],
    ) -> ExpectationObservation {
        // What: Call the shared barrier function with the same arrival slice.
        // Why: No transformation is needed because the types are identical.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return preparedAttemptsExpectation(arrivals);
        // ```
        return barrier_prepared_attempts_expectation(arrivals);
    }

    /// What:
    ///  Delegate captured-text comparison to the merged barrier expectation helper.
    /// Why:
    ///  The hunk expectation module supplies the name,
    ///  path,
    ///  attempts and intended-text map unchanged.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return capturedTextExpectation({ name, path, attempts, intendedByLabel });
    /// ```
    fn captured_text_expectation(
        &self,
        name: &str,
        path: &str,
        attempts: &[AttemptRecord],
        intended_by_label: &BTreeMap<String, String>,
    ) -> ExpectationObservation {
        // What: Forward every argument to the shared barrier captured-text function.
        // Why: The byte decoding and detail formatting stay in that module.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return capturedTextExpectation({ name, path, attempts, intendedByLabel });
        // ```
        return barrier_captured_text_expectation(name, path, attempts, intended_by_label);
    }
}

/// What:
///  Check adapter for the adjacent-edit subsumption scenario.
/// Why:
///  The merged adjacent expectation module asks for the barrier checks with its own entry and pair-list input shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checks = { preparedAttemptsExpectation, capturedTextExpectation };
/// ```
pub(crate) struct AdjacentArrivalChecks;

/// What:
///  Implementation of the adjacent-edit expectation integration point.
/// Why:
///  Both call shapes convert into the existing barrier functions without changing their results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class AdjacentArrivalChecks implements PreparedBarrierExpectations {}
/// ```
impl PreparedBarrierExpectations for AdjacentArrivalChecks {
    /// What:
    ///  Convert adjacent arrival entries and delegate arrival checking.
    /// Why:
    ///  The adjacent module owns a distinct entry type while the barrier helper owns the same label-and-outcome check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return preparedAttemptsExpectation(arrivals.map(({ label, arrival }) => ({ label, arrival })));
    /// ```
    fn prepared_attempts_expectation(
        &self,
        arrivals: &[AdjacentArrivalEntry],
    ) -> ExpectationObservation {
        // What: Reserve one converted barrier entry per adjacent arrival.
        // Why: The existing helper takes a slice of its own record type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const converted = [];
        // ```
        let mut converted: Vec<BarrierArrivalEntry> = Vec::with_capacity(arrivals.len());
        // What: Copy each label and marker wait outcome into the barrier record.
        // Why: The fields are identical and carry no extra state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const entry of arrivals) converted.push({ label: entry.label, arrival: entry.arrival });
        // ```
        for entry in arrivals {
            converted.push(BarrierArrivalEntry {
                label: entry.label.clone(),
                arrival: barrier_marker_wait(entry.arrival),
            });
        }
        // What: Run the merged barrier expectation on the converted entries.
        // Why: The expectation name and joined detail stay shared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return preparedAttemptsExpectation(converted);
        // ```
        return barrier_prepared_attempts_expectation(converted.as_slice());
    }

    /// What:
    ///  Convert label-text pairs to a keyed map and delegate captured-text checking.
    /// Why:
    ///  The adjacent expectation trait passes pairs while the barrier helper reads a label map.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// return capturedTextExpectation({ name, path, attempts, intendedByLabel: new Map(intendedByLabel) });
    /// ```
    fn captured_text_expectation(
        &self,
        name: &str,
        path: &str,
        attempts: &[AttemptRecord],
        intended_by_label: &[(&str, &str)],
    ) -> ExpectationObservation {
        // What: Allocate the keyed intended-text map.
        // Why: The barrier helper looks up each attempt label by string key.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const intended = new Map();
        // ```
        let mut intended: BTreeMap<String, String> = BTreeMap::new();
        // What: Insert each agent label and intended text pair.
        // Why: The pair list and map carry the same two entries.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const [label, text] of intendedByLabel) intended.set(label, text);
        // ```
        for (label, text) in intended_by_label {
            intended.insert((*label).to_owned(), (*text).to_owned());
        }
        // What: Run the merged barrier captured-text expectation.
        // Why: Byte comparison and failure detail stay in the barrier module.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return capturedTextExpectation({ name, path, attempts, intendedByLabel: intended });
        // ```
        return barrier_captured_text_expectation(name, path, attempts, &intended);
    }
}
