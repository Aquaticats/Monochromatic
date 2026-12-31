/**
 Records `wg-allowedips` refusing a mistyped address before any DNS lookup.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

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
  steps: [
    {
      kind: 'waitForPrompt',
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
      kind: 'waitForPrompt',
      label: 'prompt after showing the mistyped address',
    },
    {
      kind: 'type',
      text: 'wg-allowedips --allowed allowed.txt --disallowed disallowed.txt',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the refused address',
      timeoutMs: 30_000,
    },
    {
      kind: 'type',
      text: 'exit',
      inShell: {
        // Plain `exit` ends PowerShell with 0 whatever the last command returned.
        pwsh: 'exit $LASTEXITCODE',
      },
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
