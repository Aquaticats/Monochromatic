#!/usr/bin/env node

/**
 The proof step of a release workflow: finds the run of the push checks that passed the released product's suites, says
 which it is, and holds a real release until there is one. No suite is started here: the push checks of the released
 commit, or of a later one that reads the same, run them anyway, so a release that started them would run them twice.

 Reads `RELEASED_PRODUCT` (an id of `product-release-proof-products.data.ts`), `RELEASE_COMMIT` (checked out),
 `GITHUB_REPOSITORY`, `DRY_RUN` and `WAIT_MINUTES`; `POLL_SECONDS` shortens the time between two looks. A real release
 waits for up to `WAIT_MINUTES` and fails without proof. A dry run looks once, says what a real release would do, and
 succeeds either way. Writes the outputs `proof-url` and `proof-commit`, empty without proof.

 @example
 ```bash
 RELEASED_PRODUCT=ide RELEASE_COMMIT="$(git rev-parse HEAD)" GITHUB_REPOSITORY=owner/name DRY_RUN=true WAIT_MINUTES=0 \
   node package/monorepo-task/core-exec/src/product-release-proof.ts
 ```
 */

import { setTimeout as wait, } from 'node:timers/promises';

import { SelectionError, } from './ci-push-checks-error.ts';
import { runProgram, } from './ci-push-checks-program-run.ts';
import { READ_ATTEMPTS, } from './ci-push-checks-records.ts';
import type { PushCheck, } from './ci-push-checks-types.ts';
import {
  appendToRunnerFile,
  failWith,
  requiredEnvironment,
  runStep,
  say,
} from './github-actions-step-support.ts';
import { productNeedsOf, } from './product-release-proof-needs.ts';
import {
  RELEASED_PRODUCTS,
  type ReleasedProduct,
} from './product-release-proof-products.data.ts';
import {
  proofSearchOf,
  type ProofAnswer,
} from './product-release-proof-search.ts';

/**
 How long a waiting release waits between two looks: the jobs of a push run end minutes apart.
 */
const POLL_SECONDS = 120;

/**
 How many milliseconds a second holds.
 */
const SECOND_MS = 1_000;

/**
 How many seconds a minute holds.
 */
const MINUTE_SECONDS = 60;

/**
 The product named by the environment.

 @returns it

 @throws {@link SelectionError} for a name no released product has

 @example
 ```ts
 namedProduct();
 ```
 */
function namedProduct(): ReleasedProduct {
  /**
   The name given.
   */
  const id = requiredEnvironment('RELEASED_PRODUCT',);
  /**
   The entry of that name.
   */
  const product = RELEASED_PRODUCTS.find(function isNamed(candidate: ReleasedProduct,): boolean {
    return candidate.id === id;
  },);
  if (product === undefined)
    throw new SelectionError(`RELEASED_PRODUCT is ${id}, and product-release-proof-products.data.ts names no such product`,);
  return product;
}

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
  if (blank || (!Number.isFinite(value,)) || (value < 0))
    throw new SelectionError(`${name} is ${JSON.stringify(text,)}, which is no duration`,);
  return value;
}

/**
 Writes the step's outputs and, for a proof, the line of the run's summary that names it.

 @param url - the proving run's page, or an empty string

 @param commit - the commit that run tested, or an empty string

 @param title - the product's title

 @example
 ```ts
 await publishProof({ url: '', commit: '', title: 'IDE' });
 ```
 */
async function publishProof({
  url,
  commit,
  title,
}: {
  readonly url: string;
  readonly commit: string;
  readonly title: string;
},): Promise<void> {
  await appendToRunnerFile({
    variable: 'GITHUB_OUTPUT',
    text: `proof-url=${url}\nproof-commit=${commit}\n`,
  },);
  if (url !== '') {
    await appendToRunnerFile({
      variable: 'GITHUB_STEP_SUMMARY',
      text: `The push checks passed the ${title}'s suites at \`${commit}\`, on Linux x86_64: ${url}\n`,
    },);
  }
}

