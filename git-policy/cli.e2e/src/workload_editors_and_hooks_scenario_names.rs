//! What:
//!  Names,
//!  labels,
//!  paths and fixed text shared by the editors and hooks baseline workloads.
//! Why:
//!  The scenario definitions,
//!  expectations and tests name the same fixed values as the TypeScript reference modules.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './scenario-baseline-editor-fixture.ts' and './scenario-baseline-hook-fixture.ts'
//! ```

/// What:
///  Scenario name of the editor trailer baseline.
/// Why:
///  Dispatch and captured fixture cases use this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'baseline-editor-trailer'
/// ```
pub const EDITOR_TRAILER_SCENARIO: &str = "baseline-editor-trailer";

/// What:
///  Scenario name of the kill-after-landing baseline.
/// Why:
///  Dispatch and captured fixture cases use this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'baseline-sigkill-after-landing'
/// ```
pub const SIGKILL_AFTER_LANDING_SCENARIO: &str = "baseline-sigkill-after-landing";

/// What:
///  Scenario name of the configured-hooks baseline.
/// Why:
///  Dispatch and captured fixture cases use this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'baseline-hooks-config'
/// ```
pub const HOOKS_CONFIG_SCENARIO: &str = "baseline-hooks-config";

/// What:
///  Scenario name of the SSH signing baseline.
/// Why:
///  Dispatch and captured fixture cases use this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'baseline-ssh-signing'
/// ```
pub const SSH_SIGNING_SCENARIO: &str = "baseline-ssh-signing";

/// What:
///  Scenario name of the checker positive control.
/// Why:
///  Dispatch and captured fixture cases use this exact name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'baseline-checker-positive-control'
/// ```
pub const CHECKER_POSITIVE_CONTROL_SCENARIO: &str = "baseline-checker-positive-control";

/// What:
///  First repository path in the baseline scenarios.
/// Why:
///  Seed text,
///  rewrites and attempt paths all name this repository file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'a.txt'
/// ```
pub const FIRST_PATH: &str = "a.txt";

/// What:
///  Second repository path in the two-commit baseline scenarios.
/// Why:
///  Seed text,
///  rewrites and attempt paths all name this repository file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'b.txt'
/// ```
pub const SECOND_PATH: &str = "b.txt";

/// What:
///  Text size in bytes of files the baselines write.
/// Why:
///  The editor trailer,
///  kill and checker scenarios synthesize files with this exact target size.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const FILE_BYTES = 400;
/// ```
pub const FILE_BYTES: f64 = 400.0;

/// What:
///  Label of the first edited commit attempt.
/// Why:
///  The attempt label determines its token and rewrite fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'edited-a'
/// ```
pub const EDITED_A_LABEL: &str = "edited-a";

/// What:
///  Label of the second edited commit attempt.
/// Why:
///  The attempt label determines its token and rewrite fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'edited-b'
/// ```
pub const EDITED_B_LABEL: &str = "edited-b";

/// What:
///  Label of the first hooked or signed commit attempt.
/// Why:
///  The attempt label determines its token and rewrite fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'hooked-a'
/// ```
pub const HOOKED_A_LABEL: &str = "hooked-a";

/// What:
///  Label of the second hooked or signed commit attempt.
/// Why:
///  The attempt label determines its token and rewrite fork.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'hooked-b'
/// ```
pub const HOOKED_B_LABEL: &str = "hooked-b";

/// What:
///  Label of the commit the kill-after-landing baseline kills.
/// Why:
///  The attempt label determines its token and kept commit search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'killed'
/// ```
pub const KILLED_LABEL: &str = "killed";

/// What:
///  Label of the follow-up commit after the kill.
/// Why:
///  The attempt label determines its token and record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'follow-up'
/// ```
pub const FOLLOW_UP_LABEL: &str = "follow-up";

/// What:
///  Label of the recovery wrapper command.
/// Why:
///  The auxiliary ledger record prints this label.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'recovery status'
/// ```
pub const RECOVERY_STATUS_LABEL: &str = "recovery status";

/// What:
///  Label of the landed commit in the checker positive control.
/// Why:
///  The attempt label determines its token and ledger record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'landed'
/// ```
pub const LANDED_LABEL: &str = "landed";

/// What:
///  Expectation name for the kill arrival check.
/// Why:
///  Reports and captured cases print this exact expectation name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'victim-reached-point'
/// ```
pub const VICTIM_REACHED_POINT_NAME: &str = "victim-reached-point";

/// What:
///  Expectation name for the unique landed killed commit.
/// Why:
///  Reports and captured cases print this exact expectation name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'killed-commit-landed-once'
/// ```
pub const KILLED_COMMIT_LANDED_ONCE_NAME: &str = "killed-commit-landed-once";

/// What:
///  Expectation name for the follow-up commit success check.
/// Why:
///  Reports and captured cases print this exact expectation name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'follow-up-commit-succeeds'
/// ```
pub const FOLLOW_UP_COMMIT_SUCCEEDS_NAME: &str = "follow-up-commit-succeeds";
