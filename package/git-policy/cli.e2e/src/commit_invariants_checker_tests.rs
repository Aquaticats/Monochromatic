//! What:
//!  Ported unit tests of the pure invariant checker.
//! Why:
//!  Each test mirrors one TypeScript `it` case from `invariant.unit.test.ts`
//!  with realistic concrete observations supplied directly in Rust.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // await describe({ name: checkInvariants.name, children: [...] });
//! ```

/// Import the checker under test.
/// What:
///     `check_invariants` is the pure run checker.
/// Why:
///     These controls exercise the public API the runner calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkInvariants } from './invariant-fixture.ts';
/// ```
use super::super::check_invariants;
/// Import shared clean observation and assertion helpers.
/// What:
///     These helpers build the known-good records and convert violations for assertions.
/// Why:
///     All checker cases share one definition of a clean run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cleanObservation, goodAttempt, ... } from './test-support.ts';
/// ```
use super::support::{
    clean_observation,
    good_attempt,
    good_landing,
    invariant_names,
    invariants_for,
    present,
    strings,
};
/// Import the observation record types used by the test fixtures.
/// What:
///     These types build typed observations via the shared test helpers.
/// Why:
///     Each control mutates one field of a known-good observation to isolate one invariant.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptObservation, ContentState, ... } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::{
    AttemptObservation,
    AuxiliaryObservation,
    ContentState,
    ExpectationObservation,
    FsckObservation,
    HookObservation,
    LandingObservation,
    PathLanding,
    RunObservation,
    StagedDifference,
    Violation,
    WorktreeExpectation,
};

/// What:
///  Check that a clean run passes and merged acceptable content passes.
/// Why:
///  Mirrors the TypeScript `accepts a clean run, including merged content and harness-staged paths` case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('accepts a clean run, including merged content and harness-staged paths', ...);
/// ```
#[test]
fn check_invariants_accepts_a_clean_run_including_merged_content_and_harness_staged_paths() {
    assert_eq!(
        check_invariants(&clean_observation()),
        Vec::<Violation>::new()
    );
    let mut merged_attempt: AttemptObservation = good_attempt();
    let mut merged_landing: LandingObservation = good_landing();
    merged_landing.paths = vec![PathLanding {
        path: "a.txt".to_owned(),
        landed: present("merged"),
        acceptable: vec![present("captured"), present("merged")],
    }];
    merged_attempt.landings = vec![merged_landing];
    assert_eq!(invariants_for(merged_attempt), strings(&[]));
}

/// What:
///  Check that exit-zero attempts must land exactly once.
/// Why:
///  Mirrors the TypeScript `requires exit-0 attempts to land exactly once` case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('requires exit-0 attempts to land exactly once', ...);
/// ```
#[test]
fn check_invariants_requires_exit_zero_attempts_to_land_exactly_once() {
    let mut no_landing: AttemptObservation = good_attempt();
    no_landing.landings = Vec::new();
    assert_eq!(invariants_for(no_landing), strings(&["landed-once"]));
    let mut two_landings: AttemptObservation = good_attempt();
    two_landings.landings = vec![good_landing(), good_landing()];
    assert_eq!(invariants_for(two_landings), strings(&["landed-once"]));
}

/// What:
///  Check that failed attempts land only with a matching commit-landed event.
/// Why:
///  Mirrors the TypeScript `forbids failed attempts from landing unless commit-landed names the commit` case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('forbids failed attempts from landing unless commit-landed names the commit', ...);
/// ```
#[test]
fn check_invariants_forbids_failed_attempts_from_landing_unless_commit_landed_names_the_commit() {
    let mut failed_with_landing: AttemptObservation = good_attempt();
    failed_with_landing.exit_code = 1;
    assert_eq!(
        invariants_for(failed_with_landing),
        strings(&["landed-once"])
    );
    let mut failed_without_landing: AttemptObservation = good_attempt();
    failed_without_landing.exit_code = 1;
    failed_without_landing.landings = Vec::new();
    assert_eq!(invariants_for(failed_without_landing), strings(&[]));
    let mut event_names_commit: AttemptObservation = good_attempt();
    event_names_commit.exit_code = 2;
    event_names_commit.landed_event_oid = Some(good_landing().oid);
    assert_eq!(invariants_for(event_names_commit), strings(&[]));
    let mut event_names_other: AttemptObservation = good_attempt();
    event_names_other.exit_code = 2;
    let other_oid: String = "b".repeat(good_landing().oid.len());
    event_names_other.landed_event_oid = Some(other_oid);
    assert_eq!(invariants_for(event_names_other), strings(&["landed-once"]));
}

