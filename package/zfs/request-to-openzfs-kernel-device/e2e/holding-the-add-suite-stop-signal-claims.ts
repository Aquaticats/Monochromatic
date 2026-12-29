// Holding the claim that SIGINT and SIGTERM destroy each remembered machine once and end the suite by that signal.
//
// What:  ends a waiting child that remembers two machines in a suite's list with each signal, and reads the
//        stand-in `mvm`'s calls, the machines left, and the signal that ended the child.
// Why a stand-in: a real rented machine bills and takes minutes; no claim about real `mvm` rests on this file.

import {
  mkdir,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  runStoppedChild,
} from './fixture.the-waiting-suite-child-of-the-stop-claims.ts';
import {
  hold,
} from './the-claims-a-check-holds.ts';

//region Claims

/**
 How many destroy calls in the stand-in's calls equal one expected call.

 @param calls - every call the stand-in answered

 @param expected - the one destroy call expected

 @returns the count
 */
function destroyCallCount({
  calls,
  expected,
}: {
  readonly calls: readonly string[];
  readonly expected: string;
},): number {
  return calls.filter(function isIt(call: string,): boolean {
    return call === expected;
  },)
    .length;
}

/**
 Hold the claim that each ending signal destroys each remembered machine once and ends the child by that signal.

 @param folder - the check's own home folder, under which the stand-in worlds work

 @example
 ```ts
 await holdTheAddSuiteStopSignalClaims({ folder });
 ```
 */
export async function holdTheAddSuiteStopSignalClaims({
  folder,
}: {
  readonly folder: string;
},): Promise<void> {
  for (const signal of [
    'SIGTERM',
    'SIGINT',
  ] as const) {
    /**
     The stand-in world of this signal's run.
     */
    const world = join(
      folder,
      `stop-${signal.toLowerCase()}`,
    );
    // oxlint-disable-next-line no-await-in-loop -- one signal's world at a time
    await mkdir(
      world,
      { recursive: true, },
    );
    /**
     What this signal's world answered.
     */
    // oxlint-disable-next-line no-await-in-loop -- one signal's world at a time
    const answer = await runStoppedChild({
      world,
      signal,
    },);
    hold({
      claim: `${signal} ends each remembered machine once, leaves none, and the suite ends by ${signal}`,
      holds: (destroyCallCount({
        calls: answer.calls,
        expected: '--backend gcloud destroy stop-gcloud',
      },) === 1)
        && (destroyCallCount({
          calls: answer.calls,
          expected: '--backend beam destroy stop-beam',
        },) === 1)
        && (answer.machines
          .length
          === 0)
        && (answer.endedBy === signal),
    },);
    hold({
      claim: `${signal} ends the process by ${signal} only after every destroy has ended`,
      holds: (answer.endedBy === signal)
        && (answer.destroyFinished
          .length
          === 2),
    },);
    hold({
      claim: `${signal}: a main flow whose command the stop killed creates no machine`,
      holds: !answer.calls
        .some(function isCreate(call: string,): boolean {
          return call.includes('create',) && call.includes('after-stop',);
        },),
    },);
  }
}

//endregion Claims
