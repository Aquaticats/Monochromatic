//! What:
//!  Replays the committed campaign file lifecycle corpus against the Rust port.
//! Why:
//!  Every captured TypeScript accepted value,
//!  refusal and filesystem state is a durable oracle for the ported modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of fixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

use monochromatic_empty_home as _;

/// Replay of the campaign-attempt cases.
#[path = "campaign_files_fixture_cases/campaign_attempt_cases.rs"]
mod campaign_attempt_cases;
/// Replay of the campaign-files and fs-guards cases.
#[path = "campaign_files_fixture_cases/campaign_files_pure_cases.rs"]
mod campaign_files_pure_cases;
/// Replay of the campaign-lock cases.
#[path = "campaign_files_fixture_cases/campaign_lock_cases.rs"]
mod campaign_lock_cases;
/// Replay of the claim-files cases.
#[path = "campaign_files_fixture_cases/claim_files_cases.rs"]
mod claim_files_cases;
/// Replay of the directory-watch cases.
#[path = "campaign_files_fixture_cases/directory_watch_cases.rs"]
mod directory_watch_cases;
/// Shared fixture tokens,
///  setup materialization and filesystem comparison.
#[path = "campaign_files_fixture_cases/fixture_context_and_tree.rs"]
mod fixture_context_and_tree;
/// Fixture case driver and ordered value comparison.
#[path = "campaign_files_fixture_cases/fixture_driver.rs"]
mod fixture_driver;
/// JSON conversion,
///  normalization and input field helpers.
#[path = "campaign_files_fixture_cases/fixture_value_helpers.rs"]
mod fixture_value_helpers;
/// Replay of the owner-claim cases.
#[path = "campaign_files_fixture_cases/owner_claim_cases.rs"]
mod owner_claim_cases;
/// Shared owner-claim outcome JSON builders.
#[path = "campaign_files_fixture_cases/owner_claim_fixture_values.rs"]
mod owner_claim_fixture_values;
/// Replay of the sync-written-path cases.
#[path = "campaign_files_fixture_cases/sync_written_path_cases.rs"]
mod sync_written_path_cases;

/// What:
///  Replays every captured campaign-files and fs-guards case.
/// Why:
///  Pure builders,
///  JSON bytes and rejection messages must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayCampaignFilesFixture();
/// ```
#[test]
fn campaign_files_pure_reference_cases_match_typescript() {
    campaign_files_pure_cases::replay();
}

/// What:
///  Replays every captured sync-written-path case.
/// Why:
///  Sync success,
///  status,
///  spawn and timeout messages must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replaySyncFixture();
/// ```
#[test]
fn sync_written_path_reference_cases_match_typescript() {
    sync_written_path_cases::replay();
}

/// What:
///  Replays every captured claim-files case.
/// Why:
///  Publication,
///  tombstones,
///  reads and sync-failure cleanup must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayClaimFilesFixture();
/// ```
#[test]
fn claim_files_reference_cases_match_typescript() {
    claim_files_cases::replay();
}

/// What:
///  Replays every captured owner-claim case.
/// Why:
///  Claims,
///  liveness,
///  races and tombstones must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayOwnerClaimFixture();
/// ```
#[test]
fn owner_claim_reference_cases_match_typescript() {
    owner_claim_cases::replay();
}

/// What:
///  Replays every captured campaign-lock case.
/// Why:
///  Lock lifecycle,
///  legacy refusals and contention must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayCampaignLockFixture();
/// ```
#[test]
fn campaign_lock_reference_cases_match_typescript() {
    campaign_lock_cases::replay();
}

/// What:
///  Replays every captured directory-watch case.
/// Why:
///  Change,
///  quiet,
///  closed and missing-directory behavior must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayDirectoryWatchFixture();
/// ```
#[test]
fn directory_watch_reference_cases_match_typescript() {
    directory_watch_cases::replay();
}

/// What:
///  Replays every captured campaign-attempt case.
/// Why:
///  Campaign opening,
///  identity refusals and prepared attempts must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // replayCampaignAttemptFixture();
/// ```
#[test]
fn campaign_attempt_reference_cases_match_typescript() {
    campaign_attempt_cases::replay();
}
