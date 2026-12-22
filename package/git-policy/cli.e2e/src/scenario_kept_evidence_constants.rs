//! What:
//!  The reference namespaces,
//!  pruning words and timing values the kept-evidence readers and judgement share.
//! Why:
//!  The phase-kill scenarios and their controls must spell the wrapper's exact
//!  reference names and log name,
//!  and the wait between settle reads follows the TypeScript constants.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './scenario-kept-reference-fixture.ts'
//! ```

/// What:
///  Namespace of the per-worktree scratch reference a landing keeps a batch's
///  objects on until its branch write removes it.
/// Why:
///  A kill before the branch move can leave one of these references,
///  and the scenario checks that recovery removes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SCRATCH_REFERENCE_NAMESPACE = 'refs/worktree/cli-git-service/';
/// ```
pub const SCRATCH_REFERENCE_NAMESPACE: &str = "refs/worktree/cli-git-service/";

/// What:
///  Namespace of the reference a commit that did not land is kept on.
/// Why:
///  The judgement lists only references under this prefix and reads their commit subjects.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_REFERENCE_NAMESPACE = 'refs/cli-git/kept/';
/// ```
pub const KEPT_REFERENCE_NAMESPACE: &str = "refs/cli-git/kept/";

/// What:
///  Suffix of the rescue form of a kept reference.
/// Why:
///  A rescue reference is the name beside the batch's own and is accepted as a kept name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_REFERENCE_RESCUE_SUFFIX = '-rescue';
/// ```
pub const KEPT_REFERENCE_RESCUE_SUFFIX: &str = "-rescue";

/// What:
///  Log inside the common Git directory that records each kept reference the pruning pass removed.
/// Why:
///  The scenario reads the same JSON lines file the wrapper writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PRUNED_KEPT_REFERENCE_LOG_NAME = 'monochromatic-git-policy-cli-kept-references.jsonl';
/// ```
pub const PRUNED_KEPT_REFERENCE_LOG_NAME: &str =
    "monochromatic-git-policy-cli-kept-references.jsonl";

/// What:
///  The pruning reason for a kept reference whose commit a branch,
///  remote-tracking reference or tag reaches.
/// Why:
///  The judgement accepts a pruning record only for this reason and with branch reachability.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH = 'reached-a-branch';
/// ```
pub const KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH: &str = "reached-a-branch";

/// What:
///  Prefix of every attempt token the harness puts in a commit message.
/// Why:
///  Subject checks find bracketed markers with this prefix and compare them with agent tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ATTEMPT_TOKEN_PREFIX = 'E2E-TOKEN-';
/// ```
pub const ATTEMPT_TOKEN_PREFIX: &str = "E2E-TOKEN-";

/// What:
///  Pause between reads of the kept references while the maintenance pass runs,
///  in milliseconds.
/// Why:
///  The settle wait polls no faster than the TypeScript fixture does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_REFERENCE_SETTLE_STEP_MS = 10;
/// ```
pub const KEPT_REFERENCE_SETTLE_STEP_MS: u64 = 10;

/// What:
///  Longest wait for the pruning pass to remove a kept reference a branch reaches,
///  in milliseconds.
/// Why:
///  The settle wait stops at the same ceiling as the TypeScript fixture.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const KEPT_REFERENCE_SETTLE_MS = 10_000;
/// ```
pub const KEPT_REFERENCE_SETTLE_MS: u64 = 10_000;
