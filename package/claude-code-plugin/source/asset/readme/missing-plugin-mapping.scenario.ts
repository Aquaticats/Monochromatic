/**
 Records `spawn-claude` stopping when no `claude-spawn` plugin session mapping
 exists in the invented home folder.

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
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'missing-plugin-mapping',
  title: 'spawn-claude stops when no plugin session mapping exists',
  columns: 100,
  rows: 16,
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'spawn-claude "Add a retry to fetchPage"',
    },
    {
      kind: 'waitFor',
      text: 'SessionNotFoundError: Could not find calling Claude session.',
      label: 'missing calling session error',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the error',
    },
    {
      kind: 'type',
      text: 'echo "exit status: $?"',
    },
    {
      kind: 'waitFor',
      text: 'exit status: 1',
      label: 'exit status of the error',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the exit status',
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
