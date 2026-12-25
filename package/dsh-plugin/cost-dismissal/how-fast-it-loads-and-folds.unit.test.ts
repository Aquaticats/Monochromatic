/**
 What the plugin takes of the processor to load and fold thinking, against Node loading a module that does nothing.

 The host loads the plugin once and folds every assistant message of a session into its projection as it arrives,
 so both are measured in one run of a Node of its own: the load, then a few long messages.
 What it writes to the shadow log at a tool call is disk work, which no test here times.

 Processor time is compared and not time on the clock, which a busy computer stretches unevenly.
 It holds no time the plugin would spend waiting.

 @module
 */

import {
  describe,
  expectWithinTimesOfControl,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { timeAProgramRun, } from '@monochromatic-dev/test-harness-core/ts/time-a-program-run.ts';

/**
 What Node runs: load the plugin, register it with a host that records its projection, and fold messages.
 It is the source of a module run from the command line, so that nothing is compiled for it.
 */
const LOAD_AND_FOLD = [
  'const [url, sentencePairs, messages] = process.argv.slice(1);',
  'const plugin = await import(url);',
  'let unit;',
  'plugin.apply?.({ sessionProjections: { register(registered) { unit = registered; } }, on() {} });',
  'if (Number(messages) > 0 && unit === undefined) throw new Error(\'the plugin registers no projection\');',
  'const thinking = \'The loop is quadratic but the list is short in practice. The parser reads one line. \'',
  '  .repeat(Number(sentencePairs));',
  'let state = unit?.init();',
  'for (let message = 0; message < Number(messages); message += 1) {',
  '  const content = [{ type: \'reasoning\', text: thinking + message }];',
  '  state = unit.apply(state, { type: \'assistant/message\', data: { message: { content } } });',
  '}',
  'if (Number(messages) > 0 && state.hits.length === 0) throw new Error(\'the fold found nothing\');',
  '// The line says the work is done; the process then stays until its input ends, so its processor time can be read.',
  String.raw`process.stdout.write('done\n');`,
  'process.stdin.resume();',
]
  .join('\n',);

/**
 A module that exports nothing, as a URL, so that the control loads no file of its own.
 */
const MODULE_THAT_DOES_NOTHING = 'data:text/javascript,export {}';

/**
 Times a sentence that dismisses a cost, and one that does not, is repeated in one message: about 200 kilobytes,
 near the most thinking a model writes in one message.
 */
const SENTENCE_PAIRS = 2_500;

/**
 Messages folded in one run, so that folding is a visible part of the run beside the load.
 */
const MESSAGES = 4;

/**
 Most processor time the load and the folds may take, as a multiple of loading a module that does nothing,
 the two taking turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24: 4.33 to 4.89 over fifteen runs of five turns each on a Linux workstation
 (Node 26.15.1, load average 55 to 90 on 30 threads), twelve of this file alone and three through this package's
 test task, and 5.65 once on a GitHub `ubuntu-latest` runner in the package tests check.
 */
const MOST_TIMES_A_MODULE_THAT_DOES_NOTHING = 8.5;

await describe({
  name: 'how fast the cost-dismissal dsh plugin loads and folds',
  concurrency: 1,
  children: [
    it({
      name: `loads and folds within ${String(MOST_TIMES_A_MODULE_THAT_DOES_NOTHING,)} times the processor time of a module that does nothing`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-dsh-plugin-', },);
        /**
         Processor time of one run that loads a module and folds messages with it.

         @param url - module to load

         @param messages - messages to fold

         @returns milliseconds of processor time

         @throws Error where processor time cannot be read

         @example
         ```ts
         await processorMillisecondsOf({ url: MODULE_THAT_DOES_NOTHING, messages: 0, });
         ```
         */
        async function processorMillisecondsOf(
          {
            url,
            messages,
          }: {
            readonly url: string;
            readonly messages: number;
          },
        ): Promise<number> {
          /**
           The finished run.
           */
          const run = await timeAProgramRun({
            command: process.execPath,
            args: [
              '--input-type=module',
              '--eval',
              LOAD_AND_FOLD,
              url,
              String(SENTENCE_PAIRS,),
              String(messages,),
            ],
            env: {
              HOME: folder.path,
              TMPDIR: folder.path,
              PATH: '/usr/bin:/bin',
            },
            cwd: folder.path,
            answerLines: 1,
          },);
          if (run.processorMs === undefined)
            throw new Error('no processor time can be read on this system, so the plugin cannot be compared',);
          return run.processorMs;
        }
        await expectWithinTimesOfControl({
          what: 'the processor time of loading the plugin and folding messages',
          mostTimes: MOST_TIMES_A_MODULE_THAT_DOES_NOTHING,
          subject: async function loadThePlugin() {
            return await processorMillisecondsOf({
              url: new URL('index.js', import.meta.url,).href,
              messages: MESSAGES,
            },);
          },
          control: async function loadNothing() {
            return await processorMillisecondsOf({
              url: MODULE_THAT_DOES_NOTHING,
              messages: 0,
            },);
          },
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
