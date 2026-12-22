/**
 Records `fs-id` printing the filesystem identity of two paths.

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
 Reason printed beside a runtime identity on a filesystem that stores no UUID.
 */
const NO_UUID_REASON = 'no fs-uuid: findmnt printed no UUID for this filesystem';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'print-identities',
  title: 'fs-id prints the filesystem identity of each path',
  columns: 96,
  rows: 6,
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'fs-id . /proc',
    },
    {
      kind: 'waitFor',
      text: `/proc\t`,
      label: 'identity line for procfs',
    },
    {
      kind: 'waitFor',
      text: NO_UUID_REASON,
      label: 'reason on the runtime identity lines',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after both identities',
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
