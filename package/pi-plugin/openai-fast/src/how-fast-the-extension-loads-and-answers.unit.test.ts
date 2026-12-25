/**
 What the openai-fast extension takes of the processor to load, as Pi starts it: it reads both native catalogs without
 network or credential access, then registers its providers, virtual models and session-start handler.

 @module
 */

import { describeHowFastAnExtensionLoadsAndAnswers, } from '@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts';

/**
 Built file Pi loads.
 */
const BUILT_EXTENSION_URL = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 Calls of a handler in one run: none, because its session-start handler reads the whole model registry this test does
 not stand up.
 */
const CALLS_PER_RUN = 0;

/**
 Most processor time the load may take, as a multiple of loading an extension that registers nothing and the host
 modules the built file imports, the two taking turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud machine of 2 vCPUs and 4 GiB of memory (Node 26.15.1), five runs
 each, taking turns: 1.19 to 1.28 over five runs of five turns each.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 20;

await describeHowFastAnExtensionLoadsAndAnswers({
  extensionName: 'openai-fast',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  calls: CALLS_PER_RUN,
  mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
},);
