//! What:
//!  Replays the committed mutation record corpus against the Rust port.
//! Why:
//!  Every captured TypeScript value,
//!  refusal and filesystem state is a durable oracle for the ported records.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const fixture of fixtures) for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Replay of the per-attempt report fixture.
#[path = "campaign_record_fixture_cases/attempts.rs"]
mod attempts;
/// Filesystem setup and comparison helpers for fixture replay.
#[path = "campaign_record_fixture_cases/filesystem_state_comparison.rs"]
mod filesystem_state_comparison;
/// Input field extraction helpers for the replay modules.
#[path = "campaign_record_fixture_cases/input_fields.rs"]
mod input_fields;
/// Value conversion and comparison helpers for fixture replay.
#[path = "campaign_record_fixture_cases/json_value_comparison.rs"]
mod json_value_comparison;
/// Replay of the campaign ledger fixture.
#[path = "campaign_record_fixture_cases/ledger.rs"]
mod ledger;
/// Replay of the protocol record fixture.
#[path = "campaign_record_fixture_cases/protocol.rs"]
mod protocol;
/// Replay outcome types and the shared fixture case driver.
#[path = "campaign_record_fixture_cases/replay_support.rs"]
mod replay_support;
/// Replay of the campaign report fixture.
#[path = "campaign_record_fixture_cases/report.rs"]
mod report;
/// Replay of the campaign resume fixture.
#[path = "campaign_record_fixture_cases/resume.rs"]
mod resume;

/// What:
///  Replays every captured protocol record case.
/// Why:
///  The protocol writer must keep its file shape and directory errors.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(protocolFixture, operations);
/// ```
#[test]
fn campaign_protocol_fixture_cases_match_typescript_capture() {
    protocol::replay();
}

/// What:
///  Replays every captured ledger case.
/// Why:
///  Campaign keys,
///  identities,
///  lists and attempt directories must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(ledgerFixture, operations);
/// ```
#[test]
fn campaign_ledger_fixture_cases_match_typescript_capture() {
    ledger::replay();
}

/// What:
///  Replays every captured per-attempt report case.
/// Why:
///  Outcome readers,
///  mutant names and file copiers must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(attemptsFixture, operations);
/// ```
#[test]
fn campaign_report_attempts_fixture_cases_match_typescript_capture() {
    attempts::replay();
}

/// What:
///  Replays every captured campaign report case.
/// Why:
///  Overlay,
///  status,
///  plan counts and composed report files must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(reportFixture, operations);
/// ```
#[test]
fn campaign_report_fixture_cases_match_typescript_capture() {
    report::replay();
}

/// What:
///  Replays every captured campaign resume case.
/// Why:
///  Attempt opening,
///  protocol writing and seeding must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayFixture(resumeFixture, operations);
/// ```
#[test]
fn campaign_resume_fixture_cases_match_typescript_capture() {
    resume::replay();
}
