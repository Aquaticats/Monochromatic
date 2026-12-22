//! What:
//!  Shared scenario inputs,
//!  stand-in object names and empty trace builder for workload controls.
//! Why:
//!  Replay and rejection cases use the same jitter value,
//!  text sizes and fake commit names.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const MAX_JITTER_MS = 40;
//! const fakeOid = (c: string) => c.repeat(40);
//! ```

use super::fixture::GIT_OBJECT_NAME_HEX_LENGTH;
use git_policy_cli_e2e::commit_shape_trace::CommitShapeTrace;

/// What:
///  Largest start jitter the captured TypeScript scenario supplies.
/// Why:
///  The separate concurrent-paths Rust module owns this value in production,
///  and tests pass it here like the coordinator does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const MAX_JITTER_MS = 40;
/// ```
pub(crate) const CAPTURED_MAX_JITTER_MILLISECONDS: f64 = 40.0;

/// What:
///  Target size of partially staged bytes in the lint-staged baseline.
/// Why:
///  The captured TypeScript `stagePartially` helper synthesizes 600-byte staged text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// size: 600
/// ```
pub(crate) const STAGED_TEXT_BYTES: f64 = 600.0;

/// What:
///  Target size of the baseline amend's replacement bytes.
/// Why:
///  The captured TypeScript baseline synthesizes 400-byte replacement text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// size: 400
/// ```
pub(crate) const BASELINE_AMEND_FILE_BYTES: f64 = 400.0;

/// What:
///  Target size of the amend-during-commits replacement bytes.
/// Why:
///  The captured TypeScript scenario synthesizes 300-byte replacement text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// size: 300
/// ```
pub(crate) const AMEND_DURING_COMMITS_FILE_BYTES: f64 = 300.0;

/// What:
///  Number of wrapper commits that meet at the concurrent amend barrier.
/// Why:
///  The amend-during-commits scenario starts three bystanders and the amend together.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BYSTANDERS = 3;
/// const participants = BYSTANDERS + 1;
/// ```
pub(crate) const CONCURRENT_AMEND_PARTICIPANTS: usize = 4;

/// What:
///  Build a fixed forty-hexadecimal-digit stand-in Git object name.
/// Why:
///  Fake process answers must normalize to the fixture `<oid>` placeholder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// character.repeat(40)
/// ```
pub(crate) fn fake_oid(character: char) -> String {
    // What: Repeat one hexadecimal digit to Git object name length.
    // Why: Normalization replaces isolated forty-hex runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return character.repeat(GIT_OBJECT_NAME_HEX_LENGTH);
    // ```
    return character.to_string().repeat(GIT_OBJECT_NAME_HEX_LENGTH);
}

/// What:
///  Build an empty committed trace for workloads that do not inspect it.
/// Why:
///  The scenario context contract requires one trace reference.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { schemaVersion: 1, source: '', commitCount: 0, pathCount: 0, commits: [] }
/// ```
pub(crate) fn empty_trace() -> CommitShapeTrace {
    // What: Construct an empty trace document.
    // Why: These workloads never read trace commits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { schemaVersion: 1, source: '', commitCount: 0, pathCount: 0, commits: [] };
    // ```
    return CommitShapeTrace {
        schema_version: 1,
        source: String::new(),
        commit_count: 0,
        path_count: 0,
        commits: Vec::new(),
    };
}
