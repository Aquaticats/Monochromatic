//! What:
//!  Captured-fixture controls for the adjacent-edit subsumption expectations.
//! Why:
//!  The reference cases pin the successful run and each planted failure the TypeScript unit test checks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // scenario-subsumption-fixture.unit.test.ts describe('adjacent shared-file expectations')
//! ```

/// Import the production expectations and typed integration trait under test.
/// What:
///     `adjacent_expectations`,
/// `prepared_content_expectation`,
///     `PreparedBarrierExpectations`,
/// `PreparedArrivalEntry` and `AdjacentRun`
///     are this module's public surface.
/// Why:
///     The captured cases call the same operations the parent will connect to the preparation module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { adjacentExpectations, preparedContentExpectation } from './subsumption-adjacent-edits-expectations-fixture.ts';
/// ```
use super::{
    AdjacentRun,
    PREPARED_CONTENT_MATCHES_NAME,
    PreparedArrivalEntry,
    PreparedBarrierExpectations,
    adjacent_expectations,
    prepared_content_expectation,
};
/// Import the expectation record returned by the preparation trait methods.
/// What:
///     `ExpectationObservation` carries a name,
///     holds flag and detail text.
/// Why:
///     The fixture and trait return this exact record shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ExpectationObservation = { name: string; holds: boolean; detail: string };
/// ```
use crate::commit_invariants_observation::ExpectationObservation;
/// Import the marker wait outcome words.
/// What:
///     `MarkerWait` has `Marker`,
/// `Settled` and `Timeout` variants.
/// Why:
///     Fixture arrival words map to this enum carried by `PreparedArrivalEntry`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PreparedArrival = 'marker' | 'settled' | 'timeout';
/// ```
use crate::concurrent_leftovers_barrier::MarkerWait;
/// Import the finished attempt record type.
/// What:
///     `AttemptRecord` carries the label,
///     captured bytes and settled outcome used by the fixture spy assertions.
/// Why:
///     The integration seam passes these records to the preparation checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::AttemptRecord;
/// Import the adjacent content types and agent labels.
/// What:
///     `AdjacentEditContent`,
/// `AdjacentPlacement`,
///     `FIRST_AGENT_LABEL`,
/// `SECOND_AGENT_LABEL` and `SHARED_PATH`
///     describe the intended content the checks must receive.
/// Why:
///     The spy verifies the exact labels,
/// path and intended text handed to the preparation helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FIRST_AGENT_LABEL, SECOND_AGENT_LABEL, SHARED_PATH } from './subsumption-adjacent-edits-fixture.ts';
/// ```
use crate::scenario_neighbor_edits_adjacent_edits::{
    AdjacentEditContent,
    AdjacentPlacement,
    FIRST_AGENT_LABEL,
    SECOND_AGENT_LABEL,
    SHARED_PATH,
};
/// Import the shared capture metadata record types.
/// What:
///     `SourceFixture` and `NormalizationFixture` name the captured revision,
///     captured files and normalization limit note.
/// Why:
///     The fixture test verifies those fields are recorded beside the cases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { revision: string; files: string[] }
/// ```
use serde::Deserialize;
/// Import a thread-local call counter for the fixture spy.
/// What:
///     `Cell<usize>` holds an interior-mutable count inside a shared-reference trait method,
///     a sibling of `RefCell` which allows replacing the whole value.
/// Why:
///     The trait methods take `&self` and the test verifies each was called once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let calls = 0;
/// ```
use std::cell::Cell;

/// What:
///  Source revision and captured file paths recorded by the fixture.
/// Why:
///  The oracle names the TypeScript files whose behavior it captured.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { revision: string; files: string[] }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct SourceFixture {
    /// Captured TypeScript revision.
    revision: String,
    /// Captured source file paths.
    files: Vec<String>,
}

/// What:
///  Normalization limits recorded by the fixture.
/// Why:
///  The tests confirm the capture declares every normalized field and its limits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { normalizedFields: string[]; note: string }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NormalizationFixture {
    /// Output fields the capture normalized.
    normalized_fields: Vec<String>,
    /// Explanation of normalization limits.
    note: String,
}

/// What:
///  One captured preparation arrival entry.
/// Why:
///  The fixture stores the arrival word as text that maps to the shared marker enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { label: string; arrival: 'marker' | 'settled' | 'timeout' }
/// ```
#[derive(Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct ArrivalFixture {
    /// Agent label.
    label: String,
    /// Captured arrival word.
    arrival: String,
}

