#!/usr/bin/env node

/**
 The proof job of a release workflow: makes sure the push checks passed the released product's suites at the released
 commit, and says which runs did. Nothing is attested, tagged or released before this job succeeded: the builds run
 beside it, their files are workflow artifacts meanwhile, and the jobs that attest and publish need it.

 A suite already passed is not run again. A suite no run passed, and none under way will, is run now: the job starts the
 push checks for it on a branch at the released commit (`product-release-proof-start.ts`) and waits for the result. A red
 suite refuses the release. A dry run does all of this too, so that it shows what a real release would do.

 Reads `RELEASED_PRODUCT` (an id of `product-release-proof-products.data.ts`), `RELEASE_COMMIT` (checked out),
 `GITHUB_REPOSITORY`, `GITHUB_RUN_ID`, `GITHUB_RUN_ATTEMPT`, `RUNNER_TEMP` and `WAIT_MINUTES`; `POLL_SECONDS` and
 `UNREAD_MINUTES` shorten the times between two looks and before looks that all fail end the release. The branch a run
 is started on is written down under `RUNNER_TEMP` first, and `product-release-proof-cleanup.ts` removes it afterwards.

 @example
 ```bash
 RELEASED_PRODUCT=ide RELEASE_COMMIT="$(git rev-parse HEAD)" GITHUB_REPOSITORY=owner/name GITHUB_RUN_ID=1 \
   GITHUB_RUN_ATTEMPT=1 WAIT_MINUTES=300 node package/monorepo-task/core-exec/src/product-release-proof.ts
 ```
 */

import { writeFile, } from 'node:fs/promises';
import { setTimeout as wait, } from 'node:timers/promises';

