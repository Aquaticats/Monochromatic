/**
 Decides whether a dispatch of the release workflow got no answer and, when it may have started a run, looks for the
 run on the dispatched branch with growing pauses within a named bound. Nothing here sends the dispatch again.

 @module
 */

import { retryWithGrowingWaits } from '@monochromatic-dev/download-retry-core/ts';

import {
  askGithubWithinItsRateLimit,
  parseIncludedAnswer,
} from './ask-github-within-its-rate-limit.ts';
import {
  defaultRunListLimit,
  dispatchedRunLookupBoundSeconds,
  dispatchedRunLookupFirstPauseSeconds,
  ghProgram,
  millisecondsPerSecond,
  releaseWorkflow,
} from './constants.ts';
import type { DispatchOptions } from './dispatch-options.ts';
import { failureReason } from './follow-run.ts';
import {
  foundValue,
  type Lookup,
  missingValue,
} from './lookup.ts';
import type {
  ProgramCall,
  ProgramResult,
} from './run-program.ts';
import { buildDispatchedRunListArguments } from './run-request-arguments.ts';
import {
  type DispatchedRun,
  newestFreshDispatchedRun,
  parseDispatchedRuns,
} from './run-results.ts';

/**
 Runs one program call to completion and reports how it ended.
 */
export type DispatchProgramRunner = (call: ProgramCall) => Promise<ProgramResult>;

/**
 Words in `gh`'s error text that say GitHub answered no or the workflow name was wrong, which is a refusal and not a
 dispatch whose answer was lost.
 */
const dispatchRefusalWords: readonly string[] = [
  'http ',
  'not logged in',
  'gh auth login',
  'authentication',
  'bad credentials',
  'gh_token',
  'resource not accessible',
  'could not find any workflows',
  'no workflows are enabled',
  'does not exist',
  'unprocessable',
  'forbidden',
  'not found',
];

/**
 A listing that does not hold the run yet, thrown so the growing-wait lookup asks again within its bound.
 */
class NoDispatchedRunYetError extends Error {
  /**
   Why the listing held no run.
   */
  readonly reason: string;

  /**
   Keeps the listing's reason for the caller's miss.

   @param reason - why the listing held no run
   */
  public constructor(reason: string) {
    super(reason);
    this.name = 'NoDispatchedRunYetError';
    this.reason = reason;
  }
}

/**
 Whether `gh workflow run` got no answer at all, so the workflow may have started and the dispatch must not be sent
 again.

 @param result - finished dispatch call

 @returns true when the call failed with no answer that says no

 @example
 ```ts
 dispatchGotNoAnswer({ status: 1, stdout: '', stderr: 'i/o timeout' });
 ```
 */
export function dispatchGotNoAnswer(result: ProgramResult): boolean {
  if (result.status === 0)
    return false;
  /**
   Error text of the failed call, trimmed and lower-cased.
   */
  const text = result.stderr
    .trim()
    .toLowerCase();
  if (text === '')
    return false;
  return !dispatchRefusalWords.some(function isRefusal(words) {
    return text.includes(words);
  });
}

/**
 Address of a found run, from the API answer or the repository name.

 @param run - found run

 @param repo - `owner/name` of the repository

 @returns the run's address

 @example
 ```ts
 runAddressOf({ run: { runId: '42', headSha: 'a', createdAt: '2026-11-01T10:00:00Z' }, repo: 'o/r' });
 ```
 */
export function runAddressOf({
  run,
  repo,
}: {
  readonly run: DispatchedRun;
  readonly repo: string;
}): string {
  /**
   Address the API gave for the run, when it gave one.
   */
  const given = run.htmlUrl;
  if ((given === undefined) || (given === ''))
    return `https://github.com/${repo}/actions/runs/${run.runId}`;
  return given;
}

/**
 Read the release workflow runs on the dispatched branch before the dispatch, so a run listed afterwards counts only
 when this listing did not hold it.

 @param options - validated dispatch options

 @param branch - branch the workflow is dispatched on

 @param run - runs a program call

 @returns the run identifiers this listing held, or a miss saying why the listing could not be read

 @example
 ```ts
 await readRunsBeforeDispatch({ options, branch: 'main', run });
 ```
 */
