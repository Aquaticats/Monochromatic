/**
 How fast a hook answers, against a Node hook that does nothing, timed in the same round.

 A hook waits in front of the call it judges, so its answer time is part of every such call.
 A fixed number of milliseconds would follow the host and its load; the control follows them too.

 @module
 */

import type { HookInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ReadonlyDeep, } from 'type-fest';
import {
  type HookFixture,
  writeFixtureProgram,
} from './hook-fixture-with-its-own-home.ts';
import {
  type HookRun,
  runHookCommand,
  runHookCommandOnTerminal,
} from './hook-process-run.ts';

/**
 Module logger, so every run prints the ratio it measured.
 */
const loggerForTimes = tagged({ tag: 'committed-hook-time', },);

/**
 Times each side runs; the fastest of each is compared, which a busy moment of the host moves least.
 */
const TIMING_ROUNDS = 5;

/**
 A Node hook that reads its event and answers an empty object: the floor any hook written for Node pays.
 */
const DOING_NOTHING_HOOK = [
  '#!/usr/bin/env node',
  'process.stdin.on(\'data\', () => {});',
  'process.stdin.on(\'end\', () => { process.stdout.write(\'{}\'); });',
  '',
]
  .join('\n',);

/**
 The fastest answer of a hook and of the hook that does nothing, taken in turns.
 */
export type TimeAgainstDoingNothing = {
  readonly hookMs: number;
  readonly doingNothingMs: number;

  /**
   Time of the hook divided by time of the hook that does nothing.
   */
  readonly ratio: number;
};

/**
 Times a hook in turns with a Node hook that does nothing, started the same way.

 @param fixture - folders and environment of the control

 @param event - hook input the control is given

 @param timeHook - runs the hook under test once, in whatever fresh state it needs, and answers its run

 @param onTerminal - whether the control runs on a pseudo-terminal, as the hook under test then does

 @returns the fastest of each side and their ratio

 @throws Error when either side ends with a failure status, which would make its time mean nothing

 @example
 ```ts
 const time = await timeAgainstDoingNothing({ fixture, event, timeHook, });
 ```
 */
export async function timeAgainstDoingNothing(
  {
    fixture,
    event,
    timeHook,
    onTerminal = false,
  }: {
    readonly fixture: ReadonlyDeep<HookFixture>;
    readonly event: ReadonlyDeep<HookInput>;
    readonly timeHook: () => Promise<HookRun>;
    readonly onTerminal?: boolean;
  },
): Promise<TimeAgainstDoingNothing> {
  /**
   The control hook's file, started through a variable so no path is spliced into the command.
   */
  const controlPath = await writeFixtureProgram({
    fixture,
    name: 'hook-that-does-nothing.mjs',
    source: DOING_NOTHING_HOOK,
  },);
  /**
   How the control is started.
   */
  const start = onTerminal ? runHookCommandOnTerminal : runHookCommand;
  /**
   Times of the hook under test.
   */
  const hookTimes: number[] = [];
  /**
   Times of the control.
   */
  const controlTimes: number[] = [];
  for (let round = 0; round < TIMING_ROUNDS; round += 1) {
    /* oxlint-disable no-await-in-loop -- the two sides take turns, one process at a time, so that their times compare */
    /**
     The control's turn.
     */
    const control = await start({
      fixture,
      command: '"$HOOK_THAT_DOES_NOTHING"',
      event,
      extraEnvironment: { HOOK_THAT_DOES_NOTHING: controlPath, },
    },);
    /**
     The hook's turn.
     */
    const hook = await timeHook();
    /* oxlint-enable no-await-in-loop */
    if ((control.exitCode !== 0) || (hook.exitCode !== 0)) {
      throw new Error(
        `a timed run failed: control ${String(control.exitCode,)} ${control.errorText}, hook ${
          String(hook.exitCode,)
        } ${hook.errorText}`,
      );
    }
    controlTimes.push(control.elapsedMs,);
    hookTimes.push(hook.elapsedMs,);
  }
  /**
   Fastest run of the hook.
   */
  const hookMs = Math.min(...hookTimes,);
  /**
   Fastest run of the control.
   */
  const doingNothingMs = Math.min(...controlTimes,);
  /**
   How many times the control's time the hook took.
   */
  const ratio = hookMs / doingNothingMs;
  loggerForTimes.info(
    `hook answered in ${hookMs.toFixed(1,)} ms, a hook that does nothing in ${doingNothingMs.toFixed(1,)} ms, ratio ${
      ratio.toFixed(2,)
    }`,
  );
  return {
    hookMs,
    doingNothingMs,
    ratio,
  };
}
