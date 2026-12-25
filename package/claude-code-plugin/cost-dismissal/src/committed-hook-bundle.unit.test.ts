/**
 Starts the committed bundle of cost-dismissal, which is turned off.

 The manifest registers no hook event, so no event is one the plugin acts on.
 A session that loaded the plugin before it was turned off keeps starting the same file at `PreToolUse`,
 `PostToolUse` and `Stop` until it loads its plugins again (`src/index.ts`), which is how these tests start it:
 the run must answer nothing, keep nothing, and cost no more than starting Node.

 @module
 */

import {
  commonEventFields,
  type HookFixture,
  makeHookFixture,
  runHookCommand,
  expectAnswerWithinTimesOfDoingNothing,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readdir,
  writeFile,
} from 'node:fs/promises';
import { resolve, } from 'node:path';

/**
 Folder of the plugin under test.
 */
const PLUGIN_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 The file the manifest ran before the plugin was turned off, named for `sh -c`.
 */
const COMMAND_OF_A_SESSION_THAT_LOADED_IT = '"$CLAUDE_PLUGIN_ROOT"/bundle/node/index.mjs';

/**
 Most this bundle's fastest run may take, as a multiple of a Node hook that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average near 90 on 30 threads): 0.79 to 1.19
 over twelve runs of five turns each:
 eight of this file alone, three beside the other seven plugins' files and one through the eight Pants tasks at once.
 */
const MOST_TIMES_DOING_NOTHING = 2;

/**
 A stand-in Stop event whose transcript holds a reply that dismisses a cost, which the handler would have recorded.

 @param fixture - fixture whose work folder takes the transcript

 @returns the event

 @example
 ```ts
 await stopAfterACostDismissal(fixture,);
 ```
 */
async function stopAfterACostDismissal(fixture: HookFixture,) {
  /**
   Fields every hook input carries.
   */
  const common = commonEventFields(fixture,);
  await writeFile(
    common.transcript_path,
    `${
      JSON.stringify({
        type: 'assistant',
        message: {
          role: 'assistant',
          content: [{
            type: 'text',
            text: 'Running the whole suite is too expensive, so I will skip it.',
          },],
        },
      },)
    }\n`,
  );
  return {
    ...common,
    hook_event_name: 'Stop',
    stop_hook_active: false,
    last_assistant_message: 'Running the whole suite is too expensive, so I will skip it.',
  } as const;
}

await describe({
  name: 'committed cost-dismissal bundle',
  concurrency: 1,
  children: [
    it({
      name: 'ends successfully, answering nothing and keeping nothing, while the plugin is off',
      fn: async function testSilent(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runHookCommand({
          fixture,
          command: COMMAND_OF_A_SESSION_THAT_LOADED_IT,
          event: await stopAfterACostDismissal(fixture,),
          extraEnvironment: { CLAUDE_PLUGIN_ROOT: PLUGIN_ROOT, },
        },);
        expect(run.errorText,).toBe('',);
        expect(run.exitCode,).toBe(0,);
        expect(run.answerText,).toBe('',);
        expect(await readdir(
          fixture.home,
          { recursive: true, },
        ),).toStrictEqual([],);
      },
    },),
    it({
      name: `ends within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        const event = await stopAfterACostDismissal(fixture,);
        await expectAnswerWithinTimesOfDoingNothing({
          fixture,
          event,
          timeHook: async function timeHook() {
            return await runHookCommand({
              fixture,
              command: COMMAND_OF_A_SESSION_THAT_LOADED_IT,
              event,
              extraEnvironment: { CLAUDE_PLUGIN_ROOT: PLUGIN_ROOT, },
            },);
          },
          mostTimes: MOST_TIMES_DOING_NOTHING,
        },);
      },
    },),
  ],
},);
