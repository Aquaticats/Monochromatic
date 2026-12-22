/**
 Records a failed command showing the red prompt character, then recalling the
 command with the Up key, editing it with Backspace and running it.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Line that loads the hook the way the README tells a person to.
 */
const HOME_BASHRC = 'eval "$(async-prompt init bash)"\n';

/**
 File name that does not exist in the invented home.
 */
const MISSING_FILE = 'missing-notes.txt';

/**
 File name that does exist in the invented home.
 */
const PRESENT_FILE = 'notes.txt';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'failed-command',
  title: 'async-prompt shows the red prompt character after a failed command',
  columns: 80,
  rows: 10,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: PRESENT_FILE,
      content: 'remember the milk\n',
    },
  ],
  steps: [
    {
      kind: 'waitFor',
      text: '❯',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: `cat ${MISSING_FILE}`,
    },
    {
      kind: 'waitFor',
      text: 'No such file or directory',
      label: 'missing file error',
    },
    {
      kind: 'waitFor',
      text: '❯',
      label: 'prompt after a failed command',
      readingPauseMs: 1_500,
    },
    {
      kind: 'key',
      key: 'Up',
    },
    {
      kind: 'waitFor',
      text: `cat ${MISSING_FILE}`,
      label: 'recalled failed command',
      readingPauseMs: 500,
    },
    {
      kind: 'key',
      key: 'Backspace',
      repeat: MISSING_FILE.length,
    },
    {
      kind: 'type',
      text: PRESENT_FILE,
    },
    {
      kind: 'waitFor',
      text: 'remember the milk',
      label: 'file text after the corrected command',
    },
    {
      kind: 'waitFor',
      text: '❯',
      label: 'prompt after the successful command',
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
