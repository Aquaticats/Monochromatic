//! What:
//!  Captured planted-failure controls for the shared-file and adjacent expectations.
//! Why:
//!  The TypeScript unit tests pin the exact failing expectation names of each planted run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scenario-shared-file-fixture.unit.test.ts and scenario-subsumption-fixture.unit.test.ts planted failures
//! ```

/// Import the expectation record type.
/// What:
///     `ExpectationObservation` carries each expectation name and holds flag.
/// Why:
///     Each planted run lists the names that did not hold.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectation = { name: string; holds: boolean; detail: string };
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the two marker wait enums used by the two arrival record types.
/// What:
///     `AdjacentMarkerWait` and `BarrierMarkerWait` have the same three outcome meanings.
/// Why:
///     The planted runs build each module's arrival record explicitly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type MarkerWait = 'marker' | 'settled' | 'timeout';
/// ```
use crate::concurrent_leftovers_barrier::MarkerWait as AdjacentMarkerWait;
use crate::concurrent_process_markers::MarkerWait as BarrierMarkerWait;
/// Import the prepared barrier arrival entry type.
/// What:
///     `BarrierArrivalEntry` is the arrival record the shared-file hunk run carries.
/// Why:
///     The hunk planted cases build arrivals of this exact type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedArrivalEntry = Readonly<{ label: string; arrival: MarkerWait }>;
/// ```
use crate::scenario_arrival_barrier_prepared_commit::PreparedArrivalEntry as BarrierArrivalEntry;
/// Import the shared-file hunk content and expectation APIs.
/// What:
///     `FAR_HUNK`,
///     `FIRST_AGENT_LABEL`,
///     `FIRST_HUNK`,
///     `shared_hunk_content`,
///     `SharedHunkRun`,
///     `shared_non_overlapping_expectations` and `shared_overlap_expectations`.
/// Why:
///     The planted hunk runs call the same content and expectation helpers as the workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { sharedHunkContent } from './shared-file-hunk-fixture.ts';
/// import { sharedNonOverlappingExpectations, sharedOverlapExpectations } from './shared-file-hunk-expectations-fixture.ts';
/// ```
use crate::scenario_file_hunks::{
    FAR_HUNK,
    FIRST_AGENT_LABEL,
    FIRST_HUNK,
    SECOND_AGENT_LABEL,
    overlapping_second_start,
    shared_hunk_content,
};
use crate::scenario_file_hunks_expectations::{
    SharedHunkRun,
    shared_non_overlapping_expectations,
    shared_overlap_expectations,
};
/// Import the adjacent-edit content and expectation APIs.
/// What:
///     `AdjacentPlacement`,
///     `FIRST_AGENT_LABEL`,
///     `FIRST_LINE_MIN`,
///     `SECOND_AGENT_LABEL`,
///     `adjacent_edit_content`,
///     `AdjacentRun`,
///     `PreparedArrivalEntry`,
///     `adjacent_expectations`,
/// plus the two arrival checks.
/// Why:
///     The planted adjacent runs call the same content and expectation helpers as the workload.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { adjacentEditContent } from './subsumption-adjacent-edits-fixture.ts';
/// import { adjacentExpectations } from './subsumption-adjacent-edits-expectations-fixture.ts';
/// ```
use crate::scenario_neighbor_edits_adjacent_edits::{
    AdjacentPlacement,
    FIRST_AGENT_LABEL as ADJACENT_FIRST_AGENT_LABEL,
    FIRST_LINE_MIN,
    SECOND_AGENT_LABEL as ADJACENT_SECOND_AGENT_LABEL,
    adjacent_edit_content,
};
use crate::scenario_neighbor_edits_adjacent_expectations::{
    AdjacentRun,
    PreparedArrivalEntry as AdjacentArrivalEntry,
    adjacent_expectations,
};
use super::workload_shared_edits_arrival_checks::{
    AdjacentArrivalChecks,
    SharedHunkArrivalChecks,
};
/// Import the typed reference corpus reader.
/// What:
///     `ReferenceDocument`,
/// `ReferenceFailureCase` and `reference_document` describe the captured cases.
/// Why:
///     The planted runs compare failed names with this durable oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('fixtures/workload-shared-edits/workload_shared_edits_cases.json', 'utf8'))
/// ```
use crate::workload_shared_edits_reference_fixtures::{
    ReferenceDocument,
    ReferenceFailureCase,
    reference_document,
};
/// Import the shared attempt and base-line helpers.
/// What:
///     `attempt_of` builds a synthetic attempt and `base_lines` builds the unit-test base.
/// Why:
///     Every planted run starts from these fixed unit-test records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // unit-test fixtures
/// ```
use crate::workload_shared_edits_test_support::{
    attempt_of,
    base_lines,
};

