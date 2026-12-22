/**
 Records `backup-path` copying a directory tree with nested files.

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
 Built package entry staged in the invented home by the recorder manifest.
 */
const BACKUP_PATH =
  'node node_modules/@monochromatic-dev/backup-path-cli/dist/final/node/index.mjs';

/**
 Directory to back up, as the person types it.
 */
const NOTES_DIRECTORY = './notes';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'backup-directory',
  title: 'backup-path copies a directory tree into ./bak/<timestamp>/',
  columns: 112,
  rows: 11,
  sampleFiles: [
    {
      path: 'notes/retro.md',
      content: 'what went well\n',
    },
    {
      path: 'notes/private/todo.md',
      content: 'follow up with the team\n',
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
      text: `${BACKUP_PATH} ${NOTES_DIRECTORY}`,
    },
    {
      kind: 'waitFor',
      text: `Backing up ${NOTES_DIRECTORY}`,
    },
    {
      kind: 'type',
      text: 'ls bak',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after listing the timestamped backup folder',
    },
    {
      kind: 'type',
      text: 'ls bak/*/notes',
    },
    {
      kind: 'waitFor',
      text: 'retro.md',
      label: 'directory listing of the copied notes folder',
    },
    {
      kind: 'type',
      text: 'cat bak/*/notes/private/todo.md',
    },
    {
      kind: 'waitFor',
      text: 'follow up with the team',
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
