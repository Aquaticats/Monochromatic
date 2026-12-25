/**
 Looks once for the proof of a release: which suites the runs of the push checks have passed at the released commit,
 which a run found red, which a run under way may still pass, and which none will. It reads the Actions API, and fetches
 a run's commit only when this checkout lacks it.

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
  saidOfSuite,
  suitesOf,
  type ProductNeeds,
  type Suite,
} from './product-release-proof-needs.ts';
import {
  manualRunsAt,
  pushRunsSince,
  type ProofRun,
} from './product-release-proof-runs.ts';
import { proofRefPrefixOf, } from './product-release-proof-start.ts';

//region What one look finds

/**
 What one look found.
 */
export type ProofAnswer = ProofFound | ProofNotFound | ProofMissing;

/**
 Every suite passed.
 */
type ProofFound = {
  readonly state: 'proven';
  /**
   The runs that passed them.
   */
  readonly runs: readonly ProofRun[];
};

/**
 No proof: a suite is red, or a run that may still pass the rest is under way.
 */
type ProofNotFound = {
  readonly state: 'refused' | 'waiting';
  /**
   The suites and the run concerned.
   */
  readonly reason: string;
};

/**
 Some suites have no result and no run under way will give one, so one has to be started.
 */
type ProofMissing = {
  readonly state: 'missing';
  readonly suites: readonly Suite[];
};

/**
 What the runs said of one suite, and which run said it.
 */
type Said = {
  readonly suite: Suite;
  readonly verdict: 'passed' | 'red';
  readonly run: ProofRun;
};

