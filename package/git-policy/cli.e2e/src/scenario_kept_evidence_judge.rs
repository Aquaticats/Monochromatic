//! What:
//!  The judgement the service phase-kill scenarios make of kept references a kill leaves.
//! Why:
//!  The recovered commit must be kept and readable,
//!  carry exactly one agent token,
//!  and be pruned only for a reason a real branch,
//!  remote-tracking reference or tag supports.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // from './scenario-kept-reference-judge-fixture.ts'
//! ```

/// Import the ordered set of reachable commit IDs.
/// What:
///     `BTreeSet` holds unique commit IDs and is a sibling of `HashSet` and `Vec`.
/// Why:
///     Reachability membership decides whether a pruning record is supported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Reachable = ReadonlySet<string>;
/// ```
use std::collections::BTreeSet;

/// Import serde's serialization trait for detail strings.
/// What:
///     `Serialize` is what `serde_json::to_string` accepts for JSON text.
/// Why:
///     The TypeScript details embed `JSON.stringify` of references and pruning lists.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
use serde::Serialize;

/// Import the shared judgement constants and token/name helpers.
/// What:
///     `KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH` is the accepted pruning word,
///     `is_kept_reference_name` checks kept names and `subject_carries_one_of_attempt_tokens` checks the agent token.
/// Why:
///     The judge reuses the same constants and helpers as its sibling modules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH } from './scenario-kept-reference-fixture.ts';
/// import { isKeptReferenceName, subjectCarriesOneOfAttemptTokens } from './scenario-kept-reference-judge-fixture.ts';
/// ```
use crate::scenario_kept_evidence_constants::KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH;
/// What:
///  `is_kept_reference_name` says whether one name is a kept reference name,
///  and `subject_carries_one_of_attempt_tokens` says whether one subject word holds one of the attempt tokens.
///  Its sibling `KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH` above is the accepted pruning word tests compare against.
/// Why:
///  the judge below reuses the same token and name rules its sibling modules use,
///  so a kept reference is judged the same way everywhere.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isKeptReferenceName, subjectCarriesOneOfAttemptTokens } from './scenario-kept-reference-judge-fixture.ts';
/// ```
use crate::scenario_kept_evidence_names_and_tokens::{
    is_kept_reference_name,
    subject_carries_one_of_attempt_tokens,
};

/// Import the typed judgement input and expectation records.
/// What:
///     `KeptReferenceRead` is one reference read,
///     `PrunedKeptReference` is one pruning record,
///     `KeptReferenceVerdictInput` carries the observation and `KeptReferenceExpectation` is the result item.
/// Why:
///     The judge consumes and returns these shared records rather than parallel shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { KeptReferenceExpectation, KeptReferenceRead, KeptReferenceVerdictInput, PrunedKeptReference } from './scenario-kept-reference-judge-fixture.ts';
/// ```
use crate::scenario_kept_evidence_types::{
    KeptReferenceExpectation,
    KeptReferenceRead,
    KeptReferenceVerdictInput,
    PrunedKeptReference,
};

/// What:
///  Expectation name for the unlanded commit being kept.
/// Why:
///  Scenarios report this fixed name beside their other expectations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'the-unlanded-commit-is-kept'
/// ```
const UNLANDED_COMMIT_IS_KEPT: &str = "the-unlanded-commit-is-kept";

/// What:
///  Expectation name for the kept commit carrying one agent token.
/// Why:
///  Scenarios report this fixed name for the token part of the judgement.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'the-kept-commit-carries-an-agents-token'
/// ```
const KEPT_COMMIT_CARRIES_AN_AGENTS_TOKEN: &str =
    "the-kept-commit-carries-an-agents-token";

/// What:
///  Expectation name for the branch taking the commit after the branch move.
/// Why:
///  A kill after the branch move expects no kept reference at either read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// 'the-branch-took-the-commit'
/// ```
const BRANCH_TOOK_THE_COMMIT: &str = "the-branch-took-the-commit";

/// What:
///  What became of the commit the recovery kept.
/// Why:
///  The judge splits preservation from the token expectation and reports both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Preserved = { holds: boolean; detail: string };
/// ```
struct Preserved {
    /// Whether the commit is accounted for.
    holds: bool,
    /// What was observed.
    detail: String,
}

/// What:
///  Serialize one value as compact JSON text.
/// Why:
///  The TypeScript detail strings embed `JSON.stringify` of references and records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
fn json_text<T: Serialize + ?Sized>(value: &T) -> String {
    // What: Serialize to compact JSON with an intentional expectation.
    // Why: These records hold only strings and options, so serialization cannot fail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return JSON.stringify(value);
    // ```
    return serde_json::to_string(value)
        .expect("kept-reference expectation records serialize as JSON text");
}

