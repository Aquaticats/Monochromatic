/**
 What the guardrail extension takes of the processor to load and answer, as Pi starts it: once at the start of a session, then a handler per event.

 @module
 */

import { describeHowFastAnExtensionLoadsAndAnswers, } from '@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts';

/**
 Built file Pi loads.
 */
const BUILT_EXTENSION_URL = new URL('../dist/final/node/index.mjs', import.meta.url,).href;

/**
 A compound Bash call the guards read and let through, so every guard of the Bash tool runs.
 */
const EVENT_UNDER_TIME = {
  type: 'tool_call',
  toolName: 'bash',
  toolCallId: 'call-under-time',
  input: { command: 'git status --short && rg --line-number "foo" package/a/src | head -20', },
} as const;

/**
 Calls of the handler in one run, chosen so that the calls are a visible part of the run beside the load.
 */
const CALLS_PER_RUN = 100;

/**
 Most processor time the load and the calls may take, as a multiple of loading an extension that registers nothing,
 the two taking turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a GitHub `ubuntu-latest` runner (Node 26.15.1), five rounds in one run, taking turns:
 5.92 to 7.40.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 11.5;

await describeHowFastAnExtensionLoadsAndAnswers({
  extensionName: 'guardrail',
  builtExtensionUrl: BUILT_EXTENSION_URL,
  eventName: 'tool_call',
  event: EVENT_UNDER_TIME,
  calls: CALLS_PER_RUN,
  mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
},);
