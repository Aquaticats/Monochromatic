/**
 Records `fs-id --no-canonicalize` naming a deleted file that is still held
 open, after the same path without the flag cannot be canonicalized.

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
 Command that creates a file, keeps it open on file descriptor 3 and removes
 its name.
 */
const HOLD_DELETED_FILE = 'exec 3> notes.txt; rm notes.txt';

/**
 Path of the open file descriptor inside the process asking about it.
 */
const OPEN_DELETED_PATH = '/proc/self/fd/3';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'deleted-open-file',
  title: 'fs-id --no-canonicalize names a deleted file that is still open',
  columns: 104,
  rows: 8,
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: HOLD_DELETED_FILE,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the deleted file was opened',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: `fs-id ${OPEN_DELETED_PATH}`,
    },
    {
      kind: 'waitFor',
      text: `cannot read the path ${OPEN_DELETED_PATH}`,
      label: 'canonicalize failure naming the path',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the failed command',
    },
    {
      kind: 'type',
      text: `fs-id --no-canonicalize ${OPEN_DELETED_PATH}`,
    },
    {
      kind: 'waitFor',
      text: `${OPEN_DELETED_PATH}\t`,
      label: 'identity line for the deleted open file',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the identity printed',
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
