/**
 What the statusline extension takes of the processor to load and answer, as Pi starts it: once at the start of a session, then a handler per event.

 @module
 */

import { describeHowFastAnExtensionLoadsAndAnswers, } from '@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts';

/**
 Built file Pi loads.
 */
const BUILT_EXTENSION_URL = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 A provider answer with both rate-limit windows, so the headers are read and a warning is composed.
 */
const EVENT_UNDER_TIME = {
  type: 'after_provider_response',
  status: 200,
  headers: {
    'anthropic-ratelimit-unified-5h-utilization': '0.6',
    'anthropic-ratelimit-unified-5h-reset': '1800000000',
    'anthropic-ratelimit-unified-7d-utilization': '0.3',
    'anthropic-ratelimit-unified-7d-reset': '1800000000',
  },
} as const;

/**
 Calls of the handler in one run, chosen so that the calls are a visible part of the run beside the load.
 */
const CALLS_PER_RUN = 3_000;

/**
 Most processor time the load and the calls may take, as a multiple of loading an extension that registers nothing,
 the two taking turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a GitHub `ubuntu-latest` runner (Node 26.15.1), five rounds in one run, taking turns:
 2.47 to 3.26.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 5;

await describeHowFastAnExtensionLoadsAndAnswers({
  extensionName: 'statusline',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  eventName: 'after_provider_response',
  event: EVENT_UNDER_TIME,
  calls: CALLS_PER_RUN,
  mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
},);
