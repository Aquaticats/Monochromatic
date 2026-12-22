//! What:
//!  Test-only replay of the sibling pure checks used by observation fixtures.
//! Why:
//!  Leftover classification and push-rejection surfacing belong to their own ports,
//!  so the fixture reader supplies them to the observation modules through the read trait.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { classifyLeftovers } from './leftover-fixture.ts';
//! import { rejectionReachedPerson } from './push-rejection-fixture.ts';
//! ```

/// Import the ledger attempt and auxiliary records.
/// What:
///     `AttemptRecord` and `AuxiliaryRecord` supply the stderr and timing facts of rejection checks.
/// Why:
///     The replay implements the same pure rejection predicate the sibling module exposes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    AuxiliaryRecord,
};

/// Import shared JavaScript UTF-16 ordering for sorted leftover roots.
/// What:
///     `js_order` orders strings by UTF-16 code units.
/// Why:
///     The replay sorts distinct leftover roots like the TypeScript classifier.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// (left: string, right: string) => left.localeCompare(right)
/// ```
use git_policy_cli::extra_working_folders_for_one_project::copying_ignored_files_into_a_stage::worktree_copy_repository_path::js_order;

/// What:
///  Capture-store entries that persist between transactions.
/// Why:
///  Only other capture-store entries count as leftovers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PERSISTENT_CAPTURE_ENTRIES = new Set(['worktree-id', 'sequence', 'landed']);
/// ```
const PERSISTENT_CAPTURE_ENTRIES: [&str; 3] = ["worktree-id", "sequence", "landed"];

/// What:
///  Prefix of a current-name client scratch directory.
/// Why:
///  A killed client can leave one until the age sweep collects it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CLIENT_SCRATCH_PREFIX = 'monochromatic-git-policy-cli-service-';
/// ```
const CLIENT_SCRATCH_PREFIX: &str = "monochromatic-git-policy-cli-service-";

/// What:
///  Prefix of an earlier-name client scratch directory.
/// Why:
///  Older scratch directories remain leftovers wherever they stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const EARLIER_CLIENT_SCRATCH_PREFIX = 'cli-git-service-';
/// ```
const EARLIER_CLIENT_SCRATCH_PREFIX: &str = "cli-git-service-";

/// What:
///  Git's non-fast-forward refusal text.
/// Why:
///  A surfaced rejection must include this refusal reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NON_FAST_FORWARD = 'non-fast-forward';
/// ```
const NON_FAST_FORWARD: &str = "non-fast-forward";

/// What:
///  Wrapper note after a failed automatic push.
/// Why:
///  Together with the refusal reason it shows the rejection reached the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUSH_FAILED_NOTE = 'auto-push to origin failed';
/// ```
const PUSH_FAILED_NOTE: &str = "auto-push to origin failed";

/// What:
///  Prefix of the wrapper's stale-push reconcile failure line.
/// Why:
///  This second wrapper line also shows an unpublished commit to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECONCILE_FAILED_LINE = 'auto-push: not published:';
/// ```
const RECONCILE_FAILED_LINE: &str = "auto-push: not published:";

/// What:
///  Return the leftover root an entry belongs to,
///  if any.
/// Why:
///  Recursive common-directory entries collapse to one root per leftover item.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function leftoverRoot(entry: string): readonly string[]
/// ```
fn leftover_root(entry: &str) -> Vec<String> {
    // What: Split the relative path into slash-separated segments.
    // Why: Root rules inspect neighbouring segment names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const segments = entry.split('/');
    // ```
    let segments: Vec<&str> = entry.split('/').collect();
    if segments.first().copied() == Some("objects") {
        return Vec::new();
    }
    // What: Find the first segment that roots leftover state.
    // Why: The root spans segments up to and including that one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rootEnd = segments.findIndex(...);
    // ```
    let mut root_end: Option<usize> = None;
    for (index, segment) in segments.iter().enumerate() {
        let previous: Option<&str> = index
            .checked_sub(1)
            .and_then(|at| return segments.get(at))
            .copied();
        let before_previous: Option<&str> = index
            .checked_sub(2)
            .and_then(|at| return segments.get(at))
            .copied();
        let is_leftover: bool = segment.ends_with(".lock")
            || segment.starts_with(CLIENT_SCRATCH_PREFIX)
            || segment.starts_with(EARLIER_CLIENT_SCRATCH_PREFIX)
            || *segment == "cli-git-transaction"
            || previous == Some("cli-git-transactions")
            || (previous == Some("shadow")
                && (before_previous == Some("monochromatic-git-policy-cli")
                    || before_previous == Some("cli-git")))
            || (previous == Some("cli-git-captures")
                && !PERSISTENT_CAPTURE_ENTRIES.contains(segment))
            || (previous == Some("landed") && before_previous == Some("cli-git-captures"));
        if is_leftover {
            root_end = Some(index);
            break;
        }
    }
    // What: Return the path up to the root segment.
    // Why: Later steps prefix the result with `.git/`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rootEnd === -1 ? [] : [segments.slice(0, rootEnd + 1).join('/')];
    // ```
    let Some(end) = root_end else {
        return Vec::new();
    };
    let joined: String = segments[..=end].join("/");
    return vec![joined];
}