/// What:
///  A failed second-attempt finding that reports a replay conflict on the shared path.
/// Why:
///  The positive overlap case needs the event the conflict expectation recognizes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CONFLICT_FINDING = '{"schemaVersion":1,...,"code":"concurrent-commit/replay-conflict","message":"overlap on `shared.txt`"}\n';
/// ```
const CONFLICT_FINDING: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"core-finding\",\"trigger\":\"pre-forward\",\"coreId\":\"concurrent-commit\",\"code\":\"concurrent-commit/replay-conflict\",\"message\":\"overlap on `shared.txt`\"}\n";

/// What:
///  A failed second-attempt finding that reports already-committed instead of a conflict.
/// Why:
///  The planted overlap case proves the conflict expectation reads the finding code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ALREADY_COMMITTED_FINDING = '{"schemaVersion":1,...,"code":"concurrent-commit/already-committed"}\n';
/// ```
const ALREADY_COMMITTED_FINDING: &str = "{\"schemaVersion\":1,\"sequence\":0,\"type\":\"core-finding\",\"trigger\":\"pre-forward\",\"coreId\":\"concurrent-commit\",\"code\":\"concurrent-commit/already-committed\",\"message\":\"nothing is left to commit\"}\n";

/// What:
///  List the expectation names that did not hold in order.
/// Why:
///  The TypeScript unit tests assert each planted run's exact failed names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectations.filter((e) => !e.holds).map((e) => e.name)
/// ```
fn failed_names(expectations: &[ExpectationObservation]) -> Vec<String> {
    // What: Reserve one entry per failing expectation.
    // Why: The order matches the returned list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const failed = [];
    // ```
    let mut failed: Vec<String> = Vec::new();
    for expectation in expectations {
        if !expectation.holds {
            failed.push(expectation.name.clone());
        }
    }
    return failed;
}

/// What:
///  Find one captured failure case by name.
/// Why:
///  Each planted run names the captured list it must reproduce.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// document.authority.failedExpectationNames.find((entry) => entry.name === name)
/// ```
fn captured_failure<'a>(
    document: &'a ReferenceDocument,
    name: &str,
) -> &'a ReferenceFailureCase {
    // What: Search the captured authority rows for the named case.
    // Why: A missing case means the corpus and test drifted apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return document.authority.failedExpectationNames.find((entry) => entry.name === name);
    // ```
    return document
        .authority
        .failed_expectation_names
        .iter()
        .find(|entry| return entry.name == name)
        .unwrap_or_else(|| panic!("captured failure case {name} is missing"));
}

/// What:
///  Build the two marker arrivals used by the shared hunk cases.
/// Why:
///  The positive and planted hunk cases start with both agents at the marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [{ label: FIRST_AGENT_LABEL, arrival: 'marker' }, { label: SECOND_AGENT_LABEL, arrival: 'marker' }]
/// ```
fn barrier_arrivals() -> Vec<BarrierArrivalEntry> {
    // What: Return both marker arrivals in agent order.
    // Why: The preparation expectation checks every entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ label: FIRST_AGENT_LABEL, arrival: 'marker' }, { label: SECOND_AGENT_LABEL, arrival: 'marker' }];
    // ```
    return vec![
        BarrierArrivalEntry {
            label: String::from(FIRST_AGENT_LABEL),
            arrival: BarrierMarkerWait::Marker,
        },
        BarrierArrivalEntry {
            label: String::from(SECOND_AGENT_LABEL),
            arrival: BarrierMarkerWait::Marker,
        },
    ];
}

/// What:
///  Build adjacent-arrival entries with a chosen second outcome.
/// Why:
///  The planted settled-arrival case needs one non-marker outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [{ label: FIRST_AGENT_LABEL, arrival: 'marker' }, { label: SECOND_AGENT_LABEL, arrival: secondArrival }]
/// ```
fn adjacent_arrivals(second_arrival: AdjacentMarkerWait) -> Vec<AdjacentArrivalEntry> {
    // What: Return the first marker arrival and the configured second arrival.
    // Why: The adjacent run record carries this module's arrival type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [{ label: FIRST_AGENT_LABEL, arrival: 'marker' }, { label: SECOND_AGENT_LABEL, arrival: secondArrival }];
    // ```
    return vec![
        AdjacentArrivalEntry {
            label: String::from(ADJACENT_FIRST_AGENT_LABEL),
            arrival: AdjacentMarkerWait::Marker,
        },
        AdjacentArrivalEntry {
            label: String::from(ADJACENT_SECOND_AGENT_LABEL),
            arrival: second_arrival,
        },
    ];
}