/// What:
///  One captured adjacent-edit run input.
/// Why:
///  The expectations read both attempts,
///  arrivals,
///  tip,
///  content,
///  edited line and placement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// AdjacentRun
/// ```
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct RunFixture {
    /// First and second finished attempts.
    attempts: [AttemptRecord; 2],
    /// Preparation marker wait entries.
    arrivals: Vec<ArrivalFixture>,
    /// Branch tip text.
    tip: String,
    /// Intended content of both preparations.
    content: AdjacentEditContent,
    /// Line the first agent edited.
    at: i64,
    /// Placement of the second agent's edit.
    placement: AdjacentPlacement,
}

/// What:
///  One captured expectation case.
/// Why:
///  It pairs the run inputs with the complete expected expectation records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { id: string; run: AdjacentRun; preparedContent: Expectations[number]; expectations: Expectations }
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExpectationCaseFixture {
    /// Case name from the capture.
    id: String,
    /// Run inputs for the case.
    run: RunFixture,
    /// Captured direct prepared-content expectation result.
    prepared_content: ExpectationObservation,
    /// Complete captured expectation list.
    expectations: Vec<ExpectationObservation>,
}

/// What:
///  Complete adjacent-expectations fixture document.
/// Why:
///  One typed root exposes metadata and every captured expectation case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(readFileSync('adjacent_expectations_cases.json', 'utf8'))
/// ```
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct ExpectationsFixture {
    /// Fixture schema version.
    schema_version: u32,
    /// Captured source revision and files.
    source: SourceFixture,
    /// Captured normalization limits.
    normalization: NormalizationFixture,
    /// Captured expectation cases.
    cases: Vec<ExpectationCaseFixture>,
}

/// What:
///  Read the committed adjacent-expectations reference fixture.
/// Why:
///  Every expectation control compares against the same captured TypeScript output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(await readFile('adjacent_expectations_cases.json', 'utf8'));
/// ```
fn fixture() -> ExpectationsFixture {
    // What: Parse the JSON document embedded at compile time.
    // Why: The fixture is the durable oracle and needs no filesystem setup.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.parse(await readFile(...));
    // ```
    return serde_json::from_str(include_str!(
        "../fixtures/scenario-neighbor-edits/adjacent_expectations_cases.json"
    ))
    .expect("the adjacent expectations fixture is JSON");
}

/// What:
///  Map one captured arrival word to the shared marker wait enum.
/// Why:
///  Fixture JSON stores words while the trait seam carries the typed enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// row.arrival as PreparedArrival
/// ```
fn marker_wait_from_word(word: &str) -> MarkerWait {
    // What: Match the three captured arrival words and reject every other text.
    // Why: A typo in a fixture must not silently become a settled or marker arrival.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // switch (word) { case 'marker': ...; case 'settled': ...; case 'timeout': ...; default: throw ... }
    // ```
    let arrival: MarkerWait = match word {
        "marker" => MarkerWait::Marker,
        "settled" => MarkerWait::Settled,
        "timeout" => MarkerWait::Timeout,
        _ => panic!("unknown prepared arrival word {word}"),
    };
    // What: Check the enum's own word matches the captured text.
    // Why: The shared enum's spelling must stay the fixture's spelling.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(arrival).toBe(word);
    // ```
    assert_eq!(arrival.as_str(), word);
    // What: Return the mapped marker wait outcome.
    // Why: The run record carries the shared enum value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return arrival;
    // ```
    return arrival;
}

/// What:
///  Build the production adjacent run record from one fixture run.
/// Why:
///  The expectations take the same typed record the scenario workload produces.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const run: AdjacentRun = row.run;
/// ```
fn adjacent_run_from_fixture(run: RunFixture) -> AdjacentRun {
    // What: Destructure the captured run fields.
    // Why: Arrivals need conversion while the other fields already have production types.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { attempts, arrivals, tip, content, at, placement } = run;
    // ```
    let RunFixture {
        attempts,
        arrivals,
        tip,
        content,
        at,
        placement,
    } = run;
    // What: Convert each captured arrival entry to the typed seam record.
    // Why: The preparation trait reads labels and marker wait outcomes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const preparedArrivals = arrivals.map((entry) => ({ label: entry.label, arrival: entry.arrival }));
    // ```
    let mut prepared_arrivals: Vec<PreparedArrivalEntry> = Vec::with_capacity(arrivals.len());
    for entry in arrivals {
        prepared_arrivals.push(PreparedArrivalEntry {
            label: entry.label,
            arrival: marker_wait_from_word(entry.arrival.as_str()),
        });
    }
    // What: Return the production run record.
    // Why: The expectations and spy assertions read its fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { attempts, arrivals: preparedArrivals, tip, content, at, placement };
    // ```
    return AdjacentRun {
        attempts,
        arrivals: prepared_arrivals,
        tip,
        content,
        at,
        placement,
    };
}

