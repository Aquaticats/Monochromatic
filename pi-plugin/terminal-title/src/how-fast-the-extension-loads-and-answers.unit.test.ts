/**
 What the terminal-title extension takes of the processor to load and answer, as Pi starts it: once at the start of a session, then a handler per event.

 @module
 */

import { describeHowFastAnExtensionLoadsAndAnswers, } from '@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts';

/**
 Built file Pi loads.
 */
const BUILT_EXTENSION_URL = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 A Bash call starting, whose command the title is made from.
 */
const EVENT_UNDER_TIME = {
  type: 'tool_execution_start',
  toolCallId: 'call-under-time',
  toolName: 'bash',
  args: { command: 'ls -l package/pi-plugin', },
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
 4.77 to 5.18.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 8;

await describeHowFastAnExtensionLoadsAndAnswers({
  extensionName: 'terminal-title',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  eventName: 'tool_execution_start',
  event: EVENT_UNDER_TIME,
  calls: CALLS_PER_RUN,
  mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
},);
