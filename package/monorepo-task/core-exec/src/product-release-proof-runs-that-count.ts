/**
 Which runs of the push checks count for a release: the push runs of `main` that tested its suites as the released
 commit holds them, what one run recorded, and whether a run may still record more.

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

import { readApi, } from './ci-push-checks-api-answer.ts';
import { CHECK_CATALOGUE, } from './ci-push-checks-catalogue.ts';
import { SelectionError, } from './ci-push-checks-error.ts';
import {
  gitRead,
  isShallowRepository,
} from './ci-push-checks-git.ts';
import {
  recordEntriesInJobsOf,
  type RecordMark,
} from './ci-push-checks-records-marks.ts';
import {
  JOB_QUERY,
  stepsOf,
} from './ci-push-checks-records-runs.ts';
import type { ProgramRunner, } from './ci-push-checks-types.ts';
import {
  movedSuitesOf,
  type ProductNeeds,
} from './product-release-proof-needs.ts';
import type { ProofRun, } from './product-release-proof-runs.ts';
import { proofRefPrefixOf, } from './product-release-proof-start.ts';

//region Reading one run

/**
 Makes sure this checkout holds a commit, fetching it when it does not. A shallow checkout, which a runner's is, takes
 the commit alone; a whole one is never given a shallow boundary, which would cut the history every worktree of it shares.

 @param runner - the program every read goes through

 @param commit - the commit wanted

 @throws {@link SelectionError} when it cannot be fetched

 @example
 ```ts
 await holdCommit({ runner, commit: run.headSha });
 ```
 */
async function holdCommit({
  runner,
  commit,
}: {
  readonly runner: ProgramRunner;
  readonly commit: string;
},): Promise<void> {
  /**
   Whether it is held already.
   */
  const held = await gitRead({
    runner,
    args: [
      'cat-file',
      '-e',
      `${commit}^{commit}`,
    ],
  },);
  if (held.code === 0)
    return;
  /**
   What the fetch answered.
   */
  const fetched = await gitRead({
    runner,
    args: [
      'fetch',
      '--no-tags',
      ...((await isShallowRepository({ runner, },)) ? ['--depth=1',] : []),
      'origin',
      commit,
    ],
  },);
  if (fetched.code !== 0) {
    throw new SelectionError(`fetching ${commit}, which a push run tested, failed: ${fetched.stderr
      .trim()}`,);
  }
}

/**
 The record steps of one run, by check.

 @param runner - the program every read goes through

 @param repository - the repository

 @param run - the run

 @param attempts - how many times the read may be tried

 @returns each recorded check with what its record says

 @example
 ```ts
 await recordsOfRun({ runner, repository: 'o/n', run, attempts: 3 });
 ```
 */
async function recordsOfRun({
  runner,
  repository,
  run,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly run: ProofRun;
  readonly attempts: number;
},): Promise<ReadonlyMap<string, RecordMark>> {
  return recordEntriesInJobsOf({
    jobs: stepsOf(await readApi({
      runner,
      path: `repos/${repository}/actions/runs/${String(run.id,)}/jobs${JOB_QUERY}`,
      attempts,
    },),),
    checks: CHECK_CATALOGUE,
  },);
}

/**
 Makes the reading of runs' records that reads a run that ended once. A run that is re-run is under way again and is
 read anew, at each look until it ends.

 @param runner - the program every read goes through

 @param repository - the repository

 @param attempts - how many times one read may be tried

 @returns the function that answers one run's records

 @example
 ```ts
 const recordsOf = recordsReaderOf({ runner, repository: 'o/n', attempts: 3 });
 await recordsOf(run);
 ```
 */
export function recordsReaderOf({
  runner,
  repository,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly attempts: number;
},): (run: ProofRun,) => Promise<ReadonlyMap<string, RecordMark>> {
  /**
   The records of runs that ended, by run.
   */
  const ended = new Map<number, ReadonlyMap<string, RecordMark>>();
  return async function recordsOf(run: ProofRun,): Promise<ReadonlyMap<string, RecordMark>> {
    if (run.status !== 'completed') {
      ended.delete(run.id,);
      return await recordsOfRun({
        runner,
        repository,
        run,
        attempts,
      },);
    }
    /**
     What an earlier look read of it.
     */
    const held = ended.get(run.id,);
    if (held !== undefined)
      return held;
    /**
     What it records.
     */
    const records = await recordsOfRun({
      runner,
      repository,
      run,
      attempts,
    },);
    ended.set(
      run.id,
      records,
    );
    return records;
  };
}

//endregion Reading one run

//region Which runs count

/**
 Makes the choice of the push runs of `main` that tested the released commit's suites as it holds them, remembering
 what never changes: what differs at each commit compared.

 @param runner - the program every read goes through

 @param needs - what the release needs

 @returns the function that takes the listed runs, newest first, and keeps those

 @example
 ```ts
 const sameAsReleased = sameSuitesFilterOf({ runner, needs });
 await sameAsReleased(runs);
 ```
 */
export function sameSuitesFilterOf({
  runner,
  needs,
}: {
  readonly runner: ProgramRunner;
  readonly needs: ProductNeeds;
},): (runs: readonly ProofRun[],) => Promise<readonly ProofRun[]> {
  /**
   What differs at each run's commit already compared, by commit.
   */
  const movedAt = new Map<string, readonly string[]>();
  return async function sameAsReleased(runs: readonly ProofRun[],): Promise<readonly ProofRun[]> {
    /**
     The ones kept.
     */
    const same: ProofRun[] = [];
    /* oxlint-disable eslint/no-await-in-loop -- one run at a time, so that the stop at an older differing run fetches no older commit. */
    for (const run of runs) {
      if (!movedAt.has(run.headSha,)) {
        await holdCommit({
          runner,
          commit: run.headSha,
        },);
        movedAt.set(
          run.headSha,
          await movedSuitesOf({
            needs,
            from: run.headSha,
            runner,
          },),
        );
      }
      if ((movedAt.get(run.headSha,) ?? []).length === 0) {
        same.push(run,);
        continue;
      }
      // A run made before the released commit tested an earlier one; when that already differs, the runs before it
      // tested commits further back still, so looking at them would fetch a commit each for nothing.
      if (run.createdAt < needs.committedAt)
        break;
    }
    /* oxlint-enable eslint/no-await-in-loop */
    return same;
  };
}

/**
 Whether a run may still record a suite this release needs. A push run has its turn once it is queued or in progress,
 while a `pending` one may still be replaced, and waiting for that could wait for nothing. A manual run is waited for
 only when this product's release started it: what another one was asked for is not known before it records.

 @param run - the run

 @param productId - the released product

 @returns whether it may

 @example
 ```ts
 mayStillRecord({ run, productId: 'ide' });
 ```
 */
export function mayStillRecord({
  run,
  productId,
}: {
  readonly run: ProofRun;
  readonly productId: string;
},): boolean {
  if (run.status === 'completed')
    return false;
  return run.manual
    ? run.headBranch
      .startsWith(proofRefPrefixOf(productId,),)
    : (run.status === 'queued') || (run.status === 'in_progress');
}

//endregion Which runs count
