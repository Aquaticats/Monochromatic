/**
 How fast a hook answers, against a Node hook that does nothing, timed in turns with it.

 A hook waits in front of the call it judges, so its answer time is part of every such call.
 A fixed number of milliseconds would follow the host and its load; the control follows them too.

 @module
 */

import type { HookInput, } from '@monochromatic-dev/claude-code-plugin-hook-type/ts';
import {
  expectWithinTimesOfControl,
  type TimeAgainstControl,
} from '@monochromatic-dev/test-harness-core/ts';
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
 Thrown when a timed run failed, which would make its time mean nothing.
 */
export class TimedHookFailedError extends Error {
  /**
   Builds the error naming which side failed, its status and what it wrote.

   @param side - which run failed

   @param run - the failed run
   */
  constructor(
    {
      side,
      run,
    }: {
      readonly side: string;
      readonly run: ReadonlyDeep<HookRun>;
    },
  ) {
    super(`a timed run of ${side} failed with status ${String(run.exitCode,)}: ${run.errorText}`,);
    this.name = 'TimedHookFailedError';
  }
}

/**
 The milliseconds of a run that ended well.

 @param side - which run it is, for the message

 @param run - finished run

 @returns its time

 @throws {@link TimedHookFailedError} when it ended with a failure status

 @example
 ```ts
 millisecondsOfAGoodRun({ side: 'the hook', run, });
 ```
 */
function millisecondsOfAGoodRun(
  {
    side,
    run,
  }: {
    readonly side: string;
    readonly run: ReadonlyDeep<HookRun>;
  },
): number {
  if (run.exitCode !== 0) {
    throw new TimedHookFailedError({
      side,
      run,
    },);
  }
  return run.elapsedMs;
}

/**
 Times a hook in turns with a Node hook that does nothing, started the same way,
 and fails when the hook's fastest answer takes more than the bound's multiple of the control's.
 Which of the two goes first alternates.

 @param fixture - folders and environment of the control

 @param event - hook input the control is given

 @param timeHook - runs the hook under test once, in whatever fresh state it needs, and answers its run

 @param mostTimes - most the hook may take, as a multiple of the control;
 cite beside the value the ratios measured on unchanged code, and when

 @param onTerminal - whether the control runs on a pseudo-terminal, as the hook under test then does

 @param environmentOfControl - variables the hook under test is also given, so both sides start alike

 @param rounds - counted turns of each side before the first verdict, more for a hook whose turns vary much

 @returns what was measured, when the bound holds

 @throws TimeAgainstControlError when the hook stays over the bound

 @throws {@link TimedHookFailedError} when either side ends with a failure status

 @example
 ```ts
 await expectAnswerWithinTimesOfDoingNothing({ fixture, event, timeHook, mostTimes: 3, });
 ```
 */
export async function expectAnswerWithinTimesOfDoingNothing(
  {
    fixture,
    event,
    timeHook,
    mostTimes,
    onTerminal = false,
    environmentOfControl = {},
    rounds,
  }: {
    readonly fixture: ReadonlyDeep<HookFixture>;
    readonly event: ReadonlyDeep<HookInput>;
    readonly timeHook: () => Promise<HookRun>;
    readonly mostTimes: number;
    readonly onTerminal?: boolean;
    readonly environmentOfControl?: Readonly<Record<string, string>>;
    readonly rounds?: number;
  },
): Promise<TimeAgainstControl> {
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
  return await expectWithinTimesOfControl({
    what: 'the hook answering',
    mostTimes,
    ...(rounds === undefined ? {} : { rounds, }),
    subject: async function answerOnce(): Promise<number> {
      return millisecondsOfAGoodRun({
        side: 'the hook',
        run: await timeHook(),
      },);
    },
    control: async function doNothingOnce(): Promise<number> {
      return millisecondsOfAGoodRun({
        side: 'the control',
        run: await start({
          fixture,
          command: '"$HOOK_THAT_DOES_NOTHING"',
          event,
          extraEnvironment: {
            ...environmentOfControl,
            HOOK_THAT_DOES_NOTHING: controlPath,
          },
        },),
      },);
    },
  },);
}
