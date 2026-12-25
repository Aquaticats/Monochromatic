/**
 What the ask-user-question extension takes of the processor to load, as Pi starts it: it reads its user config file
 before it registers, then registers its one tool and its shutdown handler.

 @module
 */

import { describeHowFastAnExtensionLoadsAndAnswers, } from '@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts';

/**
 Built file Pi loads.
 */
const BUILT_EXTENSION_URL = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 Calls of a handler in one run: none, because its shutdown handler logs a line on every call, so calling it would time
 that logging rather than the load.
 */
const CALLS_PER_RUN = 0;

/**
 Most processor time the load may take, as a multiple of loading an extension that registers nothing and the host
 modules the built file imports, the two taking turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud machine of 2 vCPUs and 4 GiB of memory (Node 26.15.1), five runs
 each, taking turns: 0.93 to 1.00 over five runs of five turns each.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 1.5;

await describeHowFastAnExtensionLoadsAndAnswers({
  extensionName: 'ask-user-question',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  calls: CALLS_PER_RUN,
  mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
},);
