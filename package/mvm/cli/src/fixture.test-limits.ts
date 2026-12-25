/**
 The limits this package's tests share, so that no test writes a number of its
 own and none can be decided by how fast the computer is.

 A test waits for an event: a file, a recorded call, an exit. The limits here
 only end a wait whose event never comes, so they are far longer than any case
 takes even when every stand-in is made slow (see
 `fixture.stand-in-pause.ts`): the slowest cases took some minutes that way.

 The unit test runner also ends a whole file that runs long, sooner than
 {@link HANG_LIMIT_MS} (`run-one-test-file-under-a-limit.ts` in
 `package/monorepo-task/core-exec`), which names how to lengthen that for a run
 made slow on purpose.

 @module
 */

import { it as harnessIt, } from '@monochromatic-dev/test-harness-core/ts';

/**
 Longest one wait inside a case may go on before the case gives up and says what
 never came.
 */
export const LAST_RESORT_MS = 300_000;

/**
 Longest one case that starts processes may take. Twice {@link LAST_RESORT_MS},
 so a wait that gives up reports before its case is ended.
 */
export const HANG_LIMIT_MS: number = LAST_RESORT_MS * 2;

/**
 Longest a process ended with the one it belongs to may take to disappear: far
 above the one look of the supervisor that ends it, and still short enough for a
 broken case to report.
 */
export const PLUGIN_END_MS = 10_000;

/**
 `--quota-wait-seconds` of a case in which the wait for room must never be what
 decides: the create is accepted, or ends for another reason, long before.
 */
export const UNDECIDING_QUOTA_WAIT_SECONDS: string = String(HANG_LIMIT_MS,);

/**
 The harness's `it` with {@link HANG_LIMIT_MS} as its limit, for the files whose
 cases start processes.

 @param options - as for the harness's `it`, without a limit

 @returns the harness's test descriptor

 @example
 ```ts
 it({ name: 'lists the machines', fn: async () => { await runCli({ args: ['list'], sandbox, }); }, },);
 ```
 */
export function it(options: Parameters<typeof harnessIt>[0],): ReturnType<typeof harnessIt> {
  return harnessIt({
    timeout: HANG_LIMIT_MS,
    ...options,
  },);
}

/**
 Longest bound {@link boundLongEnough} tries.
 */
const LONGEST_TRIED_BOUND_MS = LAST_RESORT_MS / 4;

/**
 Runs a case that wants one of the program's own deadlines to run out, but only
 after something else has happened under it, such as a second try.

 No one bound is both short and long enough for every computer, so the case is
 run again under twice the bound until that something happened. At ordinary
 speed the first run is the only one.

 @param firstBoundMs - bound of the first run

 @param reached - one whole run under the bound, answering whether what the case
 needs happened before the bound ran out; it judges the rest only then

 @throws Error when it never happened under any bound up to the longest, which a
 program that never does it brings about

 @example
 ```ts
 await boundLongEnough({ firstBoundMs: 2_000, reached: async (boundMs,) => (await triesUnder(boundMs,)) >= 2, },);
 ```
 */
export async function boundLongEnough({
  firstBoundMs,
  reached,
}: {
  readonly firstBoundMs: number;
  readonly reached: (boundMs: number,) => Promise<boolean>;
},): Promise<void> {
  for (let boundMs = firstBoundMs; boundMs <= LONGEST_TRIED_BOUND_MS; boundMs *= 2) {
    // oxlint-disable-next-line no-await-in-loop -- a longer bound is tried only after the shorter one was too short
    if (await reached(boundMs,))
      return;
  }
  throw new Error(`what the case needs never happened under a bound of up to ${String(LONGEST_TRIED_BOUND_MS,)}ms`,);
}
