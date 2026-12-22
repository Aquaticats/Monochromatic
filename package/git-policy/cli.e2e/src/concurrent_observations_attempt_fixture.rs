//! What:
//!  Builds one attempt observation from its ledger record,
//!  local history,
//!  hook checks and settled push records.
//! Why:
//!  The observation says which history commits carry the attempt token,
//!  what each landed,
//!  which contents the invariant accepts and whether failures surfaced.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { observeAttempt } from './observation-attempt-fixture.ts';
//! ```

/// Import ordered maps for settled record counts.
/// What:
///     `BTreeMap` stores one settled push-record count per landed commit.
/// Why:
///     Hook checks read the count for a landed commit by object name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// ReadonlyMap<string, number>
/// ```
use std::collections::BTreeMap;

/// Import the existing ledger attempt and auxiliary records.
/// What:
///     `AttemptMode`,
///     `AttemptRecord` and `AuxiliaryRecord` are the ledger inputs of an attempt observation.
/// Why:
///     Observation reuses the ledger model instead of defining duplicate attempt types.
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

/// Import the existing JSONL policy event extraction and exit contract checker.
/// What:
///     `EventExtraction`,
///     `ExitConsistencyCheck`,
///     `check_exit_consistency` and `extract_policy_events` decode wrapper stderr and check exits.
/// Why:
///     Attempt observations reuse the shared event contract implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkExitConsistency, extractPolicyEvents } from './jsonl-event-fixture.ts';
/// ```
use crate::concurrent_report_jsonl_events::{
    ExitConsistencyCheck,
    check_exit_consistency,
    extract_policy_events,
};
use crate::concurrent_report_model::EventExtraction;

/// Import the existing observation record types.
/// What:
///     `AttemptObservation`,
///     `HookObservation`,
///     `LandingObservation` and `PathLanding` are the result records.
/// Why:
///     The invariant checker consumes these shared records directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptObservation, HookObservation, LandingObservation, PathLanding } from './invariant-model-fixture.ts';
/// ```
use crate::commit_invariants_observation::{
    AttemptObservation,
    HookObservation,
    LandingObservation,
    PathLanding,
};

/// Import the attempt-content helpers and hook-check input type.
/// What:
///     `EDITOR_TRAILER`,
///     `HookChecks`,
///     `acceptable_contents` and `later_capture_contents` are the attempt parts this module reads.
/// Why:
///     The parts module owns content acceptance and hook-check fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EDITOR_TRAILER, acceptableContents, laterCaptureContents } from './observation-attempt-fixture-the-attempt-parts.ts';
/// ```
use crate::concurrent_observations_attempt_fixture_the_attempt_parts::{
    EDITOR_TRAILER,
    acceptable_contents,
    later_capture_contents,
};

/// Re-export the hook-check input type for callers of the attempt fixture.
/// What:
///     `HookChecks` comes from the attempt-parts module as the TypeScript re-export does.
/// Why:
///     Callers import it beside `observe_attempt`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { type HookChecks } from './observation-attempt-fixture-the-attempt-parts.ts';
/// ```
pub use crate::concurrent_observations_attempt_fixture_the_attempt_parts::HookChecks;

/// Import the repository boundary records and content conversion.
/// What:
///     `HistoryCommit`,
///     `ObservationRepositoryReads`,
///     `ScenarioRepository` and `observation_content_of` supply read facts and content states.
/// Why:
///     Attempt observation takes every repository read through the typed seam.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HistoryCommit } from './git-read-fixture.ts';
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    HistoryCommit,
    ObservationRepositoryReads,
    ScenarioRepository,
    exit_code_as_i32,
    observation_content_of,
};

/// What:
///  Git's reason for refusing a push that would not fast-forward the remote branch.
/// Why:
///  A surfaced rejection must carry this refusal text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NON_FAST_FORWARD = 'non-fast-forward';
/// ```
const NON_FAST_FORWARD: &str = "non-fast-forward";

/// What:
///  Note the wrapper prints after every failed automatic push.
/// Why:
///  Together with the refusal reason it shows the rejection reached the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUSH_FAILED_NOTE = 'auto-push to origin failed';
/// ```
const PUSH_FAILED_NOTE: &str = "auto-push to origin failed";

/// What:
///  Prefix of the wrapper's reconcile failure line for an unpublished stale push.
/// Why:
///  This is the second message that shows a push rejection to the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECONCILE_FAILED_LINE = 'auto-push: not published:';
/// ```
const RECONCILE_FAILED_LINE: &str = "auto-push: not published:";

