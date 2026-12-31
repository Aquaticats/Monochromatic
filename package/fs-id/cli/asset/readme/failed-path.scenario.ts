/**
 Records `fs-id` naming a missing path on standard error while the other
 paths still print their identities and the command exits with status 1.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Command that asks about a missing path between two real ones.
 */
const COMMAND = 'fs-id /proc missing-notes.txt /home/recorder';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'failed-path',
  title: 'fs-id reports a missing path and still prints the other identities',
  columns: 104,
  rows: 8,
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      // Each shell prints the status with its own variable.
      text: `${COMMAND}; echo "exit status: $?"`,
      inShell: {
        fish: `${COMMAND}; echo "exit status: $status"`,
        pwsh: `${COMMAND}; echo "exit status: $LASTEXITCODE"`,
      },
    },
    {
      kind: 'waitFor',
      text: 'missing-notes.txt: No such file or directory (os error 2)',
      label: 'error line naming the missing path',
    },
    {
      kind: 'waitFor',
      text: 'exit status: 1',
      label: 'failing status printed by the shell',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the command failed',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 0,
    },
  ],
};

export default scenario;
