/**
 What the search-fetch extension takes of the processor to load, as Pi starts it: it registers its two model tools and
 registers no handler of its own.

 @module
 */

import { describeHowFastAnExtensionLoadsAndAnswers, } from '@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts';

/**
 Built file Pi loads.
 */
const BUILT_EXTENSION_URL = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 Calls of a handler in one run: none, since this extension registers tools and no event handler.
 */
const CALLS_PER_RUN = 0;

/**
 Most processor time the load may take, as a multiple of loading an extension that registers nothing,
 the two taking turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented machine of 4 vCPUs and 8 GiB of memory (Node 26.15.1), five runs each, taking
 turns: 6.10 to 8.90 over five runs of five turns each, after the tool definition stopped loading the Pi host.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 13.5;

await describeHowFastAnExtensionLoadsAndAnswers({
  extensionName: 'search-fetch',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  calls: CALLS_PER_RUN,
  mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
},);
