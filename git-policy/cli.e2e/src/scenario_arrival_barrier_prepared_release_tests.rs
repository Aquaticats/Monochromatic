//! What:
//!  Captured-fixture controls for prepared commit barrier metadata and releases.
//! Why:
//!  The cases pin observed constants,
//!  release file writes,
//!  overwrites and rejected directory states against the TypeScript oracle.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // prepared_commit_barrier_cases.json metadata and release controls
//! ```

use super::standin_tests::list_files;
use super::{
    LATER_PREPARED_OCCURRENCES,
    PHASE_SIGNAL_VARIABLE,
    PREPARED_OCCURRENCE,
    PREPARED_PHASE,
    marker_name,
    release_name,
    release_prepared_attempt,
};
use crate::concurrent_leftovers_barrier::BARRIER_TIMEOUT_MILLISECONDS;
use crate::concurrent_worker_test_support::fresh_root;
use crate::scenario_arrival_barrier_reference_fixtures::prepared_fixture;
use std::fs;
use std::path::PathBuf;

/// What:
///  Check that the prepared fixture names the captured source and observed constants.
/// Why:
///  The oracle must carry its revision and the production barrier must match its names and bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixture.source.revision).toBe('3e909bc1768f735e07e4d451267076a5b4a006cc');
/// ```
#[test]
fn prepared_fixture_metadata_matches_capture() {
    let fixture = prepared_fixture();
    assert_eq!(fixture.schema_version, 1);
    assert_eq!(
        fixture.source.revision,
        "3e909bc1768f735e07e4d451267076a5b4a006cc"
    );
    assert!(
        fixture
            .source
            .files
            .iter()
            .any(|file| return file.ends_with("prepared-commit-barrier-fixture.ts"))
    );
    assert!(!fixture.normalization.normalized_fields.is_empty());
    assert!(!fixture.normalization.note.is_empty());
    assert_eq!(
        fixture.constants.phase_signal_variable,
        PHASE_SIGNAL_VARIABLE
    );
    assert_eq!(fixture.constants.prepared_phase, PREPARED_PHASE);
    assert_eq!(fixture.constants.prepared_occurrence, PREPARED_OCCURRENCE);
    assert_eq!(
        fixture.constants.later_prepared_occurrences,
        LATER_PREPARED_OCCURRENCES
    );
    assert_eq!(fixture.constants.prepared_marker, marker_name());
    assert_eq!(
        fixture.constants.prepared_release,
        release_name(PREPARED_OCCURRENCE)
    );
    assert_eq!(
        fixture.constants.barrier_timeout_milliseconds,
        BARRIER_TIMEOUT_MILLISECONDS
    );
}

/// What:
///  Replay every captured releasePreparedAttempt case.
/// Why:
///  Release files,
///  overwrites and missing or non-directory refusals must match TypeScript.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const testCase of fixture.releasePreparedAttempt) expect(actual).toEqual(testCase.output);
/// ```
#[tokio::test]
async fn release_prepared_attempt_cases_match_capture() {
    let fixture = prepared_fixture();
    for test_case in &fixture.release_prepared_attempt {
        let scratch = fresh_root("scenario-arrival-barrier-release-");
        let directory: PathBuf = scratch.path().join("agent-prepared");
        match test_case.input.setup.kind.as_str() {
            "directory" => {
                fs::create_dir_all(directory.as_path()).expect("the release directory is made");
                if let Some(files) = &test_case.input.setup.files {
                    for (name, content) in files {
                        fs::write(directory.join(name), content.as_str())
                            .expect("a release setup file is written");
                    }
                }
            }
            "file" => {
                fs::write(directory.as_path(), "not a directory")
                    .expect("the setup file is written");
            }
            "missing" => {}
            other => panic!("unknown release setup kind {other}"),
        }
        let outcome = release_prepared_attempt(directory.as_path()).await;
        if test_case.output.rejected {
            let message: String = outcome.expect_err("the release case rejects");
            let rejection = test_case
                .output
                .rejection
                .as_ref()
                .expect("a rejected case records its rejection");
            let code: &str = rejection
                .code
                .as_deref()
                .expect("the release rejection records its error code");
            assert!(
                crate::concurrent_leftovers_fixture::error_mentions_code(message.as_str(), code),
                "{}: {message}",
                test_case.name
            );
            assert!(test_case.output.files.is_none());
        } else {
            outcome.expect("the release case succeeds");
            assert_eq!(
                Some(list_files(directory.as_path())),
                test_case.output.files,
                "{}",
                test_case.name
            );
        }
    }
}
