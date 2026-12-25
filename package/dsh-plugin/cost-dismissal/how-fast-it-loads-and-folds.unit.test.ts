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
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  usingTempDirectory,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  expectDshPluginWithinTimesOfAnEmptyOne,
} from '@monochromatic-dev/test-harness-core/ts/time-a-program-run-of-a-dsh-plugin.ts';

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
 Measured 2026-12-25 on a rented machine of 4 processors (Node 26.15.1), four runs of five turns each:
 6.01 to 7.82.
 */
const MOST_TIMES_A_MODULE_THAT_DOES_NOTHING = 12.0;

await describe({
  name: 'how fast the cost-dismissal dsh plugin loads and folds',
  concurrency: 1,
  children: [
    it({
      name: `loads and folds within ${String(MOST_TIMES_A_MODULE_THAT_DOES_NOTHING,)} times the processor time of a module that does nothing`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-dsh-plugin-', },);
        await expectDshPluginWithinTimesOfAnEmptyOne({
          what: 'the processor time of loading the plugin and folding messages',
          builtPluginUrl: new URL('index.js', import.meta.url,).href,
          mostTimes: MOST_TIMES_A_MODULE_THAT_DOES_NOTHING,
          folder: folder.path,
          messages: MESSAGES,
          sentencePairs: SENTENCE_PAIRS,
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