import { SelectionError, } from './ci-push-checks-error.ts';
import { runProgram, } from './ci-push-checks-program-run.ts';
import { READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';
import { failingTestsOf, } from './product-release-proof-failing-tests.ts';
import {
  productNeedsOf,
  suitesOf,
} from './product-release-proof-needs.ts';
import { releasedProductNamed, } from './product-release-proof-products.data.ts';
import type { ProofRun, } from './product-release-proof-runs.ts';
import {
  namesOf,
  proofSearchOf,
  type ProofAnswer,
  type SuiteFailure,
} from './product-release-proof-search.ts';
import {
  madeBranchFileOf,
  proofRefOf,
  startProofRun,
} from './product-release-proof-start.ts';

/**
 How long a waiting release waits between two looks. The jobs of a run end minutes apart, and each look spends requests
 of the thousand an hour the job's token has for the whole repository.
 */
const POLL_SECONDS = 120;

/**
 How many minutes of looks may all fail before the release says why and ends: the API fails now and then, and a failure
 that lasts this long is not one it waits out, such as a permission the job lacks or an answer this program cannot read.
 */
const UNREAD_MINUTES = 15;

/**
 How many milliseconds a second holds.
 */
const SECOND_MS = 1_000;

/**
 How many seconds a minute holds.
 */
const MINUTE_SECONDS = 60;

/**
 A number of seconds or minutes from the environment.

 @param name - the variable

 @param otherwise - its value when unset

 @returns the number

 @throws {@link SelectionError} for anything that is no number of zero or more

 @example
 ```ts
 durationOf({ name: 'WAIT_MINUTES', otherwise: '0' });
 ```
 */
function durationOf({
  name,
  otherwise,
}: {
  readonly name: string;
  readonly otherwise: string;
},): number {
  /**
   The text given.
   */
  const text = process.env[name] ?? otherwise;
  /**
   It as a number.
   */
  const value = Number(text,);
  /**
   Whether nothing was written at all, which `Number` would read as zero.
   */
  const blank = text
    .trim()
    === '';
  if (blank
    || (!Number.isFinite(value,))
    || (value < 0))
    throw new SelectionError(`${name} is ${JSON.stringify(text,)}, which is no duration`,);
  return value;
}

/**
 A look that could not read the runs, and why.
 */
type UnreadRuns = {
  readonly state: 'unread';
  readonly message: string;
};

/**
 Looks once. A read that fails is tried again at the next look, because a release that waits outlives an hour of the API
 failing now and then.

 @param look - one look at the runs

 @param startedRef - the branch this release started a run on, or an empty string

 @returns what the look found, or why it could not look

 @example
 ```ts
 await lookOrWait({ look, startedRef: '' });
 ```
 */
async function lookOrWait({
  look,
  startedRef,
}: {
  readonly look: (startedRef: string,) => Promise<ProofAnswer>;
  readonly startedRef: string;
},): Promise<ProofAnswer | UnreadRuns> {
  try {
    return await look(startedRef,);
  }
  catch (error) {
    if (!(error instanceof SelectionError))
      throw error;
    return {
      state: 'unread',
      message: error.message,
    };
  }
}

/**
 Says which runs proved the release, in the log and in the run's summary.

 @param runs - the runs

 @param title - the product's title

 @param commit - the released commit

 @example
 ```ts
 await publishProof({ runs, title: 'IDE', commit });
 ```
 */
async function publishProof({
  runs,
  title,
  commit,
}: {
  readonly runs: readonly ProofRun[];
  readonly title: string;
  readonly commit: string;
},): Promise<void> {
  /**
   One line for each run.
   */
  const lines = runs.map(function lineOf({
    url,
    headSha,
  }: ProofRun,): string {
    return `${url} at \`${headSha}\``;
  },);
  say(`Proven: the push checks passed the ${title}'s suites for ${commit}, in ${lines.join(' and ',)}.`,);
  await appendToRunnerFile({
    variable: 'GITHUB_STEP_SUMMARY',
    text: `The push checks passed the ${title}'s suites for \`${commit}\`, on Linux x86_64:\n\n${lines.map(function item(line: string,): string {
      return `- ${line}\n`;
    },)
      .join('',)}`,
  },);
}

/**
 Names the failing tests of what did not pass, as far as the logs name them.

 @param failures - the suites with the run of each

 @param repository - the repository

 @returns the sentences, each led by a space, or an empty string

 @example
 ```ts
 await namedTestsOf({ failures, repository: 'o/n' });
 ```
 */
async function namedTestsOf({
  failures,
  repository,
}: {
  readonly failures: readonly SuiteFailure[];
  readonly repository: string;
},): Promise<string> {
  /**
   What each suite's logs name.
   */
  const sentences = await Promise.all(failures.map(async function ofFailure({
    suite,
    run,
  }: SuiteFailure,): Promise<string> {
    /**
     The lines that name failing tests.
     */
    const lines = await failingTestsOf({
      runner: runProgram,
      repository,
      runId: run.id,
      suite,
      attempts: READ_ATTEMPTS,
    },);
    return lines.length === 0 ? '' : ` ${suite.name}: ${lines.join('; ',)}.`;
  },),);
  return sentences.join('',);
}

/**
 Looks until there is proof, or a suite is red, or the time is up, and starts the run that is missing.

 @throws {@link SelectionError} for a bad name or number, or a start that is refused

 @example
 ```ts
 await proveRelease();
 ```
 */
async function proveRelease(): Promise<void> {
  /**
   What is released.
   */
  const product = releasedProductNamed(requiredEnvironment('RELEASED_PRODUCT',),);
  /**
   The released commit.
   */
  const commit = requiredEnvironment('RELEASE_COMMIT',);
  /**
   The repository.
   */
  const repository = requiredEnvironment('GITHUB_REPOSITORY',);
  /**
   The branch this attempt would start its run on.
   */
  const ref = proofRefOf({
    productId: product.id,
    runId: requiredEnvironment('GITHUB_RUN_ID',),
    attempt: requiredEnvironment('GITHUB_RUN_ATTEMPT',),
  },);
  /**
   How long the release waits.
   */
  const waitMs = durationOf({
    name: 'WAIT_MINUTES',
    otherwise: '0',
  },)
    * MINUTE_SECONDS
    * SECOND_MS;
  /**
   When it stops waiting.
   */
  const deadline = Date.now() + waitMs;
  /**
   The time between two looks.
   */
  const pause = durationOf({
    name: 'POLL_SECONDS',
    otherwise: String(POLL_SECONDS,),
  },) * SECOND_MS;
  /**
   How long looks that all fail go on.
   */
  const unreadMs = durationOf({
    name: 'UNREAD_MINUTES',
    otherwise: String(UNREAD_MINUTES,),
  },)
    * MINUTE_SECONDS
    * SECOND_MS;
  /**
   Where the branch is written down before it is made.
   */
  const madeBranchFile = madeBranchFileOf(requiredEnvironment('RUNNER_TEMP',),);
  /**
   What must have passed.
   */
  const needs = await productNeedsOf({
    product,
    commit,
    runner: runProgram,
  },);
  say(`To release the ${product.title} at ${commit}, the push checks must have passed: ${namesOf(suitesOf(needs,),)}.`,);
  say(`Looking every ${String(pause / SECOND_MS,)} seconds until they have.`,);
  /**
   One look at the runs.
   */
  const look = proofSearchOf({
    runner: runProgram,
    repository,
    needs,
    productId: product.id,
    attempts: READ_ATTEMPTS,
  },);
  /**
   The branch a run was started on, empty until one was.
   */
  const started = { ref: '', };
  /**
   What was last said to be waited for.
   */
  const said = { last: '', };
  /**
   When the first of the looks that all failed since the last one that read was made, zero while the last one read.
   */
  const unread = { since: 0, };
  /* oxlint-disable eslint/no-await-in-loop -- each look reads what the one before could not yet. */
  for (;;) {
    /**
     What this look found.
     */
    const answer = await lookOrWait({
      look,
      startedRef: started.ref,
    },);
    if (answer.state === 'unread') {
      unread.since ||= Date.now();
      if ((Date.now() - unread.since) >= unreadMs) {
        failWith({
          message: `::error::The runs could not be read for ${String(unreadMs / (MINUTE_SECONDS * SECOND_MS),)} minutes, so nothing is released: ${answer.message}`,
          status: 1,
        },);
      }
    }
    else
      unread.since = 0;
    if (answer.state === 'proven') {
      await publishProof({
        runs: answer.runs,
        title: product.title,
        commit,
      },);
      return;
    }
    if (answer.state === 'refused') {
      /**
       The tests the logs name, one sentence for each suite that names any.
       */
      const named = await namedTestsOf({
        failures: answer.failures,
        repository,
      },);
      failWith({
        message: `::error::Not released: ${answer.reason}.${named}`,
        status: 1,
      },);
    }
    if (answer.state === 'missing') {
      say(`No run passed, and none under way will: ${namesOf(answer.suites,)}. Starting the push checks for them on ${ref}.`,);
      // Written before the branch is asked for, so that a step stopped between the two still has it removed.
      await writeFile(
        madeBranchFile,
        ref,
      );
      await startProofRun({
        runner: runProgram,
        repository,
        ref,
        commit,
        suites: answer.suites,
        attempts: READ_ATTEMPTS,
      },);
      started.ref = ref;
    }
    else {
      /**
       What is waited for, a look that failed included.
       */
      const reason = answer.state === 'unread' ? `the runs could not be read: ${answer.message}` : answer.reason;
      if (reason !== said.last) {
        // Said once for each thing waited for, not at every look.
        say(`Waiting: ${reason}`,);
        said.last = reason;
      }
    }
    if (Date.now() >= deadline) {
      failWith({
        message: `::error::Still no proof after WAIT_MINUTES, so nothing is released. Re-run the failed jobs of this run once the run it waits for has ended; what is built is kept.`,
        status: 1,
      },);
    }
    await wait(pause,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

await runStep(proveRelease,);