/// What:
///  Check that a killed attempt lands at most once.
/// Why:
///  Mirrors the TypeScript `lets a killed attempt land at most once` case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('lets a killed attempt land at most once', ...);
/// ```
#[test]
fn check_invariants_lets_a_killed_attempt_land_at_most_once() {
    let mut killed_no_landing: AttemptObservation = good_attempt();
    killed_no_landing.exit_code = -1;
    killed_no_landing.killed = true;
    killed_no_landing.landings = Vec::new();
    assert_eq!(invariants_for(killed_no_landing), strings(&[]));
    let mut killed_one_landing: AttemptObservation = good_attempt();
    killed_one_landing.exit_code = -1;
    killed_one_landing.killed = true;
    assert_eq!(invariants_for(killed_one_landing), strings(&[]));
    let mut killed_two_landings: AttemptObservation = good_attempt();
    killed_two_landings.exit_code = -1;
    killed_two_landings.killed = true;
    killed_two_landings.landings = vec![good_landing(), good_landing()];
    assert_eq!(
        invariants_for(killed_two_landings),
        strings(&["landed-once"])
    );
}

/// What:
///  Check branch,
///  scope and landed-bytes reporting.
/// Why:
///  Mirrors the TypeScript `reports wrong bytes, wrong branch, and out-of-scope paths` case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports wrong bytes, wrong branch, and out-of-scope paths', ...);
/// ```
#[test]
fn check_invariants_reports_wrong_bytes_wrong_branch_and_out_of_scope_paths() {
    let mut wrong_landing: LandingObservation = good_landing();
    wrong_landing.on_expected_branch = false;
    wrong_landing.changed_paths = vec!["a.txt".to_owned(), "other.txt".to_owned()];
    wrong_landing.paths = vec![PathLanding {
        path: "a.txt".to_owned(),
        landed: ContentState::Absent,
        acceptable: vec![present("captured")],
    }];
    let mut wrong_attempt: AttemptObservation = good_attempt();
    wrong_attempt.landings = vec![wrong_landing];
    assert_eq!(
        invariants_for(wrong_attempt),
        strings(&["landed-branch", "landed-scope", "landed-bytes"])
    );
}

/// What:
///  Check remote and hook obligations apply only when relevant.
/// Why:
///  Mirrors the TypeScript remote containment and hook facts case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('requires remote containment and hook facts only where they apply', ...);
/// ```
#[test]
fn check_invariants_requires_remote_containment_and_hook_facts_only_where_they_apply() {
    let mut missing_landing: LandingObservation = good_landing();
    missing_landing.remote_contains = false;
    missing_landing.hooks = Some(HookObservation {
        editor_trailer: Some(false),
        after_commit_records: Some(2),
        signature_valid: Some(false),
    });
    let mut missing_attempt: AttemptObservation = good_attempt();
    missing_attempt.landings = vec![missing_landing];
    assert_eq!(
        invariants_for(missing_attempt),
        strings(&[
            "remote-contains",
            "editor-trailer",
            "after-commit-work-once",
            "signature-valid",
        ])
    );
    let mut optional_landing: LandingObservation = good_landing();
    optional_landing.remote_contains = false;
    optional_landing.hooks = Some(HookObservation::default());
    let mut optional_attempt: AttemptObservation = good_attempt();
    optional_attempt.requires_remote = false;
    optional_attempt.landings = vec![optional_landing];
    assert_eq!(invariants_for(optional_attempt), strings(&[]));
}

