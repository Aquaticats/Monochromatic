//! What:
//!  Reduces a finished scenario's repositories and ledger to one {@link RunObservation}.
//! Why:
//!  Observation never re-enters the wrapper;
//!  it reads through the typed repository seam and returns the invariant checker's complete record.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { observeRun } from './observation-fixture.ts';
//! ```

/// Import ordered maps for replaced path contents.
/// What:
///     `BTreeMap` groups the content states landed commits replaced by path.
/// Why:
///     Staged difference classification looks up replaced contents per path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Map<string, readonly ContentState[]>
/// ```
use std::collections::BTreeMap;

/// Import the existing ledger,
/// event and observation records.
/// What:
///     `WorkloadLedger`,
///     `AuxiliaryRecord`,
///     `ExitConsistencyCheck`,
///     `AuxiliaryObservation`,
///     `ExpectationObservation`,
///     `FsckObservation`,
///     `RunObservation` and `WorktreeExpectation` are the shared record types.
/// Why:
///     Observation assembles existing records rather than defining duplicate models.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AuxiliaryObservation, ExpectationObservation, FsckObservation, RunObservation, WorktreeExpectation } from './invariant-model-fixture.ts';
/// import type { WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::commit_invariants_observation::{
    AuxiliaryObservation,
    ExpectationObservation,
    FsckObservation,
    RunObservation,
    WorktreeExpectation,
};
/// What:
///  `extract_policy_events` reads the policy events out of one output stream,
///  `check_exit_consistency` builds the event issues that compare those events with the process exit,
///  and `ExitConsistencyCheck` is the record those two calls compare.
///  Its sibling in the same module is the policy event type the extraction answers.
/// Why:
///  `observe_run` below extracts each auxiliary's events and turns the exit check
///  into the event issues the observation carries.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkExitConsistency, extractPolicyEvents, type ExitConsistencyCheck } from './concurrent-report-jsonl-events.ts';
/// ```
use crate::concurrent_report_jsonl_events::{
    ExitConsistencyCheck,
    check_exit_consistency,
    extract_policy_events,
};
/// What:
///  `WorkloadLedger` is the mutable per-scenario ledger a workload recorded its attempts
///  and writes in,
///  and `observe_run` reads it to compare the recorded attempts with the real Git state.
///  Its sibling `RunObservation` above is the finished report it answers.
/// Why:
///  `observe_run` below takes the caller's ledger as its input,
///  so the recorded attempts reach the helpers that check them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { WorkloadLedger } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger::WorkloadLedger;

/// Import attempt observation,
/// its helpers and re-exported settled push records.
/// What:
///     `HookChecks`,
///     `observe_attempt` and `settled_push_records` build the attempt portion of one run.
/// Why:
///     A run observation embeds every ledger attempt and counts its settled push records.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { observeAttempt, settledPushRecords } from './observation-attempt-fixture.ts';
/// ```
use crate::concurrent_observations_attempt_fixture::{
    HookChecks,
    observe_attempt,
    settled_push_records,
};

/// What:
///  `ObservationRepositoryReads` is the trait of the real Git reads observation needs,
///  `ScenarioRepository` is its view of the repository being read,
///  `exit_code_as_i32` narrows a captured exit code to the observation's integer,
///  and `observation_content_of` turns optional file bytes into the invariant's content state.
///  Its sibling `settled_push_records` above counts the settled push records.
/// Why:
///  `observe_run` below is generic over that read trait,
///  builds each repository view from the scenario repository,
///  and converts exit codes and file bytes through these two helpers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { exitCodeAsI32, observationContentOf, type ObservationRepositoryReads, type ScenarioRepository } from './concurrent-observations-repository-reads.ts';
/// ```
use crate::concurrent_observations_repository_reads::{
    ObservationRepositoryReads,
    ScenarioRepository,
    exit_code_as_i32,
    observation_content_of,
    observation_content_state,
    stderr_tail,
};
/// Import the repository and leftover/staged/published checks.
/// What:
///     `ObservationRepositoryReads`,
///     `ScenarioRepository`,
///     `find_amended_published`,
///     `find_leftovers` and `find_staged_differences` supply the run's repository checks.
/// Why:
///     Those modules own the individual repository observations.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ScenarioRepository } from './repository-fixture.ts';
/// import { findAmendedPublished, findLeftovers, findStagedDifferences } from './observation-fixture-the-observations.ts';
/// ```
use crate::concurrent_observations_the_observations::{
    find_amended_published,
    find_leftovers,
    find_staged_differences,
};

