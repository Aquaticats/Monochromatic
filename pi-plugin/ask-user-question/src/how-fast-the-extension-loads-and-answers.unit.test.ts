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
 Most processor time the load may take, as a multiple of loading an extension that registers nothing,
 the two taking turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a GitHub `ubuntu-latest` runner (Node 26.15.1), five rounds in one run, taking turns:
 1.28 to 1.65.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 2.5;

await describeHowFastAnExtensionLoadsAndAnswers({
  extensionName: 'ask-user-question',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  calls: CALLS_PER_RUN,
  mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
},);
