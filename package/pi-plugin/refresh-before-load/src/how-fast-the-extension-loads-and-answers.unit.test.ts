/**
 What the refresh-before-load extension takes of the processor to load and answer, as Pi starts it from its TypeScript
 source: its factory registers its two lifecycle handlers and awaits a refresh whose command this test replaces with an
 immediate answer, so the start reads and writes nothing.

 @module
 */

import { describeHowFastAnExtensionLoadsAndAnswers, } from '@monochromatic-dev/pi-shared-extension-verification/ts/time-a-built-extension.ts';

/**
 Source file Pi loads for this plugin.
 */
const PLUGIN_ENTRY_URL = new URL('../src/index.ts', import.meta.url,).href;

/**
 Source of the module under time: it imports the plugin's own source and calls its factory with a refresh that rebuilt
 nothing and a file-enforcer run this test never reaches.
 */
const SPEED_TEST_EXTENSION_SOURCE = [
  `import { factoryOf } from ${JSON.stringify(PLUGIN_ENTRY_URL,)};`,
  'export default function refreshBeforeLoadSpeedTest(pi) {',
  `  return factoryOf({ entryUrl: ${JSON.stringify(PLUGIN_ENTRY_URL,)}, runRefresh: async () => ({ status: 0, stderr: '' }) })(pi);`,
  '}',
]
  .join('\n',);

/**
 URL of the source module under time.
 */
const EXTENSION_URL = `data:text/javascript,${encodeURIComponent(SPEED_TEST_EXTENSION_SOURCE,)}`;

/**
 A session shutdown, whose handler forgets the session it was never handed.
 */
const EVENT_UNDER_TIME = {
  type: 'session_shutdown',
} as const;

/**
 Calls of the handler in one run, chosen so that the calls are a visible part of the run beside the load.
 */
const CALLS_PER_RUN = 3_000;

/**
 Most processor time the load and the calls may take, as a multiple of loading an extension that registers nothing,
 the two taking turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-25 on a rented machine of 4 vCPUs and 8 GiB of memory (Node 26.15.1), five runs each, taking
 turns: 3.75 to 5.54 over five runs of five turns each.
 */
const MOST_TIMES_AN_EMPTY_EXTENSION = 8.5;

await describeHowFastAnExtensionLoadsAndAnswers({
  extensionName: 'refresh-before-load',
  builtExtensionUrl: EXTENSION_URL,
  eventName: 'session_shutdown',
  event: EVENT_UNDER_TIME,
  calls: CALLS_PER_RUN,
  mostTimes: MOST_TIMES_AN_EMPTY_EXTENSION,
},);
