/**
 Starts the committed bundle of terminal-title the way its manifest does, on a throwaway terminal and without one.

 @module
 */

import {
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
 Start of the sequence that sets a terminal's title: escape, `]0;`.
 */
const TITLE_START = '\u001B]0;';

/**
 Byte that ends the sequence.
 */
const TITLE_END = '\u0007';

/**
 Most this hook's fastest run may take, as a multiple of a Node hook that does nothing, timed in turns with it.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average near 90 on 30 threads): 1.13 to 1.58
 over twelve runs of five turns each:
 eight of this file alone, three beside the other seven plugins' files and one through the eight Pants tasks at once.
 */
const MOST_TIMES_DOING_NOTHING = 2.5;

/**
 A stand-in Stop event.

 @param fixture - fixture whose work folder the event names

 @returns the event

 @example
 ```ts
 stopped(fixture,);
 ```
 */
function stopped(fixture: HookFixture,) {
  return {
    ...commonEventFields(fixture,),
    hook_event_name: 'Stop',
    stop_hook_active: false,
  } as const;
}

await describe({
  name: 'committed terminal-title bundle',
  concurrency: 1,
  children: [
    it({
      name: 'sets the title of its terminal and writes nothing where Claude Code reads an answer',
      fn: async function testSetsTitle(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: stopped(fixture,),
          onTerminal: true,
        },);
        expect(run.exitCode,).toBe(0,);
        expect(run.answerText,).toBe('',);
        expect(run.terminalText.startsWith(TITLE_START,),).toBe(true,);
        expect(run.terminalText.endsWith(TITLE_END,),).toBe(true,);
        expect(run.terminalText,).toContain('Stopped agent',);
      },
    },),
    it({
      name: 'keeps a prompt that carries its own title sequence inside one title',
      fn: async function testHostilePrompt(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: {
            ...commonEventFields(fixture,),
            hook_event_name: 'UserPromptSubmit',
            prompt: `before${TITLE_END}${TITLE_START}taken over${TITLE_END}\nafter`,
          },
          onTerminal: true,
        },);
        expect(run.terminalText.split(TITLE_START,),).toHaveLength(2,);
        expect(run.terminalText.split(TITLE_END,),).toHaveLength(2,);
        expect(run.terminalText.includes('\n',),).toBe(false,);
        expect(run.terminalText,).toContain('Received prompt',);
      },
    },),
    it({
      name: 'ends quietly in a session with no terminal',
      fn: async function testNoTerminal(): Promise<void> {
        await using fixture = await makeHookFixture();
        const run = await runAsTheManifestDoes({
          fixture,
          pluginRoot: PLUGIN_ROOT,
          event: stopped(fixture,),
        },);
        expect(run.exitCode,).toBe(0,);
        expect(run.answerText,).toBe('',);
      },
    },),
    it({
      name: `sets a title within ${String(MOST_TIMES_DOING_NOTHING,)} times a Node hook that does nothing`,
      fn: async function testHowFast(): Promise<void> {
        await using fixture = await makeHookFixture();
        const event = stopped(fixture,);
        await expectAnswerWithinTimesOfDoingNothing({
          fixture,
          event,
          onTerminal: true,
          timeHook: async function timeHook() {
            return await runAsTheManifestDoes({
              fixture,
              pluginRoot: PLUGIN_ROOT,
              event,
              onTerminal: true,
            },);
          },
          mostTimes: MOST_TIMES_DOING_NOTHING,
        },);
      },
    },),
  ],
},);
