//! What:
//!  Captured-fixture controls for repository options,
//!  metadata and the kill expectation helpers.
//! Why:
//!  The TypeScript capture pins option fields,
//!  exact seed bytes and every expectation branch.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // captured repository options and expectation controls
//! ```

/// Import the typed fixture readers and records.
/// What:
///     The fixture reader returns options cases and metadata.
/// Why:
///     Tests compare typed fields and exact seed bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const fixture = JSON.parse(...);
/// ```
use super::workload_editors_and_hooks_fixture::{
    FixtureMetadata,
    repository_options_fixture,
};
/// Import the scenario name and expectation name constants.
/// What:
///     These constants are the exact strings the fixture compares.
/// Why:
///     The tests assert names and details directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // expectation names and scenario names
/// ```
use super::workload_editors_and_hooks_scenario_names::{
    CHECKER_POSITIVE_CONTROL_SCENARIO,
    EDITOR_TRAILER_SCENARIO,
    HOOKS_CONFIG_SCENARIO,
    KILLED_COMMIT_LANDED_ONCE_NAME,
    SIGKILL_AFTER_LANDING_SCENARIO,
    SSH_SIGNING_SCENARIO,
    VICTIM_REACHED_POINT_NAME,
};
/// Import the kill expectation helpers.
/// What:
///     `victim_reached_expectation` and `killed_commit_landed_once_expectation` are the production helpers under test.
/// Why:
///     The timeout and multiline branches are tested without waiting or running a commit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// victimReachedExpectation(arrival); killedCommitLandedOnceExpectation(landed)
/// ```
use super::workload_editors_and_hooks_sigkill::{
    killed_commit_landed_once_expectation,
    victim_reached_expectation,
};
/// Import the public repository option builder.
/// What:
///     `repository_options` is the production function under test.
/// Why:
///     Cases call the same entry the catalog runner calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// definition.repository(random)
/// ```
use super::{
    SCENARIO_NAMES,
    repository_options,
    unknown_scenario_message,
};
use crate::concurrent_catalog_scenario_outcome::ALL_COMMITS_SUCCEED_NAME;
use crate::concurrent_report_work_record_wait::PushRecordWait;
use crate::concurrent_repository_model::{
    RepositoryHookMode,
    RepositoryHooks,
    RepositoryWorktree,
};
use crate::seeded_random::{
    SeededRandom,
    derive_seed_from_number,
};

/// What:
///  Check the shared capture metadata of one fixture document.
/// Why:
///  A fixture whose source revision or file map drifted is not the recorded oracle.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(fixture.sourceRevision).toBe('63a2f3e1edf...');
/// ```
fn check_metadata(metadata: &FixtureMetadata) {
    assert_eq!(metadata.schema_version, 1, "fixture schema version");
    assert_eq!(
        metadata.source_revision, "63a2f3e1edf08e978d3cb8f015de90bc5863381d",
        "captured source revision"
    );
    assert_eq!(
        metadata.captured_files.len(),
        metadata.file_revisions.len(),
        "every captured file has a revision"
    );
    assert!(
        metadata.captured_files.contains(&String::from(
            "package/git-policy/cli/e2e/scenario-baseline-editor-fixture.ts"
        )),
        "the editor fixture is captured"
    );
    assert!(
        metadata.captured_files.contains(&String::from(
            "package/git-policy/cli/e2e/scenario-baseline-hook-fixture.ts"
        )),
        "the hook fixture is captured"
    );
    assert!(
        !metadata.normalization.note.is_empty(),
        "normalization note is stated"
    );
}