/// Re-export the settled push-record reader for callers of the attempt fixture.
/// What:
///     `settled_push_records` comes from the attempt-parts module as the TypeScript re-export does.
/// Why:
///     The observation fixture imports it through this module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export { settledPushRecords } from './observation-attempt-fixture-the-attempt-parts.ts';
/// ```
pub use crate::concurrent_observations_attempt_fixture_the_attempt_parts::settled_push_records;

/// What:
///  Whether one stderr text shows a non-fast-forward refusal together with a publication failure message.
/// Why:
///  Both the refusal reason and one wrapper note must be present for the rejection to count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function surfacesPushRejection(stderr: string): boolean {
///   return stderr.includes(NON_FAST_FORWARD) && [PUSH_FAILED_NOTE, RECONCILE_FAILED_LINE].some(note => stderr.includes(note));
/// }
/// ```
fn surfaces_push_rejection(stderr: &str) -> bool {
    return stderr.contains(NON_FAST_FORWARD)
        && (stderr.contains(PUSH_FAILED_NOTE) || stderr.contains(RECONCILE_FAILED_LINE));
}

/// What:
///  Whether the refusal of an attempt's automatic push reached the person.
/// Why:
///  The refusal may appear on the attempt stderr or on a later wrapped command's stderr.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rejectionReachedPerson({ attempt, attempts, auxiliaries }): boolean
/// ```
fn rejection_reached_person(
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
    // What: Check attempts that started after this one and are not foreign real-Git commits.
    // Why: The service can report a later push failure on the next wrapper command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const later = attempts.filter(other => other.startedAt > attempt.startedAt && other.mode !== 'foreign').map(other => other.outcome.stderr);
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
    // Why: A notice is shown by the next wrapped command even when its timestamp was not recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return auxiliaries.filter(auxiliary => auxiliary.wrapper).some(auxiliary => surfacesPushRejection(auxiliary.outcome.stderr));
    // ```
    for auxiliary in auxiliaries {
        if auxiliary.wrapper && surfaces_push_rejection(auxiliary.outcome.stderr.as_str()) {
            return true;
        }
    }
    return false;
}