/// What:
///  Build one expectation observation.
/// Why:
///  Every judge branch returns the same three-field record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// { name, holds, detail }
/// ```
fn expectation(
    name: &str,
    holds: bool,
    detail: String,
) -> KeptReferenceExpectation {
    // What: Construct the shared observation with an owned name and detail.
    // Why: Callers consume expectation observations without borrowing input text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { name, holds, detail };
    // ```
    return KeptReferenceExpectation {
        name: name.to_owned(),
        holds,
        detail,
    };
}

/// What:
///  What happened to the recovered reference once the branch moved onward.
/// Why:
///  A final reference may remain unchanged or be pruned with a recorded reason.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function preservedOf({ target, final, pruned, reachable }): Preserved { ... }
/// ```
fn preserved_of(
    target: &KeptReferenceRead,
    final_references: &[KeptReferenceRead],
    pruned: &[PrunedKeptReference],
    reachable: &BTreeSet<String>,
) -> Preserved {
    // What: Handle the case where one kept reference still stands at the end.
    // Why: One unchanged readable reference is the ordinary not-yet-pruned outcome.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (final.length === 1) { ... }
    // ```
    if final_references.len() == 1 {
        // What: Read the single final reference, when present.
        // Why: The comparison and detail both describe that one reference.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [only] = final;
        // ```
        let only: Option<&KeptReferenceRead> = final_references.first();
        // What: Decide whether the single final reference matches the recovered one.
        // Why: Name and object must match,
        //  its subject must be readable and no pruning record may have appeared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const same = only !== undefined && only.name === target.name
        //   && only.object === target.object && only.subject !== undefined
        //   && only.subject !== '' && pruned.length === 0;
        // ```
        let same: bool = match only {
            Some(final_ref) => {
                final_ref.name == target.name
                    && final_ref.object == target.object
                    && final_ref
                        .subject
                        .as_deref()
                        .is_some_and(|subject| return !subject.is_empty())
                    && pruned.is_empty()
            }
            None => false,
        };
        // What: Build either the matching detail or the changed-state detail.
        // Why: The detail strings are compared against the TypeScript oracle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { holds: same, detail: same ? `${target.name} at ${target.object} holds "${only?.subject ?? ''}"`
        //   : `the kept reference changed or a pruning record unexpectedly appeared after recovery: ${JSON.stringify(only ?? null)}; pruned ${JSON.stringify(pruned)}` };
        // ```
        if same {
            let subject_text: &str = only
                .and_then(|reference| return reference.subject.as_deref())
                .unwrap_or_default();
            return Preserved {
                holds: true,
                detail: format!(
                    "{} at {} holds \"{subject_text}\"",
                    target.name, target.object
                ),
            };
        }
        let only_json: String = match only {
            Some(reference) => json_text(reference),
            None => String::from("null"),
        };
        return Preserved {
            holds: false,
            detail: format!(
                "the kept reference changed or a pruning record unexpectedly appeared after recovery: {only_json}; pruned {}",
                json_text(pruned)
            ),
        };
    }
    // What: Reject more than one final kept reference.
    // Why: The recovered commit must be the only kept state the scenario left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (final.length > 0) return { holds: false, detail: `${final.length} kept references at the end: ${JSON.stringify(final)}` };
    // ```
    if !final_references.is_empty() {
        return Preserved {
            holds: false,
            detail: format!(
                "{} kept references at the end: {}",
                final_references.len(),
                json_text(final_references)
            ),
        };
    }
    // What: Find pruning records that name the recovered reference and commit.
    // Why: A gone reference is accounted for only by its own pruning record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const matching = pruned.filter(record => record.reference === target.name && record.commit === target.object);
    // ```
    let matching: Vec<&PrunedKeptReference> = pruned
        .iter()
        .filter(|record| {
            return record.reference == target.name && record.commit == target.object;
        })
        .collect();
    // What: Require exactly one matching pruning record.
    // Why: No record or duplicate records leave the commit account ambiguous.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [record] = matching;
    // if (matching.length !== 1 || record === undefined) return { holds: false, detail: `${target.name} at ${target.object} is gone without its pruning record: ${JSON.stringify(pruned)}` };
    // ```
    let record: &PrunedKeptReference = match matching.first() {
        Some(found) if matching.len() == 1 => *found,
        _ => {
            return Preserved {
                holds: false,
                detail: format!(
                    "{} at {} is gone without its pruning record: {}",
                    target.name,
                    target.object,
                    json_text(pruned)
                ),
            };
        }
    };
    // What: Reject a matching record with any other reason word.
    // Why: The judge accepts pruning only when a branch reaches the commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (record.why !== KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH)
    //   return { holds: false, detail: `${target.name} at ${target.object} was pruned as ${record.why}` };
    // ```
    if record.why != KEPT_REFERENCE_PRUNED_WHY_REACHED_BRANCH {
        return Preserved {
            holds: false,
            detail: format!(
                "{} at {} was pruned as {}",
                target.name, target.object, record.why
            ),
        };
    }
    // What: Require the reachable set to contain the recovered commit.
    // Why: A record claiming reached-a-branch must be backed by an actual ref.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!reachable.has(target.object))
    //   return { holds: false, detail: `${target.name} at ${target.object} was recorded as pruned for reached-a-branch, but no local branch, remote-tracking reference or tag reaches ${target.object}` };
    // ```
    if !reachable.contains(&target.object) {
        return Preserved {
            holds: false,
            detail: format!(
                "{} at {} was recorded as pruned for reached-a-branch, but no local branch, remote-tracking reference or tag reaches {}",
                target.name, target.object, target.object
            ),
        };
    }
    // What: Accept the pruning with its detail.
    // Why: A matching record backed by reachability accounts for the commit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { holds: true, detail: `${target.name} at ${target.object} was pruned once a branch reached it` };
    // ```
    return Preserved {
        holds: true,
        detail: format!(
            "{} at {} was pruned once a branch reached it",
            target.name, target.object
        ),
    };
}

