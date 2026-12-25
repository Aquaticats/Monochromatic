/**
 Starts the committed bundle of prompt-time the way its manifest does, and reads its answer.

 The plugin registers only `UserPromptSubmit` and answers every one, so it has no event that it leaves alone:
 what these tests hold it to leave alone is the prompt, which it must never block or replace.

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
 Time zone the hook runs in: its offset is no whole number of hours, so a clock read in another zone shows.
 */
const USER_TIME_ZONE = 'Asia/Kathmandu';

/**
 Most this hook's fastest answer may take, as a multiple of a Node hook that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average near 90 on 30 threads): 1.05 to 2.02
 over twelve runs of five turns each:
 eight of this file alone, three beside the other seven plugins' files and one through the eight Pants tasks at once.
 */
const MOST_TIMES_DOING_NOTHING = 3.5;

/**
 A stand-in UserPromptSubmit event.

 @param fixture - fixture whose work folder the event names

 @returns the event

 @example
 ```ts
 promptSubmitted(fixture,);
 ```
 */
function promptSubmitted(fixture: HookFixture,) {
  return {
    ...commonEventFields(fixture,),
    hook_event_name: 'UserPromptSubmit',
    prompt: 'Say hello.',
  } as const;
}

/**
 What a clock in the user's zone shows now, as the hook writes it.

 @returns the time tag

 @example
 ```ts
 timeTagNow(); // '<time>20:48</time>'
 ```
 */
function timeTagNow(): string {
  /**
   Hours and minutes of the 24-hour clock in the user's zone.
   */
  const clock = new Intl.DateTimeFormat(
    'en-GB',
    {
      timeZone: USER_TIME_ZONE,
      hour: '2-digit',
      minute: '2-digit',
      hourCycle: 'h23',
    },
  )
    .format(new Date(),);
  return `<time>${clock}</time>`;
}

await describe({
  name: 'committed prompt-time bundle',
  concurrency: 1,
  children: [
    it({
      name: 'adds the time on the user\'s clock to a submitted prompt, and nothing that would block it',
      fn: async function testTime(): Promise<void> {
        await using fixture = await makeHookFixture();
        /**
         Clock before the hook ran; the answer may carry this minute or the one after the run.
         */
        const before = timeTagNow();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: promptSubmitted(fixture,),
          extraEnvironment: { TZ: USER_TIME_ZONE, },
        },);
        const answer = answerOf(run,);
        expect(Object.keys(answer,),).toStrictEqual(['hookSpecificOutput',],);
        expect(Object.keys(answer.hookSpecificOutput ?? {},),).toStrictEqual([
          'hookEventName',
          'additionalContext',
        ],);
        expect(answer.hookSpecificOutput?.hookEventName,).toBe('UserPromptSubmit',);
        expect([
          before,
          timeTagNow(),
        ],).toContain(answer.hookSpecificOutput?.additionalContext,);
      },
    },),
    it({
      name: `answers within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        const event = promptSubmitted(fixture,);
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