/// What:
///  Check every captured repository option case on the three chosen seeds.
/// Why:
///  The option table must reproduce the TypeScript seed bytes and optional field presence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const c of options.cases) expect(definition.repository(fork)).toEqual(c.expected);
/// ```
#[test]
fn repository_options_match_captured_cases() {
    let fixture = repository_options_fixture();
    check_metadata(&fixture.metadata);
    assert_eq!(fixture.cases.len(), 15, "five scenarios on three seeds");
    for case in &fixture.cases {
        let label: String = format!("{}@{}", case.scenario, case.git_version);
        let scenario_seed: u32 = derive_seed_from_number(f64::from(case.seed), label.as_str());
        let scenario_random = SeededRandom::new(scenario_seed);
        let mut repository_random = scenario_random.fork("repository");
        let actual = repository_options(case.scenario.as_str(), &mut repository_random)
            .unwrap_or_else(|error| {
                panic!("{}: repository options failed: {error}", case.scenario)
            });
        let expected = &case.expected;
        assert_eq!(
            actual.worktree.as_str(),
            expected.worktree.as_str(),
            "{} worktree",
            case.scenario
        );
        let expected_worktree: RepositoryWorktree =
            RepositoryWorktree::from_word(expected.worktree.as_str())
                .expect("captured worktree word is known");
        assert_eq!(
            actual.worktree, expected_worktree,
            "{} worktree enum",
            case.scenario
        );
        assert_eq!(
            actual.hooks.as_str(),
            expected.hooks.as_str(),
            "{} hooks",
            case.scenario
        );
        let expected_hooks: RepositoryHooks = RepositoryHooks::from_word(expected.hooks.as_str())
            .expect("captured hooks word is known");
        assert_eq!(actual.hooks, expected_hooks, "{} hooks enum", case.scenario);
        let actual_events: Vec<&str> = actual
            .hook_events
            .iter()
            .map(|event| return event.word())
            .collect();
        let expected_events: Vec<&str> = expected.hook_events.iter().map(String::as_str).collect();
        assert_eq!(
            actual_events, expected_events,
            "{} hook events",
            case.scenario
        );
        let actual_mode: Option<&str> = actual.hook_mode.map(RepositoryHookMode::as_str);
        assert_eq!(
            actual_mode,
            expected.hook_mode.as_deref(),
            "{} hook mode",
            case.scenario
        );
        assert_eq!(
            actual.signing, expected.signing,
            "{} signing",
            case.scenario
        );
        assert_eq!(
            actual.editor_trailer, expected.editor_trailer,
            "{} editor trailer",
            case.scenario
        );
        assert_eq!(
            actual.after_commit_records, expected.after_commit_records,
            "{} after-commit records",
            case.scenario
        );
        assert_eq!(
            actual.seed_files.len(),
            expected.seed_files.len(),
            "{} seed file count",
            case.scenario
        );
        for (file, expected_file) in actual.seed_files.iter().zip(expected.seed_files.iter()) {
            assert_eq!(file.path, expected_file.path, "{} seed path", case.scenario);
            assert_eq!(
                file.bytes, expected_file.bytes.0,
                "{} seed bytes for {}",
                case.scenario, expected_file.path
            );
        }
    }
}

/// What:
///  Check that unsupported scenario names are refused with every valid name.
/// Why:
///  A dispatch table must not silently select another scenario.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error(`unknown scenario ${name} ...`)
/// ```
#[test]
fn unknown_scenario_is_rejected() {
    let mut random = SeededRandom::new(0);
    let error = repository_options("baseline-unknown", &mut random)
        .expect_err("an unknown scenario name is refused");
    assert_eq!(error, unknown_scenario_message("baseline-unknown"));
    assert!(
        error.contains("baseline-unknown"),
        "error names the bad input"
    );
    for name in SCENARIO_NAMES {
        assert!(error.contains(name), "error lists valid scenario {name}");
    }
    assert!(SCENARIO_NAMES.contains(&EDITOR_TRAILER_SCENARIO));
    assert!(SCENARIO_NAMES.contains(&SIGKILL_AFTER_LANDING_SCENARIO));
    assert!(SCENARIO_NAMES.contains(&HOOKS_CONFIG_SCENARIO));
    assert!(SCENARIO_NAMES.contains(&SSH_SIGNING_SCENARIO));
    assert!(SCENARIO_NAMES.contains(&CHECKER_POSITIVE_CONTROL_SCENARIO));
}

/// What:
///  Check every arrival and landed-token branch of the kill expectations.
/// Why:
///  Timeout and multiline branches must be pinned without a sixty-second wait or race.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// victimReachedExpectation('timeout'); killedCommitLandedOnceExpectation('a\nb')
/// ```
#[test]
fn sigkill_expectations_cover_all_branches() {
    let record = victim_reached_expectation(PushRecordWait::Record);
    assert_eq!(record.name, VICTIM_REACHED_POINT_NAME);
    assert!(record.holds);
    assert_eq!(
        record.detail,
        "victim record before its push record appeared"
    );
    let settled = victim_reached_expectation(PushRecordWait::Settled);
    assert!(settled.holds);
    assert_eq!(
        settled.detail,
        "victim settled before its push record appeared"
    );
    let timeout = victim_reached_expectation(PushRecordWait::Timeout);
    assert!(!timeout.holds);
    assert_eq!(
        timeout.detail,
        "victim timeout before its push record appeared"
    );
    let empty = killed_commit_landed_once_expectation("");
    assert_eq!(empty.name, KILLED_COMMIT_LANDED_ONCE_NAME);
    assert!(!empty.holds);
    assert_eq!(empty.detail, "the killed commit's token names no commit");
    let one = killed_commit_landed_once_expectation("aaaa");
    assert!(one.holds);
    assert_eq!(
        one.detail,
        "the killed commit's token names several commits"
    );
    let several = killed_commit_landed_once_expectation("aaaa\nbbbb");
    assert!(!several.holds);
    assert_eq!(
        several.detail,
        "the killed commit's token names several commits"
    );
    assert_eq!(ALL_COMMITS_SUCCEED_NAME, "all-commits-succeed");
}