/// What:
///  Test double for the preparation-barrier expectations owned by another module.
/// Why:
///  The parent supplies the real implementation later;
///  this double checks every argument and returns the captured observation,
///  so no preparation logic is duplicated here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const checks = { preparedAttemptsExpectation, capturedTextExpectation };
/// ```
struct FixturePreparedChecks {
    /// Arrival entries the preparation check must receive.
    expected_arrivals: Vec<PreparedArrivalEntry>,
    /// Attempt records the captured-text check must receive.
    expected_attempts: [AttemptRecord; 2],
    /// Intended content the captured-text check must receive.
    expected_content: AdjacentEditContent,
    /// Captured observation the arrival check returns.
    prepared_attempts_result: ExpectationObservation,
    /// Captured observation the captured-text check returns.
    captured_text_result: ExpectationObservation,
    /// Number of arrival check calls.
    prepared_attempts_calls: Cell<usize>,
    /// Number of captured-text check calls.
    captured_text_calls: Cell<usize>,
}

/// Construction of the fixture spy from one captured case.
impl FixturePreparedChecks {
    /// What:
    ///  Build a spy pinned to one captured case's run and captured observations.
    /// Why:
    ///  Each call must receive exactly the run's arrivals and content and return the captured record.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// { expectedArrivals: run.arrivals, preparedAttemptsResult: row.expectations[0], capturedTextResult: row.preparedContent, ... }
    /// ```
    fn from_case(
        row: &ExpectationCaseFixture,
        run: &AdjacentRun,
    ) -> Self {
        // What: Read the captured arrival expectation from the first list entry.
        // Why: The preparation check returns the first expectation the run reports.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const preparedAttemptsResult = row.expectations[0];
        // ```
        let prepared_attempts_result: ExpectationObservation = row
            .expectations
            .first()
            .expect("a captured case has its arrival expectation")
            .clone();
        // What: Build the spy with zeroed call counters.
        // Why: Each test verifies the expectations called each helper exactly once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { expectedArrivals: run.arrivals, ... };
        // ```
        return Self {
            expected_arrivals: run.arrivals.clone(),
            expected_attempts: run.attempts.clone(),
            expected_content: run.content.clone(),
            prepared_attempts_result,
            captured_text_result: row.prepared_content.clone(),
            prepared_attempts_calls: Cell::new(0),
            captured_text_calls: Cell::new(0),
        };
    }
}

/// Implementation of the typed preparation-barrier integration seam.
impl PreparedBarrierExpectations for FixturePreparedChecks {
    /// What:
    ///  Check the arrival arguments and return the captured observation.
    /// Why:
    ///  The scenario must hand the run's ordered arrivals to the arrival check.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expect(arrivals).toEqual(run.arrivals); return captured;
    /// ```
    fn prepared_attempts_expectation(
        &self,
        arrivals: &[PreparedArrivalEntry],
    ) -> ExpectationObservation {
        // What: Count this call for the post-call assertion.
        // Why: The scenario calls the arrival check exactly once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls += 1;
        // ```
        self.prepared_attempts_calls
            .set(self.prepared_attempts_calls.get() + 1);
        // What: Compare the arrival list passed by the production code.
        // Why: Agent labels and wait outcomes must match the captured run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(arrivals).toEqual(this.expectedArrivals);
        // ```
        assert_eq!(arrivals, self.expected_arrivals.as_slice());
        // What: Return the captured observation for the scenario to place in order.
        // Why: The full expectation list comparison pins its position and fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.preparedAttemptsResult;
        // ```
        return self.prepared_attempts_result.clone();
    }

