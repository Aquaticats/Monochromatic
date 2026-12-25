/**
 Starts the committed bundle of correction-reminder the way its manifest does, and reads its answer.

 @module
 */

import {
  answerOf,
  commonEventFields,
  type HookFixture,
  makeHookFixture,
  runAsTheManifestDoes,
  expectAnswerWithinTimesOfDoingNothing,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { resolve, } from 'node:path';

/**
 Folder of the plugin under test.
 */
const PLUGIN_ROOT = resolve(
  import.meta.dirname,
  '..',
);

/**
 Most this hook's fastest answer may take, as a multiple of a Node hook that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average near 90 on 30 threads): 1.03 to 1.60
 over twelve runs of five turns each:
 eight of this file alone, three beside the other seven plugins' files and one through the eight Pants tasks at once.
 */
const MOST_TIMES_DOING_NOTHING = 2.5;

/**
 A stand-in UserPromptSubmit event.

 @param fixture - fixture whose work folder the event names

 @param prompt - what the user typed

 @returns the event

 @example
 ```ts
 promptSubmitted({ fixture, prompt: 'hello', });
 ```
 */
function promptSubmitted(
  {
    fixture,
    prompt,
  }: {
    readonly fixture: HookFixture;
    readonly prompt: string;
  },
) {
  return {
    ...commonEventFields(fixture,),
    hook_event_name: 'UserPromptSubmit',
    prompt,
  } as const;
}

await describe({
  name: 'committed correction-reminder bundle',
  concurrency: 1,
  children: [
    it({
      name: 'adds the re-check reminder to a prompt that corrects the last answer',
      fn: async function testCorrection(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: promptSubmitted({
            fixture,
            prompt: 'No, that’s wrong: the test never ran.',
          },),
        },);
        const answer = answerOf(run,);
        expect(answer.hookSpecificOutput?.hookEventName,).toBe('UserPromptSubmit',);
        expect(answer.hookSpecificOutput?.additionalContext,).toContain('<correction-detected>',);
      },
    },),
    it({
      name: 'adds nothing to a prompt that corrects nothing',
      fn: async function testNoCorrection(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: promptSubmitted({
            fixture,
            prompt: 'What is the status of the build?',
          },),
        },);
        expect(answerOf(run,),).toStrictEqual({
          hookSpecificOutput: {
            hookEventName: 'UserPromptSubmit',
            additionalContext: '',
          },
        },);
      },
    },),
    it({
      name: `answers within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        const event = promptSubmitted({
          fixture,
          prompt: 'No, that’s wrong: the test never ran.',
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
