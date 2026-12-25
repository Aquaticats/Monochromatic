/**
 Makes every stand-in of this package slow on purpose, to find the tests whose
 outcome the speed of the computer can decide without loading the computer.

 Set `MVM_STAND_IN_PAUSE_MS` for a run of one test file and every stand-in waits
 that long before it answers a call: each stand-in program once per start, each
 stand-in of a provider's API once per request.

 ```sh
 MVM_STAND_IN_PAUSE_MS=2000 node package/mvm/cli/src/backend/gcloud/gcloud-round-3.unit.test.ts
 ```

 A test must pass with any value. Unset, which is every normal run, nothing
 waits.

 A stand-in a test writes out itself, rather than through the CLI harness, is
 not slowed by this.

 @module
 */

import { setTimeout as delay, } from 'node:timers/promises';

/**
 Variable naming the milliseconds each stand-in waits before it answers.
 */
export const STAND_IN_PAUSE_ENV = 'MVM_STAND_IN_PAUSE_MS';

/**
 Waits as long as the variable asks, and not at all when it is unset.

 @example
 ```ts
 await pauseStandIn();
 ```
 */
export async function pauseStandIn(): Promise<void> {
  /**
   Milliseconds asked for; unset and unreadable values both ask for none.
   */
  const milliseconds = Number(process.env[STAND_IN_PAUSE_ENV] ?? '',);
  if (milliseconds > 0)
    await delay(milliseconds,);
}

/**
 The variable, for a child process whose environment a harness builds from
 nothing, so its stand-ins are slowed like those that inherit this process's.

 @returns the variable when this process has it, else no variable

 @example
 ```ts
 const env = { PATH: bin, ...standInPauseEnvironment(), };
 ```
 */
export function standInPauseEnvironment(): Readonly<Record<string, string>> {
  /**
   Value of this process's variable.
   */
  const value = process.env[STAND_IN_PAUSE_ENV];
  return value === undefined ? {} : { [STAND_IN_PAUSE_ENV]: value, };
}

/**
 The same wait as text, for a stand-in whose body is written out as a program:
 it blocks, so it runs before anything the body does, and it parses in a
 CommonJS and in an ES module body.
 */
export const STAND_IN_PAUSE_PRELUDE: string = [
  `{ const pause = Number(process.env.${STAND_IN_PAUSE_ENV} ?? '');`,
  '  if (pause > 0) { Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, pause); } }',
].join('\n',);
