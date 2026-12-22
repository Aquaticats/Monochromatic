/**
 Records `search-shadow link` creating the shadow links, then a shadowed
 `grep` answering its version with the shadow's line and finding a match.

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
  name: 'link-tools',
  title: 'search-shadow links the installed tools, then shadows grep',
  columns: 96,
  rows: 17,
  sampleFiles: [
    {
      path: 'project/app/notes.txt',
      content: 'needle in the app\n',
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
      text: 'search-shadow link .cache/search-shadow-bin',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the link report',
      readingPauseMs: 2_000,
    },
    {
      kind: 'type',
      text: 'export PATH="$HOME/.cache/search-shadow-bin:$PATH"',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after PATH is set',
      readingPauseMs: 800,
    },
    {
      kind: 'type',
      text: 'cat project/app/notes.txt',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the input file',
      readingPauseMs: 1_200,
    },
    {
      kind: 'type',
      text: 'grep --version > /dev/null',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the shadow version line',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'grep -rn needle project/app',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the search',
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
