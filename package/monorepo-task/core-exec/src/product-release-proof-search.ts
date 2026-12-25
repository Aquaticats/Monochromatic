/**
 Looks once for the proof of a release: which suites the runs of the push checks have passed at the released commit,
 which a run found red, which a run under way may still pass, and which none will. It reads the Actions API, and fetches
 a run's commit only when this checkout lacks it.

 Imports only `node:` modules and sibling files that do, because the release job runs it with the runner's own Node.

 @module
 */

import type { ProgramRunner, } from './ci-push-checks-types.ts';
import {
  saidOfSuite,
  suitesOf,
  type ProductNeeds,
  type Suite,
} from './product-release-proof-needs.ts';
import {
  mayStillRecord,
  recordsReaderOf,
  sameSuitesFilterOf,
} from './product-release-proof-runs-that-count.ts';
import {
  manualRunsAt,
  pushRunsSince,
  type ProofRun,
} from './product-release-proof-runs.ts';

//region What one look finds

/**
 What one look found.
 */
export type ProofAnswer = ProofFound | ProofRefused | ProofAwaited | ProofMissing;

/**
 A suite that did not pass, with the run that says so.
 */
export type SuiteFailure = {
  readonly suite: Suite;
  readonly run: ProofRun;
};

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
 The release is refused: a suite is red, or the run started for it ended without a pass of one.
 */
type ProofRefused = {
  readonly state: 'refused';
  /**
   The suites and the run concerned.
   */
  readonly reason: string;
  /**
   What did not pass, so that the refusal can name the failing tests.
   */
  readonly failures: readonly SuiteFailure[];
};

/**
 No proof yet: a run that may still pass the rest is under way, or the one started is not listed yet.
 */
type ProofAwaited = {
  readonly state: 'waiting';
  /**
   What is awaited.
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
  /**
   Reads a run's records, once for a run that ended: the job's token has a thousand requests an hour for the whole
   repository, and a release looks every minute for as long as it waits.
   */
  const recordsOf = recordsReaderOf({
    runner,
    repository,
    attempts,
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
      const records = await recordsOf(run,);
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
        failures: red,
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
        failures: open.map(function failureOf(suite: Suite,): SuiteFailure {
          return {
            suite,
            run: started,
          };
        },),
      };
  };
}

//endregion One look
