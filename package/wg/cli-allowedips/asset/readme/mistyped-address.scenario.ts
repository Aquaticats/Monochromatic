/**
 Records `wg-allowedips` refusing a mistyped address before any DNS lookup.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Logger fallback notice the process can write while its file sink verifies;
 an uncaught error can end the process before it appears (issue 7174).
 */
const LOGGER_FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'mistyped-address',
  title: 'wg-allowedips refuses a mistyped address',
  columns: 110,
  rows: 30,
  sampleFiles: [
    {
      path: 'allowed.txt',
      content: '192.0.2.256\n',
    },
    {
      path: 'disallowed.txt',
      content: '127.0.0.0/8\n::1/128\n',
    },
  ],
  knownDefectLines: [
    {
      issue: 7_174,
      text: LOGGER_FALLBACK,
      maxOccurrences: 1,
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'head allowed.txt',
    },
    {
      kind: 'waitFor',
      text: '192.0.2.256',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the mistyped address',
    },
    {
      kind: 'type',
      text: 'wg-allowedips --allowed allowed.txt --disallowed disallowed.txt',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the refused address',
      timeoutMs: 30_000,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
