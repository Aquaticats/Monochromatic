/**
 Records `task-append` adding one line and several lines to an existing file.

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
 Shell start-up that maps the package's bin name to its installed bundle.

 @returns `.bashrc` text for the invented home folder
 */
function bashrcText(): string {
  return [
    'task-append() {',
    '  node "$HOME/node_modules/@monochromatic-dev/monorepo-task-core-exec/dist/readme-append.mjs" "$@"',
    '}',
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and shows.
 */
const scenario: Scenario = {
  name: 'task-append-lines',
  title: 'task-append adds one line and then several lines to an existing file',
  columns: 100,
  rows: 11,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'notes.md',
      content: 'first line\n',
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
      text: 'cat notes.md',
    },
    {
      kind: 'waitFor',
      text: 'first line',
      label: 'shown starting file',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the starting file',
      readingPauseMs: 800,
    },
    {
      kind: 'type',
      text: 'task-append "second line" --to notes.md',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after appending one line',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'task-append "third line" "fourth line" --to notes.md',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after appending two lines',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'cat notes.md',
    },
    {
      kind: 'waitFor',
      text: 'fourth line',
      label: 'shown appended lines',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the appended lines',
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
