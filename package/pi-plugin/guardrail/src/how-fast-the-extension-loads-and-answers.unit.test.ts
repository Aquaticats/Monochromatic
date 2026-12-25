/**
 What the guardrail extension takes of the processor to load and answer, as Pi starts it: once at the start of a session, then a handler per event.

 @module
 */

import { expectExtensionWithinTimesOfAnEmptyOne, } from '@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts';
import { describe, it, } from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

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
 Measured 2026-12-24 without the note before heavy work:
 4.71 to 5.94 over fifteen runs of five turns each on a Linux workstation
 (Node 26.15.1, load average 60 to 95 on 30 threads), ten of this file alone and five through the three Pi plugins'
 test tasks at once, and 6.57 once on a GitHub `ubuntu-latest` runner in the package tests check.
 Measured 2026-12-25 on a rented machine of 8 processors (Node 26.15.1), six runs each, taking turns:
 7.95 to 9.95 without the note and 10.32 to 11.97 with it.
 The note adds to each shell call one parse of its command and, for a search, one question to the file system,
 about 0.2 ms a call there and nothing measurable at load.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 18;

await describe({
  name: 'how fast the guardrail extension loads and answers',
  concurrency: 1,
  children: [
    it({
      name: `loads and answers ${String(CALLS_PER_RUN,)} calls within ${String(MOST_TIMES_AN_EMPTY_EXTENSION,)} times the processor time of an extension that registers nothing`,
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'speed-of-a-pi-extension-', },);
        await expectExtensionWithinTimesOfAnEmptyOne({
          builtExtensionUrl: BUILT_EXTENSION_URL,
          eventName: 'tool_call',
          event: EVENT_UNDER_TIME,
          calls: CALLS_PER_RUN,
          mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
          folder: folder.path,
        },);
      },
    },),
  ],
},);