    /// What:
    ///  Check the captured-text arguments and return the captured observation.
    /// Why:
    ///  The scenario must pass its expectation name,
    ///  shared path,
    ///  attempts and intended label-to-text pairs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// expect({ name, path, attempts, intendedByLabel }).toEqual(...); return captured;
    /// ```
    fn captured_text_expectation(
        &self,
        name: &str,
        path: &str,
        attempts: &[AttemptRecord],
        intended_by_label: &[(&str, &str)],
    ) -> ExpectationObservation {
        // What: Count this call for the post-call assertion.
        // Why: The scenario calls the captured-text check exactly once per expectation building.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // calls += 1;
        // ```
        self.captured_text_calls
            .set(self.captured_text_calls.get() + 1);
        // What: Compare the expectation name and shared path.
        // Why: The captured record uses these exact identifiers.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(name).toBe('prepared-content-matches-intended');
        // expect(path).toBe('shared.txt');
        // ```
        assert_eq!(name, PREPARED_CONTENT_MATCHES_NAME);
        assert_eq!(path, SHARED_PATH);
        // What: Compare the attempts passed to the preparation helper.
        // Why: Both finished attempt records must be compared against intended text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(attempts).toEqual(this.expectedAttempts);
        // ```
        assert_eq!(attempts, self.expected_attempts.as_slice());
        // What: Build the intended pairs the production code must pass.
        // Why: Each agent label must map to its own captured intended text.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const expectedIntended = [[FIRST_AGENT_LABEL, content.first], [SECOND_AGENT_LABEL, content.second]];
        // ```
        let expected_intended: [(&str, &str); 2] = [
            (FIRST_AGENT_LABEL, self.expected_content.first.as_str()),
            (SECOND_AGENT_LABEL, self.expected_content.second.as_str()),
        ];
        // What: Compare the intended label-to-text pairs.
        // Why: A swapped or omitted pair would check the wrong agent's bytes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(intendedByLabel).toEqual(new Map(expectedIntended));
        // ```
        assert_eq!(intended_by_label, expected_intended.as_slice());
        // What: Return the captured observation for the scenario to place in order.
        // Why: The full expectation list comparison pins its position and fields.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return this.capturedTextResult;
        // ```
        return self.captured_text_result.clone();
    }
}

/// What:
///  Assert one captured expectation case through both public functions.
/// Why:
///  The per-case tests share the same spy and comparison while keeping the TypeScript test names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(adjacentExpectations(run)).toEqual(expected);
/// ```
fn assert_captured_expectation_case(case_id: &str) {
    // What: Read the fixture and find the named case.
    // Why: Each Rust test mirrors one named TypeScript case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const row = cases.find((entry) => entry.id === caseId);
    // ```
    let captured: ExpectationsFixture = fixture();
    let row: &ExpectationCaseFixture = captured
        .cases
        .iter()
        .find(|row| return row.id == case_id)
        .expect("the captured expectation case exists");
    // What: Build the production run record and the preparation spy.
    // Why: The spy stands in for the preparation module and checks every argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const run = row.run;
    // const checks = fixtureChecks(row, run);
    // ```
    let run: AdjacentRun = adjacent_run_from_fixture(row.run.clone());
    let checks: FixturePreparedChecks = FixturePreparedChecks::from_case(row, &run);
    // What: Run the complete adjacent expectation builder.
    // Why: Its ordered records must equal the captured TypeScript output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(adjacentExpectations(run)).toEqual(row.expectations);
    // ```
    let actual: Vec<ExpectationObservation> = adjacent_expectations(&run, &checks);
    assert_eq!(actual, row.expectations, "{case_id}");
    // What: Verify the two preparation checks were each called once.
    // Why: Missing or repeated checks would change report behavior.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(arrivalCalls).toBe(1);
    // expect(capturedTextCalls).toBe(1);
    // ```
    assert_eq!(checks.prepared_attempts_calls.get(), 1, "{case_id}");
    assert_eq!(checks.captured_text_calls.get(), 1, "{case_id}");
    // What: Build a fresh spy for the direct prepared-content helper.
    // Why: The exported helper must return the captured prepared-content record by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const directChecks = fixtureChecks(row, run);
    // ```
    let direct_checks: FixturePreparedChecks = FixturePreparedChecks::from_case(row, &run);
    // What: Run the direct prepared-content expectation helper.
    // Why: The fixture stores its output separately from the complete list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(preparedContentExpectation({ attempts: run.attempts, content: run.content })).toEqual(row.preparedContent);
    // ```
    let direct: ExpectationObservation =
        prepared_content_expectation(run.attempts.as_slice(), &run.content, &direct_checks);
    assert_eq!(direct, row.prepared_content, "{case_id}");
    // What: Verify only the captured-text check ran for the direct helper.
    // Why: The prepared-content helper must not call the arrival check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(directArrivalCalls).toBe(0);
    // expect(directCapturedTextCalls).toBe(1);
    // ```
    assert_eq!(direct_checks.prepared_attempts_calls.get(), 0, "{case_id}");
    assert_eq!(direct_checks.captured_text_calls.get(), 1, "{case_id}");
}

