/**
 What the built advisor dsh plugin takes of the processor to load and activate, against Node loading a plugin that
 does nothing.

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

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented machine of 4 processors (Node 26.15.1), four runs of five turns each:
 10.82 to 15.22. Its start loads the external Pi AI, DSH agent, session store, system prompt, tools, Schemastery
 and Typebox modules, which its siblings' starts do not load.
 */
const MOST_TIMES_AN_EMPTY_PLUGIN = 23.0;

await describe({
  name: 'how fast the advisor dsh plugin loads',
  concurrency: 1,
  children: [
    it({
      name: `loads and activates within ${String(MOST_TIMES_AN_EMPTY_PLUGIN,)} times the processor time of an empty plugin`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-the-advisor-dsh-plugin-', },);
        await expectDshPluginWithinTimesOfAnEmptyOne({
          what: 'the processor time of loading and activating the advisor dsh plugin',
          builtPluginUrl: BUILT_PLUGIN_URL,
          mostTimes: MOST_TIMES_AN_EMPTY_PLUGIN,
          folder: folder.path,
        },);
      },
      timeout: 300_000,
    },),
  ],
},);
