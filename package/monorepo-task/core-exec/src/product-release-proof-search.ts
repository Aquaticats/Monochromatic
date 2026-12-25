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
  sameSuitesCheckOf,
  saysReaderOf,
  type RunSays,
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
 What the runs said of one suite, and which run said it. A suite is `held` when the newest run that said anything of it
 found it red while a newer run is under way: that run may still pass it, and no older run may.
 */
type Said = {
  readonly suite: Suite;
  readonly verdict: 'held' | 'passed' | 'red';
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
 Why a release with a red suite is refused: which suite, in which run of which commit, and what can still be done. GitHub
 runs the failed jobs of a run again although the branch it was started on is gone, so this holds for a run a release
 started too.

 @param red - the red suites, each with the run that found it

 @returns the sentences

 @example
 ```ts
 redReason(red);
 ```
 */
function redReason(red: readonly Said[],): string {
  /**
   The runs that found something red, each once.
   */
  const runs = [...new Map(red.map(function runById({ run, }: Said,): readonly [
    number,
    ProofRun,
  ] {
    return [
      run.id,
      run,
    ];
  },),)
    .values(),];
  /**
   One part for each of them.
   */
  const byRun = runs.map(function partOfRun({
    id,
    url,
    headSha,
  }: ProofRun,): string {
    /**
     What that run found red.
     */
    const suites = red
      .filter(function isOfRun({ run, }: Said,): boolean {
        return run.id === id;
      },)
      .map(function suiteOf({ suite, }: Said,): Suite {
        return suite;
      },);
    return `${namesOf(suites,)} failed at ${headSha} in ${url}`;
  },);
  /**
   How each of them is run again.
   */
  const again = runs.map(function commandOf({ id, }: ProofRun,): string {
    return `gh run rerun ${String(id,)} --failed`;
  },);
  return `red: ${byRun.join('; ',)}. If the failure is not the commit's, run the failed jobs again (${again.join(' and ',)}) and then re-run the failed jobs of this release`;
}

/**
 Makes the looking for a release's proof, one look at a time.

 A suite is passed when a run that tested it as the released commit holds it recorded its pass: a push run of `main`, or
 a run of the released commit started by hand or by a release, which counts only for what its record says it looked at.
 The newest run that says anything of a suite decides it. A red one is not decided while a newer run is under way, and no
 older run stands in for it meanwhile. A push run that ended as cancelled is read only before a pass older than it is
 taken, because most of them were replaced before they started.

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
   Whether a run tested them as the released commit holds them.
   */
  const testsTheSame = sameSuitesCheckOf({
    runner,
    needs,
  },);
  /**
   Reads what a run says, once for a run that ended: the job's token has a thousand requests an hour for the whole
   repository, and a release looks again and again for as long as it waits.
   */
  const saysOf = saysReaderOf({
    runner,
    repository,
    attempts,
  },);
  return async function look(startedRef: string,): Promise<ProofAnswer> {
    /**
     The manual runs of the commit and the push runs that may count.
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
      ...pushRuns,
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
    /**
     The verdicts one run gives on the suites nothing has been said of yet.

     @param run - the run

     @param says - what its steps say

     @returns one verdict for each open suite it says anything of
     */
    function newVerdictsOf({
      run,
      says,
    }: {
      readonly run: ProofRun;
      readonly says: RunSays;
    },): readonly Said[] {
      return suites.flatMap(function ofSuite(suite: Suite,): readonly Said[] {
        if (said.has(suite.name,))
          return [];
        /**
         What the run says of it.
         */
        const verdict = saidOfSuite({
          suite,
          records: says.records,
          failures: says.failures,
          headCommit: run.headSha,
          manual: run.manual,
        },);
        if (verdict === 'unproven')
          return [];
        /**
         Whether a run made after this one may still overrule a red.
         */
        const overtaken = underWay.some(function isNewer({ createdAt, }: ProofRun,): boolean {
          return createdAt > run.createdAt;
        },);
        return [{
          suite,
          verdict: (verdict === 'red') && overtaken ? 'held' : verdict,
          run,
        },];
      },);
    }
    /**
     Takes what one run says of the suites still open.

     @param verdicts - what it says of them
     */
    function take(verdicts: readonly Said[],): void {
      for (const verdict of verdicts) {
        said.set(
          verdict.suite
            .name,
          verdict,
        );
      }
    }
    /**
     Cancelled push runs newer than the one being read, not read so far.
     */
    const passedOver: ProofRun[] = [];
    /* oxlint-disable eslint/no-await-in-loop -- newest first, and no older run is read once every suite is decided. */
    for (const run of runs) {
      if (said.size === suites.length)
        break;
      if (run.endedCancelled) {
        passedOver.push(run,);
        continue;
      }
      if (!(await testsTheSame(run,))) {
        // A run made before the released commit tested an earlier one; when that already differs, the runs before it
        // tested commits further back still, so looking at them would fetch a commit each for nothing.
        if (run.createdAt < needs.committedAt)
          break;
        continue;
      }
      /**
       What the run says.
       */
      const says = await saysOf(run,);
      if (newVerdictsOf({
        run,
        says,
      },)
        .some(function isPass({ verdict, }: Said,): boolean {
          return verdict === 'passed';
        },)) {
        // Before a pass is taken, the cancelled runs newer than it say what they found: a failure of theirs wins over it.
        for (const cancelled of passedOver.splice(0,)) {
          /**
           What the cancelled run says.
           */
          const found = await saysOf(cancelled,);
          /**
           What that says of the suites still open.
           */
          const verdicts = newVerdictsOf({
            run: cancelled,
            says: found,
          },);
          // Its commit is compared only when it has something to say: most cancelled runs hold no job.
          if ((verdicts.length > 0) && (await testsTheSame(cancelled,)))
            take(verdicts,);
        }
      }
      take(newVerdictsOf({
        run,
        says,
      },),);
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
        reason: redReason(red,),
        failures: red,
      };
    }
    /**
     The suites whose red a run under way may still overrule.
     */
    const held = [...said.values(),].filter(function isHeld({ verdict, }: Said,): boolean {
      return verdict === 'held';
    },);
    /**
     The suites nothing has been said of.
     */
    const open = suites.filter(function isOpen({ name, }: Suite,): boolean {
      return !said.has(name,);
    },);
    if ((open.length === 0) && (held.length === 0)) {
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
        reason: `${awaited.url} is under way, with no pass yet of ${namesOf([
          ...held.map(function suiteOf({ suite, }: Said,): Suite {
            return suite;
          },),
          ...open,
        ],)}`,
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