/// What:
///  Gathers the complete observation of one scenario run.
/// Why:
///  One typed record feeds the pure invariant checker after the service settles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// observeRun({ repository, ledger, checks, expectations }): Promise<RunObservation>
/// ```
pub async fn observe_run<Reads: ObservationRepositoryReads + ?Sized>(
    reads: &Reads,
    repository: &ScenarioRepository,
    ledger: &mut WorkloadLedger,
    checks: &HookChecks,
    expectations: &[ExpectationObservation],
) -> Result<RunObservation, String> {
    // What: Wait for after-commit service work and keep records still unsettled at the deadline.
    // Why: The remote reaches a landed commit only after the service pushes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const unsettledWork = await settleServiceWork(repository.gitDir);
    // ```
    let unsettled_work: Vec<String> = reads
        .settle_service_work(repository.git_dir.as_path())
        .await?;
    // What: Show any pending push failure notice to one wrapped command.
    // Why: A refused push left for the next command must reach a visible stderr before reading the ledger.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await showPushNotices({ repository, ledger });
    // ```
    reads.show_push_notices(repository, ledger).await?;
    // What: Take the ledger's current snapshot after any notice command.
    // Why: Later ledger updates cannot alter this observation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const snapshot = ledger.snapshot();
    // ```
    let snapshot = ledger.snapshot();
    // What: Read local-branch history through the typed repository seam.
    // Why: Attempt landings and replaced contents are found in these commits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const history = await readHistory(repository);
    // ```
    let history = reads.read_history(repository).await?;
    // What: Count settled push records per landed commit.
    // Why: Hook checks read the settled record count for each landing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const records = await settledPushRecords(repository);
    // ```
    let records = settled_push_records(repository.git_dir.as_path(), repository.branch.as_str())?;
    // What: Find landed amends that replaced commits already published on the remote.
    // Why: Commits after those amends cannot fast-forward the remote.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const amendedPublished = await findAmendedPublished({ repository, attempts: snapshot.attempts, history });
    // ```
    let amended_published = find_amended_published(
        reads,
        repository,
        snapshot.attempts.as_slice(),
        history.as_slice(),
    )
    .await?;
    // What: Observe every recorded attempt in completion order.
    // Why: The checker reads attempt observations in that order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const attempts = await Promise.all(snapshot.attempts.map(attempt => observeAttempt({ ... })));
    // ```
    let mut observed_attempts = Vec::new();
    for attempt in &snapshot.attempts {
        let observed = observe_attempt(
            reads,
            repository,
            attempt,
            snapshot.attempts.as_slice(),
            snapshot.auxiliaries.as_slice(),
            history.as_slice(),
            checks,
            &records,
            amended_published.as_slice(),
        )
        .await?;
        observed_attempts.push(observed);
    }
    // What: Collect parent-side contents replaced by landed commits, grouped by path.
    // Why: A staged path that restores replaced content would revert landed work.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const replaced = new Map(...history.flatMap(commit => snapshot.attempts
    //   .filter(attempt => commit.message.includes(`[${attempt.token}]`) && commit.parent !== undefined)
    //   .flatMap(attempt => attempt.selectedPaths.map(async path => [path, stateOf(await treeBytes({ repository, commit: commit.parent, path }))]))));
    // ```
    let mut replaced: BTreeMap<String, Vec<crate::commit_invariants_observation::ContentState>> =
        BTreeMap::new();
    for commit in &history {
        let Some(parent_oid) = commit.parent.as_deref() else {
            continue;
        };
        for attempt in &snapshot.attempts {
            let token_tag: String = format!("[{}]", attempt.token);
            if !commit.message.contains(token_tag.as_str()) {
                continue;
            }
            for path in &attempt.selected_paths {
                let parent_bytes = reads
                    .tree_bytes(repository, parent_oid, path.as_str())
                    .await?;
                let state = observation_content_of(parent_bytes.as_deref());
                replaced.entry(path.clone()).or_default().push(state);
            }
        }
    }
    // What: Reduce each auxiliary command to its exit,
    //  stderr tail and event contract issues.
    // Why: Required commands and wrapper events are checked from those fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const auxiliaries = snapshot.auxiliaries.map(auxiliary => { const extraction = extractPolicyEvents(auxiliary.wrapper ? auxiliary.outcome.stderr : ''); return { label, exitCode, mustSucceed, stderrTail, eventIssues }; });
    // ```
    let mut observed_auxiliaries: Vec<AuxiliaryObservation> = Vec::new();
    for auxiliary in &snapshot.auxiliaries {
        let extraction = extract_policy_events(if auxiliary.wrapper {
            auxiliary.outcome.stderr.as_str()
        } else {
            ""
        });
        let check = ExitConsistencyCheck {
            exit_code: auxiliary.outcome.exit_code,
            events: extraction.events,
        };
        let mut event_issues: Vec<String> = extraction.issues;
        event_issues.extend(check_exit_consistency(&check));
        observed_auxiliaries.push(AuxiliaryObservation {
            label: auxiliary.label.clone(),
            exit_code: exit_code_as_i32(auxiliary.outcome.exit_code),
            must_succeed: auxiliary.must_succeed,
            event_issues,
            stderr_tail: Some(stderr_tail(auxiliary.outcome.stderr.as_str())),
        });
    }
    // What: Compare each tracked worktree path with its last harness-intended content.
    // Why: A lost or changed worktree edit violates `worktree-preserved`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worktree = await Promise.all([...snapshot.worktree].map(async ([path, expected]) => ({ path, expected, actual: contentOf((await readWorktree({ repository, path })).bytes) })));
    // ```
    let mut observed_worktree: Vec<WorktreeExpectation> = Vec::new();
    for (path, expected_content) in &snapshot.worktree {
        let actual_bytes = reads.read_worktree(repository, path.as_str()).await?;
        let actual = observation_content_of(actual_bytes.as_deref());
        let expected = observation_content_state(expected_content);
        observed_worktree.push(WorktreeExpectation {
            path: path.clone(),
            expected,
            actual,
        });
    }
    // What: Run strict repository fsck to settlement.
    // Why: Any non-zero exit or output violates `fsck-clean`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fsck = await runProcess({ command: repository.realGit, args: ['fsck','--strict','--no-dangling','--no-progress'], cwd: repository.worktree, env: repository.realEnv });
    // ```
    let fsck_outcome = reads
        .run_process(
            repository.real_git.as_path(),
            vec![
                String::from("fsck"),
                String::from("--strict"),
                String::from("--no-dangling"),
                String::from("--no-progress"),
            ],
            repository.worktree.as_path(),
            &repository.real_env,
        )
        .await?;
    let fsck = FsckObservation {
        exit_code: exit_code_as_i32(fsck_outcome.exit_code),
        output: format!("{}{}", fsck_outcome.stdout, fsck_outcome.stderr),
    };
    // What: Classify staged differences against the harness staging and replaced contents.
    // Why: Unexpected staged drift or a staged revert violates the index rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const staged = await findStagedDifferences({ repository, stagedByHarness: snapshot.staged, replaced });
    // ```
    let staged =
        find_staged_differences(reads, repository, snapshot.staged.as_slice(), &replaced).await?;
    // What: List leftover references and administrative entries.
    // Why: Surviving leftover state violates `no-leftovers`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const leftovers = await findLeftovers(repository);
    // ```
    let leftovers = find_leftovers(reads, repository).await?;
    // What: Assemble the complete run observation with the scenario's expectations.
    // Why: The checker and report consume this single typed record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { attempts, auxiliaries, worktree, staged, leftovers, unsettledWork, fsck, expectations };
    // ```
    return Ok(RunObservation {
        attempts: observed_attempts,
        auxiliaries: observed_auxiliaries,
        worktree: observed_worktree,
        staged,
        leftovers,
        unsettled_work,
        fsck,
        expectations: expectations.to_vec(),
    });
}

/// What:
///  Unit controls for complete run observations against the captured reference corpus.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_observations_observation_fixture_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_observations_observation_fixture_tests.rs"]
mod tests;