export async function readRunsBeforeDispatch({
  options,
  branch,
  run,
}: {
  readonly options: DispatchOptions;
  readonly branch: string;
  readonly run: DispatchProgramRunner;
}): Promise<Lookup<ReadonlySet<string>>> {
  /**
   The listing answer of the release workflow's manually started runs, with its headers when GitHub sent them.
   */
  const listing = await run({
    program: ghProgram,
    args: [
      ...buildDispatchedRunListArguments({
        workflow: releaseWorkflow,
        branch,
        limit: defaultRunListLimit,
        ...(options.repo === undefined ? {} : { repo: options.repo }),
      }),
      '--include',
    ],
    cwd: options.root,
  });
  if (listing.status !== 0)
    return missingValue(failureReason(listing));
  /**
   What GitHub answered.
   */
  const answer = parseIncludedAnswer(listing.stdout);
  /**
   The headed answer, when GitHub sent headers.
   */
  const headed = answer.found ? answer.value : undefined;
  /**
   The listing text, which is the body of a headed answer or the plain output of a stand-in.
   */
  const body = headed === undefined ? listing.stdout : headed.body;
  /**
   The runs the listing holds.
   */
  const runs = parseDispatchedRuns(body);
  if (!runs.found)
    return runs;
  /**
   The listed runs.
   */
  const { runs: listed } = runs.value;
  /**
   Their identifiers.
   */
  const runIds = listed.map(function idOf(runFound) {
    return runFound.runId;
  });
  return foundValue(new Set(runIds));
}

/**
 Look for the release run that a dispatch may have started on the dispatched branch, asking again with growing pauses
 within the named bound until a run the earlier listing did not hold is listed.

 @param options - validated dispatch options

 @param branch - branch the workflow was dispatched on

 @param run - runs a program call

 @param sleep - waits the given milliseconds

 @param print - prints one line

 @param before - run identifiers the listing held before the dispatch, or why that listing could not be read

 @returns the newest new listed run, or a miss that says why none was listed

 @example
 ```ts
 await findRunAfterDispatch({ options, branch: 'main', run, sleep, print: console.log, before });
 ```
 */
export async function findRunAfterDispatch({
  options,
  branch,
  run,
  sleep,
  print,
  before,
}: {
  readonly options: DispatchOptions;
  readonly branch: string;
  readonly run: DispatchProgramRunner;
  readonly sleep: (milliseconds: number) => Promise<void>;
  readonly print: (line: string) => void;
  readonly before: Lookup<ReadonlySet<string>>;
}): Promise<Lookup<DispatchedRun>> {
  if (!before.found)
    return missingValue(`The run cannot be told: the listing before the dispatch could not be read (${before.reason}).`);
  /**
   Run identifiers the listing before the dispatch held.
   */
  const knownRunIds = before.value;
  /**
   Runs the release workflow's `gh api` reads with their no-answer retry.
   */
  const ask = askGithubWithinItsRateLimit({
    run,
    sleep,
    print,
  });
  try {
    return await retryWithGrowingWaits({
      operation: async function look() {
        /**
         The listing answer of the release workflow's manually started runs.
         */
        const listing = await ask({
          program: ghProgram,
          args: buildDispatchedRunListArguments({
            workflow: releaseWorkflow,
            branch,
            limit: defaultRunListLimit,
            ...(options.repo === undefined ? {} : { repo: options.repo }),
          }),
          cwd: options.root,
        });
        if (listing.status !== 0)
          return missingValue(failureReason(listing));
        /**
         The newest new run the listing holds, when it holds one.
         */
        const newest = newestFreshDispatchedRun({
          listing: listing.stdout,
          knownRunIds,
        });
        if (newest.found)
          return newest;
        throw new NoDispatchedRunYetError(newest.reason);
      },
      firstWaitMilliseconds: dispatchedRunLookupFirstPauseSeconds * millisecondsPerSecond,
      maximumTotalWaitMilliseconds: dispatchedRunLookupBoundSeconds * millisecondsPerSecond,
      waitImpl: sleep,
    });
  }
  catch (error) {
    if (error instanceof NoDispatchedRunYetError)
      return missingValue(error.reason);
    throw error;
  }
}
