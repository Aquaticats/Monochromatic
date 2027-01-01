//! What:
//!  Shared assertion and input helpers for the client death workload controls.
//! Why:
//!  Several controls compare the ledger with the same live reports and build the same scenario seed and trace.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // shared helpers for the workload checks
//! ```

/// Import the trace and expectation records.
/// What:
///     `CommitShapeTrace` and `ExpectationObservation` are part of the context and result types.
/// Why:
///     Workload controls construct one trace and judge returned expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expectations = ExpectationObservation[];
/// ```
use git_policy_cli_e2e::commit_invariants_observation::ExpectationObservation;
use git_policy_cli_e2e::commit_shape_trace::CommitShapeTrace;
/// Import ledger records.
/// What:
///     `WorkloadLedger` holds the snapshot and `AttemptRecord` is one settled attempt.
/// Why:
///     Report comparisons read attempt labels and outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const attempts = ledger.snapshot().attempts;
/// ```
use git_policy_cli_e2e::concurrent_report_ledger::WorkloadLedger;
use git_policy_cli_e2e::concurrent_report_ledger_model::AttemptRecord;
/// Import seeded source derivation.
/// What:
///     `SeededRandom` and `derive_seed_from_number` match the lifecycle's scenario fork.
/// Why:
///     Controls derive workload decisions as the suite does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createSeededRandom(deriveSeed({ seed, label: `${name}@2.56.1` })).fork('workload')
/// ```
use git_policy_cli_e2e::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};
/// Import JSON and ordered map types.
/// What:
///     `Value` parses the live reports and `BTreeMap` compares exit maps.
/// Why:
///     The existing TypeScript reports are the live oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.parse(text)
/// ```
use serde_json::Value;
use std::collections::BTreeMap;

/// What:
///  Build an empty commit-shape trace for workload contexts.
/// Why:
///  These workloads do not replay trace shapes but the context type carries one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { schemaVersion: 1, source: '', commitCount: 0, pathCount: 0, commits: [] }
/// ```
pub fn empty_trace() -> CommitShapeTrace {
    return CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
}

/// What:
///  Build the workload generator for one scenario and run seed.
/// Why:
///  The lifecycle derives a scenario source and forks `workload` before calling the definition.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// createSeededRandom(deriveSeed({ seed, label: `${name}@2.56.1` })).fork('workload')
/// ```
pub fn workload_random(
    name: &str,
    seed: u32,
) -> SeededRandom {
    let derived = derive_seed_from_number(f64::from(seed), format!("{name}@2.56.1"));
    let scenario = SeededRandom::new(derived);
    return scenario.fork("workload");
}

/// What:
///  Read one captured live report row for a scenario.
/// Why:
///  The existing TypeScript reports are the live comparison oracle for names,
///  statuses and attempt exits.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// report.rows.find(row => row.scenario === name)
/// ```
fn report_row(
    report_text: &str,
    scenario: &str,
) -> Option<Value> {
    let report: Value = serde_json::from_str(report_text).expect("a live report is JSON");
    let rows = report["rows"].as_array().expect("report rows are a list");
    for row in rows {
        if row["scenario"].as_str() == Some(scenario) {
            return Some(row.clone());
        }
    }
    return None;
}

/// What:
///  Check ledger attempts against every live report row for one scenario.
/// Why:
///  Attempt labels and accepted exits must match the captured TypeScript runs on all three seeds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const row of rows) expect(exitsOf(attempts)).toEqual(row.exits);
/// ```
pub fn assert_matches_live_reports(
    scenario: &str,
    attempts: &[AttemptRecord],
) {
    let reports: [&str; 3] = [
        include_str!("../../fixtures/concurrent-commit-suite/current-service/seed-0.json"),
        include_str!("../../fixtures/concurrent-commit-suite/current-service/seed-1.json"),
        include_str!("../../fixtures/concurrent-commit-suite/current-service/seed-4294967295.json"),
    ];
    for report_text in reports {
        let row =
            report_row(report_text, scenario).expect("the live report holds the assigned scenario");
        assert_eq!(
            row["result"].as_str(),
            Some("PASS"),
            "{scenario} live report status"
        );
        let exits = row["exits"].as_array().expect("report exits are a list");
        assert_eq!(exits.len(), attempts.len(), "{scenario} exit label count");
        let mut expected: BTreeMap<String, String> = BTreeMap::new();
        for entry in exits {
            let text = entry.as_str().expect("an exit entry is text");
            let (label, value) = text
                .split_once('=')
                .expect("an exit entry joins label and value");
            let _previous = expected.insert(label.to_owned(), value.to_owned());
        }
        let mut actual: BTreeMap<String, String> = BTreeMap::new();
        for attempt in attempts {
            let value = if attempt.killed {
                String::from("killed")
            } else if attempt.outcome.exit_code == 0.0 {
                String::from("0")
            } else {
                format!("{}", attempt.outcome.exit_code as i64)
            };
            let _previous = actual.insert(attempt.label.clone(), value);
        }
        assert_eq!(actual, expected, "{scenario} attempt exits");
    }
}

/// What:
///  Return the scenario's ledger attempts after one workload run.
/// Why:
///  The snapshot owns the attempts while the ledger borrows end after the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ledger.snapshot().attempts
/// ```
pub fn snapshot_attempts(ledger: &WorkloadLedger) -> Vec<AttemptRecord> {
    return ledger.snapshot().attempts;
}

/// What:
///  Return expectation names in returned order.
/// Why:
///  Report and observation comparisons preserve expectation order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expectations.map(entry => entry.name)
/// ```
pub fn expectation_names(expectations: &[ExpectationObservation]) -> Vec<String> {
    return expectations
        .iter()
        .map(|entry| return entry.name.clone())
        .collect();
}

/// What:
///  Check every expectation holds true.
/// Why:
///  The fake process and marker arrangement satisfy every scenario expectation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of expectations) expect(entry.holds).toBe(true);
/// ```
pub fn assert_all_hold(expectations: &[ExpectationObservation]) {
    for entry in expectations {
        assert!(entry.holds, "{} did not hold: {}", entry.name, entry.detail);
    }
}