/// What:
///  Check the planted shared and adjacent expectation failure lists against the corpus.
/// Why:
///  The unit tests' negative cases must fail the exact named expectations in both implementations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(failedNames(sharedNonOverlappingExpectations(run))).toEqual(['tip-holds-both-hunks']);
/// ```
#[test]
fn planted_expectation_failures_match_captured_case_lists() {
    // What: Parse the corpus and build the three unit-test base contents.
    // Why: Every planted case varies one field from these fixed runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const document = JSON.parse(readFileSync(...));
    // const base = baseLines();
    // ```
    let document = reference_document();
    let base = base_lines();
    let non_overlap = shared_hunk_content(base.as_slice(), FIRST_HUNK.min, FAR_HUNK.min);
    let overlap_first: usize = FIRST_HUNK.min;
    let overlap = shared_hunk_content(
        base.as_slice(),
        overlap_first,
        overlapping_second_start(overlap_first),
    );
    let adjacent = adjacent_edit_content(base.as_slice(), FIRST_LINE_MIN, AdjacentPlacement::After)
        .expect("the unit-test adjacent content builds");
    let shared_checks = SharedHunkArrivalChecks;
    let adjacent_checks = AdjacentArrivalChecks;
    // What: Build the far-apart tip-lost case and compare its failed name list.
    // Why: Only the combined-tip expectation must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failedNames(sharedNonOverlappingExpectations({ ..., tip: content.second }))).toEqual(['tip-holds-both-hunks']);
    // ```
    let tip_lost = SharedHunkRun {
        attempts: [
            attempt_of(FIRST_AGENT_LABEL, 0.0, non_overlap.first.as_str(), ""),
            attempt_of(
                crate::scenario_file_hunks::SECOND_AGENT_LABEL,
                0.0,
                non_overlap.second.as_str(),
                "",
            ),
        ],
        arrivals: barrier_arrivals(),
        tip: non_overlap.second.clone(),
        content: non_overlap.clone(),
    };
    assert_eq!(
        failed_names(&shared_non_overlapping_expectations(
            &shared_checks,
            &tip_lost
        )),
        captured_failure(&document, "non-overlap-tip-lost-first").failed
    );
    // What: Build the non-overlap case whose second capture already holds the combined text.
    // Why: The capture expectation must fail while the tip stays correct.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failedNames(sharedNonOverlappingExpectations({ ..., captured: content.combined }))).toEqual(['prepared-content-matches-intended']);
    // ```
    let combined_capture = SharedHunkRun {
        attempts: [
            attempt_of(FIRST_AGENT_LABEL, 0.0, non_overlap.first.as_str(), ""),
            attempt_of(
                crate::scenario_file_hunks::SECOND_AGENT_LABEL,
                0.0,
                non_overlap.combined.as_str(),
                "",
            ),
        ],
        arrivals: barrier_arrivals(),
        tip: non_overlap.combined.clone(),
        content: non_overlap.clone(),
    };
    assert_eq!(
        failed_names(&shared_non_overlapping_expectations(
            &shared_checks,
            &combined_capture
        )),
        captured_failure(&document, "non-overlap-second-captured-combined").failed
    );
    // What: Build the overlap case whose failed second attempt reports already-committed.
    // Why: Only the conflict-reported expectation must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failedNames(sharedOverlapExpectations({ ..., stderr: ALREADY_COMMITTED_FINDING }))).toEqual(['conflict-reported']);
    // ```
    let already_committed = SharedHunkRun {
        attempts: [
            attempt_of(FIRST_AGENT_LABEL, 0.0, overlap.first.as_str(), ""),
            attempt_of(
                crate::scenario_file_hunks::SECOND_AGENT_LABEL,
                1.0,
                overlap.second.as_str(),
                ALREADY_COMMITTED_FINDING,
            ),
        ],
        arrivals: barrier_arrivals(),
        tip: overlap.first.clone(),
        content: overlap.clone(),
    };
    assert_eq!(
        failed_names(&shared_overlap_expectations(
            &shared_checks,
            &already_committed
        )),
        captured_failure(&document, "overlap-already-committed-finding").failed
    );
    // What: Build the overlap case where both attempts land.
    // Why: Three expectations must fail together.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failedNames(sharedOverlapExpectations({ ..., second exit: 0 }))).toEqual(['first-lands', 'one-lands', 'conflict-reported']);
    // ```
    let both_land = SharedHunkRun {
        attempts: [
            attempt_of(FIRST_AGENT_LABEL, 0.0, overlap.first.as_str(), ""),
            attempt_of(
                crate::scenario_file_hunks::SECOND_AGENT_LABEL,
                0.0,
                overlap.second.as_str(),
                "",
            ),
        ],
        arrivals: barrier_arrivals(),
        tip: overlap.first.clone(),
        content: overlap.clone(),
    };
    assert_eq!(
        failed_names(&shared_overlap_expectations(&shared_checks, &both_land)),
        captured_failure(&document, "overlap-both-land").failed
    );
    // What: Build the overlap positive case with a conflict finding and verify no failures.
    // Why: This is the overlap scenario's conflict acceptance record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failedNames(sharedOverlapExpectations({ ..., stderr: CONFLICT_FINDING }))).toEqual([]);
    // ```
    let conflict = SharedHunkRun {
        attempts: [
            attempt_of(FIRST_AGENT_LABEL, 0.0, overlap.first.as_str(), ""),
            attempt_of(
                crate::scenario_file_hunks::SECOND_AGENT_LABEL,
                1.0,
                overlap.second.as_str(),
                CONFLICT_FINDING,
            ),
        ],
        arrivals: barrier_arrivals(),
        tip: overlap.first.clone(),
        content: overlap.clone(),
    };
    assert_eq!(
        failed_names(&shared_overlap_expectations(&shared_checks, &conflict)),
        Vec::<String>::new()
    );
    // What: Build the adjacent positive run and the tip-lost planted run.
    // Why: The second-landed-as-captured check must fail only when the tip lost the second edit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failedNames(adjacentExpectations({ ...adjacent, tip: content.first }))).toEqual(['second-landed-as-captured']);
    // ```
    let adjacent_attempts = [
        attempt_of(
            ADJACENT_FIRST_AGENT_LABEL,
            0.0,
            adjacent.first.as_str(),
            "",
        ),
        attempt_of(
            ADJACENT_SECOND_AGENT_LABEL,
            0.0,
            adjacent.second.as_str(),
            "",
        ),
    ];
    let adjacent_positive = AdjacentRun {
        attempts: adjacent_attempts.clone(),
        arrivals: adjacent_arrivals(AdjacentMarkerWait::Marker),
        tip: adjacent.second.clone(),
        content: adjacent.clone(),
        at: FIRST_LINE_MIN,
        placement: AdjacentPlacement::After,
    };
    assert_eq!(
        failed_names(&adjacent_expectations(
            &adjacent_positive,
            &adjacent_checks
        )),
        Vec::<String>::new()
    );
    let adjacent_tip_lost = AdjacentRun {
        attempts: adjacent_attempts,
        arrivals: adjacent_arrivals(AdjacentMarkerWait::Marker),
        tip: adjacent.first.clone(),
        content: adjacent.clone(),
        at: FIRST_LINE_MIN,
        placement: AdjacentPlacement::After,
    };
    assert_eq!(
        failed_names(&adjacent_expectations(
            &adjacent_tip_lost,
            &adjacent_checks
        )),
        captured_failure(&document, "adjacent-tip-lost-second").failed
    );
    // What: Build the adjacent settled-before-marker planted run.
    // Why: Only the preparation-arrival expectation must fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(failedNames(adjacentExpectations({ ..., arrivals: second settled }))).toEqual(['agents-prepared-before-either-landed']);
    // ```
    let adjacent_settled = AdjacentRun {
        attempts: [
            attempt_of(
                ADJACENT_FIRST_AGENT_LABEL,
                0.0,
                adjacent.first.as_str(),
                "",
            ),
            attempt_of(
                ADJACENT_SECOND_AGENT_LABEL,
                0.0,
                adjacent.second.as_str(),
                "",
            ),
        ],
        arrivals: adjacent_arrivals(AdjacentMarkerWait::Settled),
        tip: adjacent.second.clone(),
        content: adjacent,
        at: FIRST_LINE_MIN,
        placement: AdjacentPlacement::After,
    };
    assert_eq!(
        failed_names(&adjacent_expectations(
            &adjacent_settled,
            &adjacent_checks
        )),
        captured_failure(&document, "adjacent-settled-before-marker").failed
    );
}