/// What:
///  Reduce recursive common-directory entries to sorted distinct leftover roots.
/// Why:
///  The fixture reader supplies the sibling leftover classifier to run observation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// [...new Set(entries.flatMap(leftoverRoot))].toSorted((left, right) => left.localeCompare(right))
/// ```
pub(crate) fn classify_leftovers(entries: &[String]) -> Vec<String> {
    // What: Collect distinct roots in first-seen order.
    // Why: The final sort fixes their order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const roots = [...new Set(entries.flatMap(leftoverRoot))];
    // ```
    let mut roots: Vec<String> = Vec::new();
    for entry in entries {
        for root in leftover_root(entry.as_str()) {
            if !roots.iter().any(|existing| return existing == &root) {
                roots.push(root);
            }
        }
    }
    // What: Sort distinct roots by UTF-16 code units.
    // Why: The TypeScript returns sorted roots for stable observation text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // roots.sort((left, right) => left.localeCompare(right));
    // ```
    roots.sort_by(|left, right| return js_order(left.as_str(), right.as_str()));
    return roots;
}

/// What:
///  Whether one stderr shows a non-fast-forward refusal plus a publication failure note.
/// Why:
///  Both parts are required for the refusal to reach the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function surfacesPushRejection(stderr: string): boolean
/// ```
fn surfaces_push_rejection(stderr: &str) -> bool {
    return stderr.contains(NON_FAST_FORWARD)
        && (stderr.contains(PUSH_FAILED_NOTE) || stderr.contains(RECONCILE_FAILED_LINE));
}

/// What:
///  Whether an attempt's automatic-push rejection reached the person.
/// Why:
///  The refusal may appear on the attempt stderr or on a later wrapped command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rejectionReachedPerson({ attempt, attempts, auxiliaries }): boolean
/// ```
pub(crate) fn rejection_reached_person(
    attempt: &AttemptRecord,
    attempts: &[AttemptRecord],
    auxiliaries: &[AuxiliaryRecord],
) -> bool {
    // What: Check the attempt's own stderr first.
    // Why: A refusal printed during the commit already reached the person.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (surfacesPushRejection(attempt.outcome.stderr)) return true;
    // ```
    if surfaces_push_rejection(attempt.outcome.stderr.as_str()) {
        return true;
    }
    // What: Check later non-foreign attempts for the refusal text.
    // Why: The service can report a push failure on the next wrapper command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // attempts.filter(other => other.startedAt > attempt.startedAt && other.mode !== 'foreign')
    // ```
    for other in attempts {
        if other.started_at > attempt.started_at
            && other.mode != AttemptMode::Foreign
            && surfaces_push_rejection(other.outcome.stderr.as_str())
        {
            return true;
        }
    }
    // What: Check every wrapped auxiliary command's stderr.
    // Why: A notice is shown by the next wrapped command regardless of timestamp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // auxiliaries.filter(auxiliary => auxiliary.wrapper).some(auxiliary => surfacesPushRejection(auxiliary.outcome.stderr));
    // ```
    for auxiliary in auxiliaries {
        if auxiliary.wrapper && surfaces_push_rejection(auxiliary.outcome.stderr.as_str()) {
            return true;
        }
    }
    return false;
}