/// What:
///  Check fixture metadata and normalization limits.
/// Why:
///  The oracle must name its captured files and declare that nothing was normalized.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixture.source.files).toContain('.../subsumption-adjacent-edits-expectations-fixture.ts');
/// ```
#[test]
fn fixture_metadata_records_captured_files_and_limits() {
    // What: Read the committed fixture metadata.
    // Why: The cases stay valid only beside their captured source record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const captured = fixture;
    // ```
    let captured: ExpectationsFixture = fixture();
    assert_eq!(captured.schema_version, 1);
    assert!(!captured.source.revision.is_empty());
    assert!(captured
        .source
        .files
        .iter()
        .any(|file| return file.ends_with("subsumption-adjacent-edits-expectations-fixture.ts")));
    assert!(captured.normalization.normalized_fields.is_empty());
    assert!(!captured.normalization.note.is_empty());
}

/// What:
///  Replay the TypeScript case accepting two adjacent landed edits.
/// Why:
///  Every expectation must hold when both agents captured their intended content.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(adjacentExpectations(run), []);
/// ```
#[test]
fn accepts_two_adjacent_edits_that_land_with_the_second_agent_captured_bytes() {
    // What: Assert the captured successful run case.
    // Why: Its failing expectation list must be empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectFailures(adjacentExpectations(run), []);
    // ```
    assert_captured_expectation_case(
        "accepts-two-adjacent-edits-that-land-with-the-second-agent-captured-bytes",
    );
}

/// What:
///  Replay the TypeScript case rejecting a tip that lost the second edit.
/// Why:
///  The failing tip comparison must report `second-landed-as-captured`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(adjacentExpectations(run), ['second-landed-as-captured']);
/// ```
#[test]
fn rejects_a_tip_that_lost_the_second_agent_edit() {
    // What: Assert the captured lost-tip case.
    // Why: Its only failing expectation is the tip-byte check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectFailures(adjacentExpectations(run), ['second-landed-as-captured']);
    // ```
    assert_captured_expectation_case("rejects-a-tip-that-lost-the-second-agent-edit");
}

/// What:
///  Replay the TypeScript case rejecting a second agent that captured only the first edit.
/// Why:
///  The failing captured-content expectation must report `prepared-content-matches-intended`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(adjacentExpectations(run), ['prepared-content-matches-intended']);
/// ```
#[test]
fn rejects_a_second_agent_that_captured_only_the_first_edit() {
    // What: Assert the captured incomplete-preparation case.
    // Why: Its only failing expectation is the prepared-content check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectFailures(adjacentExpectations(run), ['prepared-content-matches-intended']);
    // ```
    assert_captured_expectation_case("rejects-a-second-agent-that-captured-only-the-first-edit");
}

/// What:
///  Replay the TypeScript case rejecting a first agent that failed as already committed.
/// Why:
///  The failing success expectation must report `all-commits-succeed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(adjacentExpectations(run), ['all-commits-succeed']);
/// ```
#[test]
fn rejects_a_first_agent_that_failed_as_already_committed() {
    // What: Assert the captured already-committed failure case.
    // Why: Its only failing expectation is the all-commits-succeed check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectFailures(adjacentExpectations(run), ['all-commits-succeed']);
    // ```
    assert_captured_expectation_case("rejects-a-first-agent-that-failed-as-already-committed");
}

/// What:
///  Replay the TypeScript case rejecting an agent that settled before the preparation marker.
/// Why:
///  The failing arrival expectation must report `agents-prepared-before-either-landed`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(adjacentExpectations(run), ['agents-prepared-before-either-landed']);
/// ```
#[test]
fn rejects_an_agent_that_settled_before_the_preparation_marker() {
    // What: Assert the captured settled-arrival case.
    // Why: Its only failing expectation is the preparation-marker check.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectFailures(adjacentExpectations(run), ['agents-prepared-before-either-landed']);
    // ```
    assert_captured_expectation_case("rejects-an-agent-that-settled-before-the-preparation-marker");
}

/// What:
///  Replay the additional captured placement boundary and middle-line success cases.
/// Why:
///  They pin the tip detail text and full expectation list for the other placements.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectFailures(adjacentExpectations(successfulRun({ at: 50, placement: 'before' })), []);
/// ```
#[test]
fn accepts_captured_boundary_and_middle_line_successes() {
    // What: Assert both extra successful placement cases.
    // Why: Their full expectation lists include placement-specific detail text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expectFailures(adjacentExpectations(run), []);
    // ```
    assert_captured_expectation_case("accepts-success-at-maximum-line-with-before-placement");
    assert_captured_expectation_case("accepts-success-at-middle-line-with-insert-placement");
}