/**
 Looks once. In a real release a read that fails is tried again at the next look, because a release that waits outlives
 an hour of the API failing now and then.

 @param look - one look at the runs

 @param dryRun - whether nothing will be published, so that a failed read is shown at once

 @returns what the look found

 @throws {@link SelectionError} for a failed read of a dry run

 @example
 ```ts
 await lookOrWait({ look, dryRun: false });
 ```
 */
async function lookOrWait({
  look,
  dryRun,
}: {
  readonly look: () => Promise<ProofAnswer>;
  readonly dryRun: boolean;
},): Promise<ProofAnswer> {
  try {
    return await look();
  }
  catch (error) {
    if (dryRun || (!(error instanceof SelectionError)))
      throw error;
    return {
      state: 'waiting',
      reason: `the runs could not be read: ${error.message}`,
    };
  }
}

/**
 Looks until there is proof, or there can be none, or the time is up.

 @throws {@link SelectionError} for a bad name or number, or a read that fails in a dry run

 @example
 ```ts
 await proveRelease();
 ```
 */
async function proveRelease(): Promise<void> {
  /**
   What is released.
   */
  const product = namedProduct();
  /**
   Whether nothing will be published.
   */
  const dryRun = requiredEnvironment('DRY_RUN',) !== 'false';
  /**
   How long a real release waits.
   */
  const waitMs = durationOf({
    name: 'WAIT_MINUTES',
    otherwise: '0',
  },) * MINUTE_SECONDS * SECOND_MS;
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
   What must have passed.
   */
  const needs = await productNeedsOf({
    product,
    commit: requiredEnvironment('RELEASE_COMMIT',),
    runner: runProgram,
  },);
  /**
   The checks needed beside the crates' tests, by id.
   */
  const checkIds = needs.checks
    .map(function idOf(check: PushCheck,): string {
      return check.id;
    },);
  /**
   The crates and those checks, as the log names them.
   */
  const crateList = needs.crates
    .join(' ',);
  /**
   What follows the crates, empty for a product with no other check.
   */
  const besides = checkIds.length === 0 ? '' : `; and ${checkIds.join(' ',)}`;
  say(`To release the ${product.title} at ${needs.commit}, one push checks run of main must have passed: the Rust tests of ${crateList}${besides}.`,);
  /**
   One look at the runs.
   */
  const look = proofSearchOf({
    runner: runProgram,
    repository: requiredEnvironment('GITHUB_REPOSITORY',),
    needs,
    attempts: READ_ATTEMPTS,
  },);
  for (;;) {
    /**
     What this look found.
     */
    // Each look reads what the one before could not yet.
    // oxlint-disable-next-line no-await-in-loop
    const answer = await lookOrWait({
      look,
      dryRun,
    },);
    if (answer.state === 'proven') {
      /**
       The proving run's page and commit.
       */
      const {
        url,
        headSha,
      } = answer.run;
      say(`Proven: ${url} passed all of it at ${headSha}.`,);
      // oxlint-disable-next-line no-await-in-loop
      await publishProof({
        url,
        commit: headSha,
        title: product.title,
      },);
      return;
    }
    if (dryRun) {
      say(`::notice::No proof yet, so a real release would ${answer.state === 'refused' ? 'be refused' : 'wait'}: ${answer.reason}`,);
      // oxlint-disable-next-line no-await-in-loop
      await publishProof({
        url: '',
        commit: '',
        title: product.title,
      },);
      return;
    }
    if (answer.state === 'refused') {
      failWith({
        message: `::error::This commit is not released: ${answer.reason}`,
        status: 1,
      },);
    }
    if (Date.now() >= deadline) {
      failWith({
        message: `::error::Still no proof after WAIT_MINUTES, so nothing is released. ${answer.reason}. Re-run the failed jobs of this run once a push checks run has passed it; what is built is kept and nothing is built again.`,
        status: 1,
      },);
    }
    say(`Waiting: ${answer.reason}`,);
    // oxlint-disable-next-line no-await-in-loop
    await wait(pause,);
  }
}

await runStep(proveRelease,);
