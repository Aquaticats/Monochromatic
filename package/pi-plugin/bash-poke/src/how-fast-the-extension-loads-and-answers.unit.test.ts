/**
 What the bash-poke extension takes of the processor to load and answer, as Pi starts it: once at the start of a session, reading its settings and resolving the shell, then its handler for a hidden command.

 @module
 */

import { describeHowFastAnExtensionLoadsAndAnswers, } from '@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts';

/**
 Built file Pi loads.
 */
const BUILT_EXTENSION_URL = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 A `!!` command, which the handler leaves to Pi without starting a job.
 */
const EVENT_UNDER_TIME = {
  type: 'user_bash',
  command: 'true',
  excludeFromContext: true,
} as const;

/**
 Calls of the handler in one run, chosen so that the calls are a visible part of the run beside the load.
 */
const CALLS_PER_RUN = 3_000;

/**
 Most processor time the load and the calls may take, as a multiple of loading an extension that registers nothing
 and the host modules the built file imports, the two taking turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented Google Cloud machine of 2 vCPUs and 4 GiB of memory (Node 26.15.1), five runs
 each, taking turns: 1.09 to 1.82 over five runs of five turns each.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 3;

await describeHowFastAnExtensionLoadsAndAnswers({
  extensionName: 'bash-poke',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  eventName: 'user_bash',
  event: EVENT_UNDER_TIME,
  calls: CALLS_PER_RUN,
  mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
},);