//endregion What one look finds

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
function sameSuitesFilterOf({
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
function mayStillRecord({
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

//region One look

/**
 The names of some suites, as a sentence lists them.

 @param suites - the suites

 @returns the names

 @example
 ```ts
 namesOf(suites);
 ```
 */
export function namesOf(suites: readonly Suite[],): string {
  return suites
    .map(function nameOf({ name, }: Suite,): string {
      return name;
    },)
    .join(' ',);
}

/**
 Why a release with a red suite is refused: which suite, in which run, and what can still be done.

 @param red - the red suites, each with the run that found it

 @param commit - the released commit

 @returns the sentence

 @example
 ```ts
 redReason({ red, commit });
 ```
 */
function redReason({
  red,
  commit,
}: {
  readonly red: readonly Said[];
  readonly commit: string;
},): string {
  /**
   One sentence for each run that found something red.
   */
  const byRun = [...new Set(red.map(function urlOf({ run, }: Said,): string {
    return run.url;
  },),),]
    .map(function sentenceOfRun(url: string,): string {
      /**
       What that run found red.
       */
      const suites = red
        .filter(function isOfRun({ run, }: Said,): boolean {
          return run.url === url;
        },)
        .map(function suiteOf({ suite, }: Said,): Suite {
          return suite;
        },);
      return `${namesOf(suites,)} failed in ${url}`;
    },);
  return `red at ${commit}: ${byRun.join('; ',)}. If the failure is not the commit's, re-run the failed jobs of that run and then of this release`;
}

/**
 Makes the looking for a release's proof, one look at a time.

 A suite is passed when a run that tested it as the released commit holds it recorded its pass: a push run of `main`, or
 a run of the released commit started by hand or by a release, which counts only for what its record says it looked at.
 The newest run that says anything of a suite decides it, and a red one does not while a newer run is under way.

 @param runner - the program every read goes through

 @param repository - the repository the reads are addressed to

 @param needs - what the release needs

 @param productId - the released product

 @param attempts - how many times one read may be tried

 @returns the function that looks once; it takes the branch this release started a run on, or an empty string

 @example
 ```ts
 const look = proofSearchOf({ runner, repository: 'owner/name', needs, productId: 'ide', attempts: 3 });
 await look('');
 ```
 */
export function proofSearchOf({
  runner,
  repository,
  needs,
  productId,
  attempts,
}: {
  readonly runner: ProgramRunner;
  readonly repository: string;
  readonly needs: ProductNeeds;
  readonly productId: string;
  readonly attempts: number;
},): (startedRef: string,) => Promise<ProofAnswer> {
  /**
   The suites the release needs.
   */
  const suites = suitesOf(needs,);
  /**
   Keeps the push runs that tested them as the released commit holds them.
   */
  const sameAsReleased = sameSuitesFilterOf({
    runner,
    needs,
  },);
  return async function look(startedRef: string,): Promise<ProofAnswer> {
    /**
     The manual runs of the commit and the push runs that count, newest first.
     */
    const [manualRuns, pushRuns,] = await Promise.all([
      manualRunsAt({
        runner,
        repository,
        commit: needs.commit,
        attempts,
      },),
      pushRunsSince({
        runner,
        repository,
        since: needs.committedAt,
        attempts,
      },),
    ],);
    /**
     Both together, newest first.
     */
    const runs = [
      ...manualRuns,
      ...await sameAsReleased(pushRuns,),
    ].toSorted(function newestFirst(
      left: ProofRun,
      right: ProofRun,
    ): number {
      return right.createdAt - left.createdAt;
    },);
    /**
     What has been said of each suite, by name.
     */
    const said = new Map<string, Said>();
    /**
     The runs that may still say something.
     */
    const underWay: ProofRun[] = [];
    /* oxlint-disable eslint/no-await-in-loop -- newest first, and no older run is read once every suite is decided. */
    for (const run of runs) {
      if (said.size === suites.length)
        break;
      /**
       What the run recorded.
       */
      const records = await recordsOfRun({
        runner,
        repository,
        run,
        attempts,
      },);
      for (const suite of suites) {
        if (said.has(suite.name,))
          continue;
        /**
         What it says of this suite.
         */
        const verdict = saidOfSuite({
          suite,
          records,
          headCommit: run.headSha,
          manual: run.manual,
        },);
        if ((verdict === 'passed') || ((verdict === 'red') && (underWay.length === 0))) {
          said.set(
            suite.name,
            {
              suite,
              verdict,
              run,
            },
          );
        }
      }
      if (mayStillRecord({
        run,
        productId,
      },))
        underWay.push(run,);
    }
    /* oxlint-enable eslint/no-await-in-loop */
    /**
     The red ones.
     */
    const red = [...said.values(),].filter(function isRed({ verdict, }: Said,): boolean {
      return verdict === 'red';
    },);
    if (red.length > 0) {
      return {
        state: 'refused',
        reason: redReason({
          red,
          commit: needs.commit,
        },),
      };
    }
    /**
     The suites nothing has been said of.
     */
    const open = suites.filter(function isOpen({ name, }: Suite,): boolean {
      return !said.has(name,);
    },);
    if (open.length === 0) {
      return {
        state: 'proven',
        runs: [...new Set([...said.values(),].map(function runOf({ run, }: Said,): ProofRun {
          return run;
        },),),],
      };
    }
    /**
     The newest run that may still pass them.
     */
    const [awaited,] = underWay;
    if (awaited !== undefined) {
      return {
        state: 'waiting',
        reason: `${awaited.url} is under way, with no pass yet of ${namesOf(open,)}`,
      };
    }
    if (startedRef === '') {
      return {
        state: 'missing',
        suites: open,
      };
    }
    /**
     The run this release started, once the API lists it.
     */
    const started = manualRuns.find(function isStarted({ headBranch, }: ProofRun,): boolean {
      return headBranch === startedRef;
    },);
    return started === undefined
      ? {
        state: 'waiting',
        reason: `the run started on ${startedRef} is not listed yet`,
      }
      : {
        state: 'refused',
        reason: `${started.url}, which this release started at ${needs.commit}, ended without a pass of ${namesOf(open,)}; its log says why. Re-run the failed jobs of this release to have them run again`,
      };
  };
}

//endregion One look
