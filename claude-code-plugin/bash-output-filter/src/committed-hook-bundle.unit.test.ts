/**
 Starts the committed bundle of bash-output-filter the way its manifest does.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  answerOf,
  commonEventFields,
  type HookFixture,
  makeHookFixture,
  runAsTheManifestDoes,
  expectAnswerWithinTimesOfDoingNothing,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import { resolve, } from 'node:path';

/**
 Folder of the plugin under test.
 */
const PLUGIN_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 The one-second foreground timeout the plugin's manifest says it applies.
 */
const ONE_SECOND_MS = 1_000;

/**
 Most this hook's fastest answer may take, as a multiple of a Node hook that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average near 90 on 30 threads): 1.23 to 1.90
 over twelve runs of five turns each:
 eight of this file alone, three beside the other seven plugins' files and one through the eight Pants tasks at once.
 */
const MOST_TIMES_DOING_NOTHING = 3;

/**
 A stand-in PreToolUse event of a Bash call.

 @param fixture - fixture whose work folder the event names

 @param command - command the call would run

 @param inBackground - whether the call asks to run in the background

 @returns the event

 @example
 ```ts
 bashCall({ fixture, command: 'ls', });
 ```
 */
function bashCall(
  {
    fixture,
    command,
    inBackground = false,
  }: {
    readonly fixture: HookFixture;
    readonly command: string;
    readonly inBackground?: boolean;
  },
) {
  return {
    ...commonEventFields(fixture,),
    hook_event_name: 'PreToolUse',
    tool_name: 'Bash',
    tool_input: {
      command,
      run_in_background: inBackground,
    },
    tool_use_id: 'toolu_fixture',
  } as const;
}

await describe({
  name: 'committed bash-output-filter bundle',
  concurrency: 1,
  children: [
    it({
      name: 'gives a command a one-second timeout and leaves its text alone',
      fn: async function testTimeout(): Promise<void> {
        await using fixture = await makeHookFixture();
        const command = String.raw`printf 'same\nsame\nsame\nsame\n'`;
        const answer = answerOf(await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: bashCall({
            fixture,
            command,
          },),
        },),);
        expect(answer.hookSpecificOutput?.updatedInput?.command,).toBe(command,);
        expect(answer.hookSpecificOutput?.updatedInput?.timeout,).toBe(ONE_SECOND_MS,);
      },
    },),
    it({
      name: 'filters the output of a command that ended',
      fn: async function testFilters(): Promise<void> {
        await using fixture = await makeHookFixture();
        const result = {
          stdout: 'same\nsame\nsame\nsame\n',
          stderr: '',
          interrupted: false,
          isImage: false,
        } as const;
        const answer = answerOf(await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: {
            ...bashCall({
              fixture,
              command: 'printf x',
            },),
            hook_event_name: 'PostToolUse',
            tool_response: result,
          },
        },),);
        expect(answer.hookSpecificOutput?.updatedToolOutput,).toStrictEqual({
          ...result,
          stdout: 'same (x4 repeated lines)\n',
        },);
      },
    },),
    it({
      name: 'leaves a background call of a binary tool as it was',
      fn: async function testLeavesAlone(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: bashCall({
            fixture,
            command: 'xxd picture.png',
            inBackground: true,
          },),
        },);
        expect(answerOf(run,),).toStrictEqual({},);
      },
    },),
    it({
      name: 'warns at a session start only when background tasks are off',
      fn: async function testWarns(): Promise<void> {
        await using fixture = await makeHookFixture();
        const event = {
          ...commonEventFields(fixture,),
          hook_event_name: 'SessionStart',
          source: 'startup',
        } as const;
        const healthy = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event,
        },);
        expect(answerOf(healthy,),).toStrictEqual({},);
        const disabled = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event,
          extraEnvironment: { CLAUDE_CODE_DISABLE_BACKGROUND_TASKS: '1', },
        },);
        expect(answerOf(disabled,).systemMessage,).toContain('background tasks are disabled',);
      },
    },),
    it({
      name: `answers within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        const event = bashCall({
          fixture,
          command: 'ls -la',
        },);
        await expectAnswerWithinTimesOfDoingNothing({
          fixture,
          event,
          timeHook: async function timeHook() {
            return await runAsTheManifestDoes({
              fixture,
              pluginRoot: PLUGIN_ROOT,
              event,
            },);
          },
          mostTimes: MOST_TIMES_DOING_NOTHING,
        },);
      },
    },),
  ],
},);