/// What:
///  Check amended published history exemption and rejection surfacing.
/// Why:
///  Mirrors the TypeScript amended published history case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('exempts commits on an amended published history ...', ...);
/// ```
#[test]
fn check_invariants_exempts_amended_published_history_only_with_surfaced_rejection() {
    let mut amended_landing: LandingObservation = good_landing();
    amended_landing.remote_contains = false;
    amended_landing.on_amended_published_history = true;
    let mut surfaced_attempt: AttemptObservation = good_attempt();
    surfaced_attempt.push_rejection_surfaced = true;
    surfaced_attempt.landings = vec![amended_landing.clone()];
    assert_eq!(invariants_for(surfaced_attempt), strings(&[]));
    let mut missing_surface_attempt: AttemptObservation = good_attempt();
    missing_surface_attempt.landings = vec![amended_landing.clone()];
    assert_eq!(
        invariants_for(missing_surface_attempt),
        strings(&["push-rejection-surfaced"])
    );
    let mut unamended_landing: LandingObservation = amended_landing;
    unamended_landing.on_amended_published_history = false;
    let mut unamended_attempt: AttemptObservation = good_attempt();
    unamended_attempt.push_rejection_surfaced = true;
    unamended_attempt.landings = vec![unamended_landing];
    assert_eq!(
        invariants_for(unamended_attempt),
        strings(&["remote-contains"])
    );
}

/// What:
///  Check event issue reporting for attempts and auxiliaries.
/// Why:
///  Mirrors the TypeScript `reports event issues of attempts and auxiliaries` case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports event issues of attempts and auxiliaries', ...);
/// ```
#[test]
fn check_invariants_reports_event_issues_of_attempts_and_auxiliaries() {
    let mut attempt_with_issue: AttemptObservation = good_attempt();
    attempt_with_issue.event_issues = vec!["exit 0 with a blocking event".to_owned()];
    assert_eq!(
        invariants_for(attempt_with_issue),
        strings(&["exit-events"])
    );
    let mut observation: RunObservation = clean_observation();
    observation.auxiliaries = vec![AuxiliaryObservation {
        label: "add".to_owned(),
        exit_code: 128,
        must_succeed: true,
        event_issues: vec!["malformed".to_owned()],
        stderr_tail: None,
    }];
    let violations: Vec<Violation> = check_invariants(&observation);
    assert_eq!(
        invariant_names(&violations),
        strings(&["command-succeeds", "exit-events"])
    );
}

/// What:
///  Check reporting for worktree,
///  index,
///  leftovers,
///  unsettled work,
///  fsck and expectations.
/// Why:
///  Mirrors the TypeScript lost-worktree and repository-state case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// it('reports lost worktree edits, index reverts, drift, leftovers, ...', ...);
/// ```
#[test]
fn check_invariants_reports_repository_state_and_expectation_failures() {
    let mut observation: RunObservation = clean_observation();
    observation.worktree = vec![WorktreeExpectation {
        path: "a.txt".to_owned(),
        expected: present("captured"),
        actual: ContentState::Absent,
    }];
    observation.staged = vec![
        StagedDifference {
            path: "a.txt".to_owned(),
            expected_by_harness: false,
            reverts_landed_content: true,
        },
        StagedDifference {
            path: "c.txt".to_owned(),
            expected_by_harness: false,
            reverts_landed_content: false,
        },
    ];
    observation.leftovers = vec![".git/index.lock".to_owned()];
    observation.unsettled_work = vec!["claimed/push-a".to_owned()];
    observation.fsck = FsckObservation {
        exit_code: 0,
        output: "broken link".to_owned(),
    };
    observation.expectations = vec![ExpectationObservation {
        name: "all-commits-succeed".to_owned(),
        holds: false,
        detail: "w1 exited 2".to_owned(),
    }];
    let violations: Vec<Violation> = check_invariants(&observation);
    assert_eq!(
        invariant_names(&violations),
        strings(&[
            "worktree-preserved",
            "index-no-revert",
            "index-matches-head",
            "no-leftovers",
            "after-commit-work-settles",
            "fsck-clean",
            "all-commits-succeed",
        ])
    );
}
