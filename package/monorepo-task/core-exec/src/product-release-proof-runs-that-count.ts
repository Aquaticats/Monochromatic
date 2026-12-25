/**
 Which runs of the push checks count for a release: what one run says, whether it tested the release's suites as the
 released commit holds them, and whether it may still record more.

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
import {
  failuresInJobsOf,
  type RunFailures,
} from './product-release-proof-failures-in-a-run.ts';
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
 What one run's steps say: the records it wrote of whole checks, and what it says went wrong.
 */
export type RunSays = {
  readonly records: ReadonlyMap<string, RecordMark>;
  readonly failures: RunFailures;
};

/**
 What one run's steps say.

 @param runner - the program every read goes through

 @param repository - the repository

 @param run - the run

 @param attempts - how many times the read may be tried

 @returns its records and failures

 @example
 ```ts
 await saysOfRun({ runner, repository: 'o/n', run, attempts: 3 });
 ```
 */
async function saysOfRun({
  runner,
  repository,
  run,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly run: ProofRun;
  readonly attempts: number;
},): Promise<RunSays> {
  /**
   The steps of the run's jobs.
   */
  const jobs = stepsOf(await readApi({
    runner,
    path: `repos/${repository}/actions/runs/${String(run.id,)}/jobs${JOB_QUERY}`,
    attempts,
  },),);
  return {
    records: recordEntriesInJobsOf({
      jobs,
      checks: CHECK_CATALOGUE,
    },),
    failures: failuresInJobsOf({
      jobs,
      checks: CHECK_CATALOGUE,
    },),
  };
}

/**
 Makes the reading of what runs say that reads a run that ended once. A run that is re-run is under way again and is
 read anew, at each look until it ends.

 @param runner - the program every read goes through

 @param repository - the repository

 @param attempts - how many times one read may be tried

 @returns the function that answers what one run says

 @example
 ```ts
 const saysOf = saysReaderOf({ runner, repository: 'o/n', attempts: 3 });
 await saysOf(run);
 ```
 */
export function saysReaderOf({
  runner,
  repository,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly attempts: number;
},): (run: ProofRun,) => Promise<RunSays> {
  /**
   What runs that ended say, by run.
   */
  const ended = new Map<number, RunSays>();
  return async function saysOf(run: ProofRun,): Promise<RunSays> {
    if (run.status !== 'completed') {
      ended.delete(run.id,);
      return await saysOfRun({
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
     What it says.
     */
    const says = await saysOfRun({
      runner,
      repository,
      run,
      attempts,
    },);
    ended.set(
      run.id,
      says,
    );
    return says;
  };
}

//endregion Reading one run

//region Which runs count

/**
 Makes the answer to whether a run tested the released commit's suites as it holds them, remembering what never changes:
 what differs at each commit compared. A run's commit is fetched when this checkout lacks it, so a run is asked about
 only when what it says matters.

 @param runner - the program every read goes through

 @param needs - what the release needs

 @returns the function that answers one run

 @example
 ```ts
 const testsTheSame = sameSuitesCheckOf({ runner, needs });
 await testsTheSame(run);
 ```
 */
export function sameSuitesCheckOf({
  runner,
  needs,
}: {
  readonly runner: ProgramRunner;
  readonly needs: ProductNeeds;
},): (run: ProofRun,) => Promise<boolean> {
  /**
   What differs at each run's commit already compared, by commit.
   */
  const movedAt = new Map<string, readonly string[]>();
  return async function testsTheSame({ headSha, }: ProofRun,): Promise<boolean> {
    /**
     What an earlier question found of this commit.
     */
    const known = movedAt.get(headSha,);
    if (known !== undefined)
      return known.length === 0;
    await holdCommit({
      runner,
      commit: headSha,
    },);
    /**
     What the suites read differently there.
     */
    const moved = await movedSuitesOf({
      needs,
      from: headSha,
      runner,
    },);
    movedAt.set(
      headSha,
      moved,
    );
    return moved.length === 0;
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
