/**
 Reduces a finished scenario's repositories and ledger to a {@link RunObservation}.
 All reads use real Git by absolute path,
 so observation never re-enters the wrapper or its recovery.

 @module
 */

import {
  readHistory,
  stateOf,
  treeBytes,
} from './git-read-fixture.ts';
import type {
  AuxiliaryObservation,
  ContentState,
  RunObservation,
} from './invariant-model-fixture.ts';

import {
  checkExitConsistency,
  extractPolicyEvents,
} from './jsonl-event-fixture.ts';
import {
  contentOf,
  type WorkloadLedger,
} from './ledger-fixture.ts';
import {
  type HookChecks,
  observeAttempt,
  settledPushRecords,
} from './observation-attempt-fixture.ts';
import { runProcess, } from './process-fixture.ts';
import { showPushNotices, } from './push-notice-fixture.ts';
import type { ScenarioRepository, } from './repository-fixture.ts';
import { settleServiceWork, } from './service-settle-fixture.ts';
import { readWorktree, } from './worker-fixture.ts';
import {
  findLeftovers,
  findStagedDifferences,
  findAmendedPublished,
} from './observation-fixture-the-observations.ts';

//endregion Repository state

//region Run

/**
 Gathers the complete observation of one scenario run.

 @param repository - scenario repository

 @param ledger - scenario ledger

 @param checks - facts to collect

 @param expectations - scenario-specific expectations

 @returns observation for {@link checkInvariants}

 @example
 ```ts
 await observeRun({ repository, ledger, checks, expectations: [] });
 ```
 */
export async function observeRun({
  repository,
  ledger,
  checks,
  expectations,
}: Readonly<{
  repository: ScenarioRepository;
  ledger: WorkloadLedger;
  checks: HookChecks;
  expectations: RunObservation['expectations'];
}>,): Promise<RunObservation> {
  // The remote reaches a commit the service landed only after the commit returned, so the run is observed afterwards.
  /**
   Records the service did not finish.
   */
  const unsettledWork = await settleServiceWork(repository.gitDir,);
  // A refused push leaves a notice that the next wrapped command shows, so one runs before the ledger is read.
  await showPushNotices({
    repository,
    ledger,
  },);
  /**
   Ledger contents.
   */
  const snapshot = ledger.snapshot();
  /**
   Local-branch history.
   */
  const history = await readHistory(repository,);
  /**
   Settled push records per landed commit.
   */
  const records = await settledPushRecords(repository,);
  /**
   Landed amends that replaced a commit the remote already had.
   */
  const amendedPublished = await findAmendedPublished({
    repository,
    attempts: snapshot.attempts,
    history,
  },);
  /**
   Attempt observations.
   */
  const attempts = await Promise.all(snapshot.attempts
    .map(async function observe(attempt,) {
      return await observeAttempt({
        repository,
        attempt,
        attempts: snapshot.attempts,
        auxiliaries: snapshot.auxiliaries,
        history,
        checks,
        records,
        amendedPublished,
      },);
    },),);
  /**
   Parent-side contents replaced by landed commits, per path.
   */
  const replacedEntries = await Promise.all(history.flatMap(function landedByAttempt(commit,) {
    return snapshot.attempts
      .filter(function carries(attempt,) {
        return commit.message
          .includes(`[${attempt.token}]`,)
          && (commit.parent !== undefined);
      },)
      .flatMap(function replacedPaths(attempt,) {
        return attempt.selectedPaths
          .map(async function replacedContent(path,) {
            return [
              path,
              stateOf(await treeBytes({
                repository,
                commit: commit.parent ?? commit.oid,
                path,
              },),),
            ] as const;
          },);
      },);
  },),);
  /**
   Replaced contents grouped by path.
   */
  const replaced = new Map([...Map.groupBy(
    replacedEntries,
    function byPath([path,],) {
      return path;
    },
  ),].map(function contents([path, entries,],) {
    return [
      path,
      entries.map(function content([, state,],) {
        return state;
      },),
    ] as const;
  },),);
  /**
   Auxiliary command observations.
   */
  const auxiliaries = snapshot.auxiliaries
    .map(function observeAuxiliary(auxiliary,): AuxiliaryObservation {
    /**
     Decoded events for wrapper commands.
     */
      const extraction = extractPolicyEvents(auxiliary.wrapper ? auxiliary.outcome
        .stderr : '',);
      return {
        label: auxiliary.label,
        exitCode: auxiliary.outcome
          .exitCode,
        mustSucceed: auxiliary.mustSucceed,
        stderrTail: auxiliary.outcome
          .stderr
          .trim()
          .split('\n',)
          .slice(-2,)
          .join(' | ',),
        eventIssues: [
          ...extraction.issues,
          ...checkExitConsistency({
            exitCode: auxiliary.outcome
              .exitCode,
            events: extraction.events,
          },),
        ],
      };
    },);
  /**
   Final worktree contents of tracked harness paths.
   */
  const worktree = await Promise.all([...snapshot.worktree,].map(async function compare([path, expected,]: readonly [
    string,
    ContentState
  ],) {
    return {
      path,
      expected,
      actual: contentOf((await readWorktree({
        repository,
        path,
      },)).bytes,),
    };
  },),);
  /**
   `git fsck` settlement.
   */
  const fsck = await runProcess({
    command: repository.realGit,
    args: [
      'fsck',
      '--strict',
      '--no-dangling',
      '--no-progress',
    ],
    cwd: repository.worktree,
    env: repository.realEnv,
  },);
  return {
    attempts,
    auxiliaries,
    worktree,
    staged: await findStagedDifferences({
      repository,
      stagedByHarness: snapshot.staged,
      replaced,
    },),
    leftovers: await findLeftovers(repository,),
    unsettledWork,
    fsck: {
      exitCode: fsck.exitCode,
      output: `${fsck.stdout}${fsck.stderr}`,
    },
    expectations,
  };
}

//endregion Run