/// What:
///  Judge the kept references a service-kill scenario left,
///  from the observation after recovery and the final state.
/// Why:
///  A scenario turns these expectations into its pass or fail verdict.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function judgeKeptReferences(input: KeptReferenceVerdictInput): readonly KeptReferenceExpectation[] { ... }
/// ```
pub fn judge_kept_references(
    input: &KeptReferenceVerdictInput,
) -> Vec<KeptReferenceExpectation> {
    // What: Keep the input slices named once for readable branches.
    // Why: The moved-branch and before-move branches both read the same fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const { beforeTheBranchMoved, duringRecovery, final, pruned, reachable, tokens } = input;
    // ```
    let during_recovery: &[KeptReferenceRead] = input.during_recovery.as_slice();
    // What: Borrow the final reference list.
    // Why: Its length and JSON text appear in several details.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const final = input.final;
    // ```
    let final_references: &[KeptReferenceRead] = input.final_references.as_slice();
    // What: Borrow the pruning record list.
    // Why: The moved-branch check and preservation read the same records.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pruned = input.pruned ?? [];
    // ```
    let pruned: &[PrunedKeptReference] = input.pruned.as_slice();
    // What: Handle a kill that came after the branch moved.
    // Why: No kept reference may exist at recovery, at the end or in the pruning log.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!beforeTheBranchMoved) { ... }
    // ```
    if !input.before_the_branch_moved {
        // What: Check that all three kept-evidence lists are empty.
        // Why: The branch took the commit, so nothing was kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const none = duringRecovery.length === 0 && final.length === 0 && pruned.length === 0;
        // ```
        let none: bool = during_recovery.is_empty()
            && final_references.is_empty()
            && pruned.is_empty();
        // What: Build the two expectations for the moved-branch case.
        // Why: Both names report false when any kept state appeared.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return [
        //   { name: 'the-branch-took-the-commit', holds: none,
        //     detail: `${final.length} kept references at the end: ${JSON.stringify(final)}; ${pruned.length} pruned kept records: ${JSON.stringify(pruned)}` },
        //   { name: 'the-kept-commit-carries-an-agents-token', holds: none,
        //     detail: none ? 'the branch took the commit and no kept reference stands'
        //       : `unexpected kept state after the branch moved: ${JSON.stringify(final)}` },
        // ];
        // ```
        let first_detail: String = format!(
            "{} kept references at the end: {}; {} pruned kept records: {}",
            final_references.len(),
            json_text(final_references),
            pruned.len(),
            json_text(pruned)
        );
        // What: Choose the token expectation detail for the empty or non-empty case.
        // Why: The TypeScript detail names unexpected kept state when any remains.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tokenDetail = none ? '...' : `unexpected kept state after the branch moved: ${JSON.stringify(final)}`;
        // ```
        let token_detail: String = if none {
            String::from("the branch took the commit and no kept reference stands")
        } else {
            format!(
                "unexpected kept state after the branch moved: {}",
                json_text(final_references)
            )
        };
        return vec![
            expectation(BRANCH_TOOK_THE_COMMIT, none, first_detail),
            expectation(KEPT_COMMIT_CARRIES_AN_AGENTS_TOKEN, none, token_detail),
        ];
    }
    // What: Require exactly one kept reference read after recovery.
    // Why: That one reference names the unlanded commit the judge examines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (duringRecovery.length !== 1) return [ ... ];
    // ```
    if during_recovery.len() != 1 {
        return vec![
            expectation(
                UNLANDED_COMMIT_IS_KEPT,
                false,
                format!(
                    "{} kept references seen during recovery: {}",
                    during_recovery.len(),
                    json_text(during_recovery)
                ),
            ),
            expectation(
                KEPT_COMMIT_CARRIES_AN_AGENTS_TOKEN,
                false,
                String::from("no single kept reference was seen after recovery"),
            ),
        ];
    }
    // What: Take the one recovered reference or report the missing read.
    // Why: The TypeScript optional index carries the same detail branch.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const target = duringRecovery[0];
    // if (target === undefined) return [ ... ];
    // ```
    let target: &KeptReferenceRead = match during_recovery.first() {
        Some(reference) => reference,
        None => {
            return vec![
                expectation(
                    UNLANDED_COMMIT_IS_KEPT,
                    false,
                    String::from("the recovered reference cannot be read"),
                ),
                expectation(
                    KEPT_COMMIT_CARRIES_AN_AGENTS_TOKEN,
                    false,
                    String::from("no kept reference was read after recovery"),
                ),
            ];
        }
    };
    // What: Decide whether the recovered commit's subject is readable.
    // Why: An unreadable or empty subject cannot carry a checked token.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readable = target.unreadable === undefined && target.subject !== undefined && target.subject !== '';
    // ```
    let readable: bool = target.unreadable.is_none()
        && target
            .subject
            .as_deref()
            .is_some_and(|subject| return !subject.is_empty());
    // What: Use the recovered subject or empty text when unreadable.
    // Why: Detail strings and token checks read this text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const subject = target.subject ?? '';
    // ```
    let subject: &str = target.subject.as_deref().unwrap_or("");
    // What: Check whether the recovered reference has a kept reference name.
    // Why: A foreign reference name fails the kept expectation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const namedKept = isKeptReferenceName(target.name);
    // ```
    let named_kept: bool = is_kept_reference_name(target.name.as_str());
    // What: Check the subject carries exactly one allowed agent token.
    // Why: The token expectation requires both a kept name and a readable one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tokenHolds = namedKept && readable && subjectCarriesOneOfAttemptTokens({ subject, tokens });
    // ```
    let token_holds: bool = named_kept
        && readable
        && subject_carries_one_of_attempt_tokens(subject, input.tokens.as_slice());
    // What: Report the kept-name and readability failures before preservation checks.
    // Why: Their detail wording differs from a gone or changed final reference.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!namedKept || !readable) return [ ... ];
    // ```
    if !named_kept || !readable {
        // What: Choose the unreadable or non-kept-name detail.
        // Why: The TypeScript branch names the failed condition.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detail = !namedKept ? `the recovered reference is not a kept reference name: ${JSON.stringify(target)}`
        //   : `the kept reference ${target.name} names ${target.object} that cannot be read: ${target.unreadable ?? 'no commit subject'}`;
        // ```
        let first_detail: String = if !named_kept {
            format!(
                "the recovered reference is not a kept reference name: {}",
                json_text(target)
            )
        } else {
            format!(
                "the kept reference {} names {} that cannot be read: {}",
                target.name,
                target.object,
                target.unreadable.as_deref().unwrap_or("no commit subject")
            )
        };
        return vec![
            expectation(UNLANDED_COMMIT_IS_KEPT, false, first_detail),
            expectation(
                KEPT_COMMIT_CARRIES_AN_AGENTS_TOKEN,
                token_holds,
                format!("the kept reference holds \"{subject}\""),
            ),
        ];
    }
    // What: Judge what became of the recovered commit after the branch moved onward.
    // Why: The unlanded-commit expectation depends on the final and pruning state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const preserved = preservedOf({ target, final, pruned, reachable });
    // ```
    let preserved: Preserved = preserved_of(
        target,
        final_references,
        pruned,
        &input.reachable,
    );
    // What: Return the preservation and token expectations.
    // Why: Callers append these two observations to their scenario expectations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [
    //   { name: 'the-unlanded-commit-is-kept', holds: preserved.holds, detail: preserved.detail },
    //   { name: 'the-kept-commit-carries-an-agents-token', holds: tokenHolds,
    //     detail: `the kept reference holds "${subject}"` },
    // ];
    // ```
    return vec![
        expectation(UNLANDED_COMMIT_IS_KEPT, preserved.holds, preserved.detail),
        expectation(
            KEPT_COMMIT_CARRIES_AN_AGENTS_TOKEN,
            token_holds,
            format!("the kept reference holds \"{subject}\""),
        ),
    ];
}
