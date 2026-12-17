/**
 Builds attempt observations:
 which history commits carry each attempt's token,
 what they landed,
 and which contents the invariant accepts.

 @module
 */

import {
  changedPaths,
  type HistoryCommit,
  isAncestor,
  stateOf,
  treeBytes,
} from './git-read-fixture.ts';
import type {
  AttemptObservation,
  LandingObservation,
  PathLanding,
} from './invariant-model-fixture.ts';

import {
  checkExitConsistency,
  extractPolicyEvents,
} from './jsonl-event-fixture.ts';
import type {
  AttemptRecord,
  AuxiliaryRecord,
} from './ledger-fixture.ts';
import { rejectionReachedPerson, } from './push-rejection-fixture.ts';
import { runProcess, } from './process-fixture.ts';
import type { ScenarioRepository, } from './repository-fixture.ts';
import {
  type HookChecks,
  EDITOR_TRAILER,
  acceptableContents,
  laterCaptureContents,
} from './observation-attempt-fixture-the-attempt-parts.ts';

export {
  type HookChecks,
  settledPushRecords,
} from './observation-attempt-fixture-the-attempt-parts.ts';

/**
 Observes one attempt.

 @param repository - scenario repository

 @param attempt - recorded attempt

 @param history - local-branch history

 @param checks - hook facts to collect

 @param records - settled push records per commit ID

 @param amendedPublished - landed amends that replaced an already-published commit

 @param attempts - every recorded attempt, for later captures of a shared path

 @returns attempt observation

 @example
 ```ts
 await observeAttempt({ repository, attempt, attempts, history, checks, records, amendedPublished });
 ```
 */
export async function observeAttempt({
  repository,
  attempt,
  history,
  checks,
  records,
  amendedPublished,
  attempts,
  auxiliaries,
}: Readonly<{
  repository: ScenarioRepository;
  attempt: AttemptRecord;
  attempts: readonly AttemptRecord[];
  auxiliaries: readonly AuxiliaryRecord[];
  history: readonly HistoryCommit[];
  checks: HookChecks;
  records: ReadonlyMap<string, number>;
  amendedPublished: readonly string[];
}>,): Promise<AttemptObservation> {
  /**
   Commits carrying the token.
   */
  const carrying = history.filter(function hasToken(commit,) {
    return commit.message
      .includes(`[${attempt.token}]`,);
  },);
  /**
   Decoded wrapper events; the foreign real-Git commit emits none.
   */
  const extraction = extractPolicyEvents(attempt.mode === 'foreign' ? '' : attempt.outcome
    .stderr,);
  /**
   Landed OID from a `commit-landed` event.
   */
  const landedEventOid = extraction.events
    .find(function isLanded(event,) {
      return event.type === 'commit-landed';
    },)
    ?.oid;
  /**
   Landing observations.
   */
  const landings = await Promise.all(carrying.map(async function observeLanding(commit,): Promise<LandingObservation> {
    /**
     Per-path landed and acceptable contents.
     */
    const paths = await Promise.all(attempt.captured
      .map(async function landPath(captured,): Promise<PathLanding> {
        return {
          path: captured.path,
          landed: stateOf(await treeBytes({
            repository,
            commit: commit.oid,
            path: captured.path,
          },),),
          acceptable: [
            ...await acceptableContents({
              repository,
              captured,
            // An amend replaces the commit HEAD named at invocation, so its captured bytes are the only acceptable content.
              ...(attempt.mode === 'amend' ? { parent: attempt.headBefore, } : (commit.parent === undefined ? {} : { parent: commit.parent, })),
              headBefore: attempt.headBefore,
            },),
            ...await laterCaptureContents({
              repository,
              attempt,
              captured,
              ...(commit.parent === undefined ? {} : { parent: commit.parent, }),
              attempts,
              history,
            },),
          ],
        };
      },),);
    /**
     Signature verification when commits are signed.
     */
    const signatureValid = checks.signature
      ? (await runProcess({
        command: repository.realGit,
        args: [
          'verify-commit',
          commit.oid,
        ],
        cwd: repository.worktree,
        env: repository.realEnv,
      },)).exitCode === 0
      : undefined;
    return {
      oid: commit.oid,
      onExpectedBranch: await isAncestor({
        repository,
        oid: commit.oid,
        ref: `refs/heads/${attempt.expectedBranch}`,
      },),
      // An amend's scope is measured against the commit it replaced, not against that commit's parent.
      changedPaths: await changedPaths({
        repository,
        commit: attempt.mode === 'amend' ? {
          ...commit,
          parent: attempt.headBefore,
        } : commit,
      },),
      paths,
      onAmendedPublishedHistory: (await Promise.all(amendedPublished.map(async function onAmend(amend,) {
        return (amend !== commit.oid) && await isAncestor({
          repository,
          oid: amend,
          ref: commit.oid,
        },);
      },),)).includes(true,),
      remoteContains: await isAncestor({
        repository,
        gitDir: repository.remote,
        oid: commit.oid,
        ref: `refs/heads/${attempt.expectedBranch}`,
      },),
      hooks: {
        ...(checks.editorTrailer ? { editorTrailer: commit.message
          .includes(EDITOR_TRAILER,), } : {}),
        ...(checks.afterCommitRecords ? { afterCommitRecords: records.get(commit.oid,) ?? 0, } : {}),
        ...(signatureValid === undefined ? {} : { signatureValid, }),
      },
    };
  },),);
  return {
    label: attempt.label,
    exitCode: attempt.outcome
      .exitCode,
    killed: attempt.killed,
    selectedPaths: attempt.selectedPaths,
    landings,
    eventIssues: attempt.killed
      ? []
      : [
        ...extraction.issues,
        ...checkExitConsistency({
          exitCode: attempt.outcome
            .exitCode,
          events: extraction.events,
        },),
      ],
    ...(landedEventOid === undefined ? {} : { landedEventOid, }),
    requiresRemote: attempt.requiresRemote,
    pushRejectionSurfaced: rejectionReachedPerson({
      attempt,
      attempts,
      auxiliaries,
    },),
  };
}

//endregion Attempts