/// What:
///  Observes one commit attempt.
/// Why:
///  The observation ties history landings,
///  acceptable bytes,
///  remote containment,
///  hook facts,
///  event issues and rejection surfacing to one attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// observeAttempt({ repository, attempt, attempts, auxiliaries, history, checks, records, amendedPublished }): Promise<AttemptObservation>
/// ```
pub async fn observe_attempt<Reads: ObservationRepositoryReads + ?Sized>(
    reads: &Reads,
    repository: &ScenarioRepository,
    attempt: &AttemptRecord,
    attempts: &[AttemptRecord],
    auxiliaries: &[AuxiliaryRecord],
    history: &[HistoryCommit],
    checks: &HookChecks,
    records: &BTreeMap<String, u32>,
    amended_published: &[String],
) -> Result<AttemptObservation, String> {
    // What: Find every history commit whose message carries this attempt's token.
    // Why: Those commits are the attempt's landings in observation order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const carrying = history.filter(commit => commit.message.includes(`[${attempt.token}]`));
    // ```
    let token_tag: String = format!("[{}]", attempt.token);
    let mut carrying: Vec<&HistoryCommit> = Vec::new();
    for commit in history {
        if commit.message.contains(token_tag.as_str()) {
            carrying.push(commit);
        }
    }
    // What: Decode wrapper JSONL events from the attempt stderr,
    //  ignoring stderr for a foreign real-Git commit.
    // Why: A foreign commit emits no wrapper events.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const extraction = extractPolicyEvents(attempt.mode === 'foreign' ? '' : attempt.outcome.stderr);
    // ```
    let extraction: EventExtraction =
        extract_policy_events(if attempt.mode == AttemptMode::Foreign {
            ""
        } else {
            attempt.outcome.stderr.as_str()
        });
    // What: Read the first commit-landed event's object name when present.
    // Why: A failed or killed attempt may name its landing only there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const landedEventOid = extraction.events.find(event => event.type === 'commit-landed')?.oid;
    // ```
    let landed_event_oid: Option<String> = extraction
        .events
        .iter()
        .find(|event| return event.event_type.as_str() == "commit-landed")
        .and_then(|event| return event.oid.clone());
    // What: Build one landing observation for each carrying commit.
    // Why: Each landing checks branch,
    //  scope,
    //  bytes,
    //  remote containment,
    //  amended history and hook facts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const landings = await Promise.all(carrying.map(async commit => { ... }));
    // ```
    let mut landings: Vec<LandingObservation> = Vec::new();
    for commit in &carrying {
        // What: Detect whether this amend landed atop a parent that moved past the requested base.
        // Why: A moved amend is measured against that moved parent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const amendMoved = attempt.mode === 'amend' && commit.parent !== undefined && commit.parent !== attempt.headBefore && await isAncestor({ repository, oid: attempt.headBefore, ref: commit.parent });
        // ```
        let amend_moved: bool = match (attempt.mode, commit.parent.as_deref()) {
            (AttemptMode::Amend, Some(parent_oid))
                if parent_oid != attempt.head_before.as_str() =>
            {
                reads
                    .is_ancestor(repository, None, attempt.head_before.as_str(), parent_oid)
                    .await?
            }
            _ => false,
        };
        // What: Choose the parent whose tree acceptable contents are measured on.
        // Why: An in-place amend measures on the replaced commit,
        //  a moved amend on its moved parent.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const acceptableParent = attempt.mode === 'amend' ? (amendMoved ? commit.parent : attempt.headBefore) : commit.parent;
        // ```
        let acceptable_parent: Option<String> = if attempt.mode == AttemptMode::Amend {
            if amend_moved {
                commit.parent.clone()
            } else {
                Some(attempt.head_before.clone())
            }
        } else {
            commit.parent.clone()
        };
        // What: Build the per-captured-path landing entries.
        // Why: Each path records landed content and every acceptable content state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const paths = await Promise.all(attempt.captured.map(async captured => ({ path, landed, acceptable })));
        // ```
        let mut paths: Vec<PathLanding> = Vec::new();
        for captured in &attempt.captured {
            // What: Read this captured path's bytes from the landed commit.
            // Why: Landed content reduces to the observation content state.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const landed = stateOf(await treeBytes({ repository, commit: commit.oid, path: captured.path }));
            // ```
            let landed_bytes: Option<Vec<u8>> = reads
                .tree_bytes(repository, commit.oid.as_str(), captured.path.as_str())
                .await?;
            let landed = observation_content_of(landed_bytes.as_deref());
            // What: Collect direct and merged acceptable contents for this path.
            // Why: The commit may land a clean merge of captured bytes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const acceptable = [...await acceptableContents({ repository, captured, parent: acceptableParent, headBefore: attempt.headBefore, onlyBase: amendMoved ? attempt.headBefore : undefined }), ...await laterCaptureContents(...)];
            // ```
            let mut acceptable = acceptable_contents(
                reads,
                repository,
                captured,
                acceptable_parent.as_deref(),
                attempt.head_before.as_str(),
                if amend_moved {
                    Some(attempt.head_before.as_str())
                } else {
                    None
                },
            )
            .await?;
            let later = later_capture_contents(
                reads,
                repository,
                attempt,
                captured,
                commit.parent.as_deref(),
                attempts,
                history,
            )
            .await?;
            acceptable.extend(later);
            paths.push(PathLanding {
                path: captured.path.clone(),
                landed,
                acceptable,
            });
        }
        // What: Verify a signed commit when the scenario checks signatures.
        // Why: Signature validity is a hook fact observed only for signed scenarios.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const signatureValid = checks.signature ? (await runProcess({ command: repository.realGit, args: ['verify-commit', commit.oid], cwd: repository.worktree, env: repository.realEnv })).exitCode === 0 : undefined;
        // ```
        let signature_valid: Option<bool> = if checks.signature {
            let outcome = reads
                .run_process(
                    repository.real_git.as_path(),
                    vec![String::from("verify-commit"), commit.oid.clone()],
                    repository.worktree.as_path(),
                    &repository.real_env,
                )
                .await?;
            Some(outcome.exit_code == 0.0)
        } else {
            None
        };
        // What: Choose the commit whose changed paths define landing scope.
        // Why: An in-place amend is measured against the commit it replaced.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const changedPaths = await changedPaths({ repository, commit: attempt.mode === 'amend' && !amendMoved ? { ...commit, parent: attempt.headBefore } : commit });
        // ```
        let changed_commit: HistoryCommit = if attempt.mode == AttemptMode::Amend && !amend_moved {
            HistoryCommit {
                oid: commit.oid.clone(),
                parent: Some(attempt.head_before.clone()),
                message: commit.message.clone(),
            }
        } else {
            HistoryCommit {
                oid: commit.oid.clone(),
                parent: commit.parent.clone(),
                message: commit.message.clone(),
            }
        };
        let changed: Vec<String> = reads.changed_paths(repository, &changed_commit).await?;
        // What: Check whether the branch named at invocation reaches the landed commit.
        // Why: A commit on another branch is not a landing on the expected branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const onExpectedBranch = await isAncestor({ repository, oid: commit.oid, ref: `refs/heads/${attempt.expectedBranch}` });
        // ```
        let expected_reference: String = format!("refs/heads/{}", attempt.expected_branch);
        let on_expected_branch: bool = reads
            .is_ancestor(
                repository,
                None,
                commit.oid.as_str(),
                expected_reference.as_str(),
            )
            .await?;
        // What: Check whether this commit sits on top of an amended published history.
        // Why: Such commits cannot fast-forward the remote branch.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const onAmendedPublishedHistory = (await Promise.all(amendedPublished.map(amend => amend !== commit.oid && isAncestor({ repository, oid: amend, ref: commit.oid })))).includes(true);
        // ```
        let mut on_amended_published_history: bool = false;
        for amend in amended_published {
            if amend == &commit.oid {
                continue;
            }
            if reads
                .is_ancestor(repository, None, amend.as_str(), commit.oid.as_str())
                .await?
            {
                on_amended_published_history = true;
            }
        }
        // What: Check whether the remote branch copy reaches this landed commit.
        // Why: Auto-push obligations require remote containment after success.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const remoteContains = await isAncestor({ repository, gitDir: repository.remote, oid: commit.oid, ref: `refs/heads/${attempt.expectedBranch}` });
        // ```
        let remote_contains: bool = reads
            .is_ancestor(
                repository,
                Some(repository.remote.as_path()),
                commit.oid.as_str(),
                expected_reference.as_str(),
            )
            .await?;
        // What: Fill hook facts only for the checks this scenario enabled.
        // Why: Missing facts leave hook invariants inactive while false and zero stay real.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const hooks = { ...(checks.editorTrailer ? { editorTrailer: commit.message.includes(EDITOR_TRAILER) } : {}), ...(checks.afterCommitRecords ? { afterCommitRecords: records.get(commit.oid) ?? 0 } : {}), ...(signatureValid === undefined ? {} : { signatureValid }) };
        // ```
        let mut hook: HookObservation = HookObservation::default();
        if checks.editor_trailer {
            hook.editor_trailer = Some(commit.message.contains(EDITOR_TRAILER));
        }
        if checks.after_commit_records {
            hook.after_commit_records = Some(records.get(&commit.oid).copied().unwrap_or(0));
        }
        if signature_valid.is_some() {
            hook.signature_valid = signature_valid;
        }
        landings.push(LandingObservation {
            oid: commit.oid.clone(),
            on_expected_branch,
            changed_paths: changed,
            paths,
            remote_contains,
            on_amended_published_history,
            hooks: Some(hook),
        });
    }
    // What: Combine event decoding and exit-consistency issues unless the attempt was killed.
    // Why: A deliberately killed attempt suppresses event contract issues.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const eventIssues = attempt.killed ? [] : [...extraction.issues, ...checkExitConsistency({ exitCode: attempt.outcome.exitCode, events: extraction.events })];
    // ```
    let event_issues: Vec<String> = if attempt.killed {
        Vec::new()
    } else {
        let check: ExitConsistencyCheck = ExitConsistencyCheck {
            exit_code: attempt.outcome.exit_code,
            events: extraction.events,
        };
        let mut issues: Vec<String> = extraction.issues;
        issues.extend(check_exit_consistency(&check));
        issues
    };
    // What: Assemble the shared attempt observation record.
    // Why: The invariant checker consumes this exact typed record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { label, exitCode, killed, selectedPaths, landings, eventIssues, landedEventOid, requiresRemote, pushRejectionSurfaced };
    // ```
    return Ok(AttemptObservation {
        label: attempt.label.clone(),
        exit_code: exit_code_as_i32(attempt.outcome.exit_code),
        killed: attempt.killed,
        selected_paths: attempt.selected_paths.clone(),
        landings,
        event_issues,
        landed_event_oid,
        requires_remote: attempt.requires_remote,
        push_rejection_surfaced: rejection_reached_person(attempt, attempts, auxiliaries),
    });
}

/// What:
///  Unit controls for attempt observations against the captured reference corpus.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_observations_attempt_fixture_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_observations_attempt_fixture_tests.rs"]
mod tests;
