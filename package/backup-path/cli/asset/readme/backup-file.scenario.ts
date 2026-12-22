/**
 Records `backup-path` copying one file into the timestamped `bak` folder.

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
 File argument passed to the command.
 */
const NOTES_FILE = './notes.md';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'backup-file',
  title: 'backup-path copies a file into ./bak/<timestamp>/',
  columns: 112,
  rows: 9,
  sampleFiles: [
    {
      path: 'notes.md',
      content: 'draft of the release notes\n',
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
      text: `${BACKUP_PATH} ${NOTES_FILE}`,
    },
    {
      kind: 'waitFor',
      text: `Backing up ${NOTES_FILE}`,
    },
    {
      kind: 'type',
      text: 'ls bak',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after listing the backup folder',
    },
    {
      kind: 'type',
      text: 'cat bak/*/notes.md',
    },
    {
      kind: 'waitFor',
      text: 'draft of the release notes',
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
