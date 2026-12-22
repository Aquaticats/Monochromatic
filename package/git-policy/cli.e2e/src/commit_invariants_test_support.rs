//! What:
//!  Shared fixtures and assertion helpers for the invariant checker unit tests.
//! Why:
//!  Each ported TypeScript test starts from one clean observation and changes only the field it tests.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // const GOOD_LANDING = ...; const CLEAN = ...;
//! ```

/// Import the pure checker so the attempt helper can run a full observation.
/// What:
///     `check_invariants` is called by the shared `invariants_for` helper.
/// Why:
///     Attempt-focused tests share one wrapper instead of repeating clean observation setup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkInvariants } from './invariant-fixture.ts';
/// ```
use super::super::check_invariants;
/// Import the observation record types used to build test fixtures.
/// What:
///     They are the same records the production checker consumes.
/// Why:
///     At least one test type is in this module's public interface signatures.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type {
///   AttemptObservation,
///   AuxiliaryObservation,
///   ContentState,
///   ExpectationObservation,
///   FsckObservation,
///   HookObservation,
///   LandingObservation,
///   PathLanding,
///   RunObservation,
///   StagedDifference,
///   Violation,
///   WorktreeExpectation,
/// } from './invariant-model-fixture.ts';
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
///  Length of a Git SHA-1 object ID in hexadecimal characters.
/// Why:
///  Test commit IDs derive their length from Git's object format instead of a bare number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GIT_SHA1_HEX_LENGTH = 40;
/// ```
const GIT_SHA1_HEX_LENGTH: usize = 40;

/// What:
///  Build present content with the given digest text.
/// Why:
///  Tests need small readable digests while still using the typed content state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function present(digest: string): ContentState {
///   return { state: 'present', digest };
/// }
/// ```
pub fn present(digest: &str) -> ContentState {
    // What: `to_owned` copies the test digest into an owned `String`.
    // Why: `ContentState::Present` owns its digest field.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { state: 'present', digest };
    // ```
    return ContentState::Present {
        digest: digest.to_owned(),
    };
}

/// What:
///  Build one landing that satisfies every landing invariant.
/// Why:
///  Each test starts from a good landing and changes only the field under test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GOOD_LANDING: LandingObservation = { ... };
/// ```
pub fn good_landing() -> LandingObservation {
    let good_oid: String = "a".repeat(GIT_SHA1_HEX_LENGTH);
    return LandingObservation {
        oid: good_oid,
        on_expected_branch: true,
        changed_paths: vec!["a.txt".to_owned()],
        paths: vec![PathLanding {
            path: "a.txt".to_owned(),
            landed: present("captured"),
            acceptable: vec![present("captured"), present("merged")],
        }],
        remote_contains: true,
        on_amended_published_history: false,
        hooks: Some(HookObservation {
            editor_trailer: Some(true),
            after_commit_records: Some(1),
            signature_valid: Some(true),
        }),
    };
}

/// What:
///  Build one successful attempt with one good landing.
/// Why:
///  Attempt tests replace one field or the landing list to isolate a failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const GOOD_ATTEMPT: AttemptObservation = { ... };
/// ```
pub fn good_attempt() -> AttemptObservation {
    return AttemptObservation {
        label: "w0".to_owned(),
        exit_code: 0,
        killed: false,
        selected_paths: vec!["a.txt".to_owned()],
        landings: vec![good_landing()],
        event_issues: Vec::new(),
        landed_event_oid: None,
        requires_remote: true,
        push_rejection_surfaced: false,
    };
}

/// What:
///  Build an observation that satisfies every invariant.
/// Why:
///  Every run check test starts from a clean observation and injects one defect set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLEAN: RunObservation = { ... };
/// ```
pub fn clean_observation() -> RunObservation {
    return RunObservation {
        attempts: vec![good_attempt()],
        auxiliaries: vec![AuxiliaryObservation {
            label: "add".to_owned(),
            exit_code: 0,
            must_succeed: true,
            event_issues: Vec::new(),
            stderr_tail: None,
        }],
        worktree: vec![WorktreeExpectation {
            path: "a.txt".to_owned(),
            expected: present("captured"),
            actual: present("captured"),
        }],
        staged: vec![StagedDifference {
            path: "b.txt".to_owned(),
            expected_by_harness: true,
            reverts_landed_content: false,
        }],
        leftovers: Vec::new(),
        unsettled_work: Vec::new(),
        fsck: FsckObservation {
            exit_code: 0,
            output: String::new(),
        },
        expectations: vec![ExpectationObservation {
            name: "all-commits-succeed".to_owned(),
            holds: true,
            detail: String::new(),
        }],
    };
}

/// What:
///  Convert string slices to owned strings for assertions.
/// Why:
///  Violation names are owned `String` values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function strings(values: string[]): string[] {
///   return values;
/// }
/// ```
pub fn strings(values: &[&str]) -> Vec<String> {
    let mut output: Vec<String> = Vec::new();
    for value in values {
        // What: Copy each expected name into an owned `String`.
        // Why: The compared violation names are owned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // output.push(value);
        // ```
        output.push((*value).to_owned());
    }
    return output;
}

/// What:
///  Collect only invariant names from checker output.
/// Why:
///  The TypeScript tests mostly assert the ordered invariant name list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function names(violations: Violation[]): string[] {
///   return violations.map(violation => violation.invariant);
/// }
/// ```
pub fn invariant_names(violations: &[Violation]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for violation in violations {
        // What: Clone the invariant name for the assertion list.
        // Why: The violations slice is borrowed for this call only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // names.push(violation.invariant);
        // ```
        names.push(violation.invariant.clone());
    }
    return names;
}

/// What:
///  Check an observation with one attempt substituted.
/// Why:
///  Attempt-focused cases share the clean run's other fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function invariantsFor(attempt: AttemptObservation): string[] {
///   return checkInvariants({ ...CLEAN, attempts: [attempt] }).map(v => v.invariant);
/// }
/// ```
pub fn invariants_for(attempt: AttemptObservation) -> Vec<String> {
    let mut observation: RunObservation = clean_observation();
    observation.attempts = vec![attempt];
    let violations: Vec<Violation> = check_invariants(&observation);
    return invariant_names(&violations);
}
