/**
 What the built qwen-token-plan-individual dsh plugin takes of the processor to load and activate, against Node
 loading a plugin that does nothing.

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
 Built file the DeepSeek Harness loader imports.
 */
const BUILT_PLUGIN_URL = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 Most processor time the load and activation may take, as a multiple of loading and activating an empty plugin,
 the two taking turns.

 Provisional bound while the rented-machine spread is measured.
 */
const MOST_TIMES_AN_EMPTY_PLUGIN = 1000;

await describe({
  name: 'how fast the qwen-token-plan-individual dsh plugin loads',
  concurrency: 1,
  children: [
    it({
      name: `loads and activates within ${String(MOST_TIMES_AN_EMPTY_PLUGIN,)} times the processor time of an empty plugin`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-qwen-token-plan-individual-dsh-plugin-', },);
        await expectDshPluginWithinTimesOfAnEmptyOne({
          what: 'the processor time of loading and activating the qwen-token-plan-individual dsh plugin',
          builtPluginUrl: BUILT_PLUGIN_URL,
          mostTimes: MOST_TIMES_AN_EMPTY_PLUGIN,
          folder: folder.path,
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
