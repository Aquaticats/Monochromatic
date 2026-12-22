/**
 Records shadowed `grep` and `find` refusing an unbounded walk from a
 repository root, then the same search running on a narrower path.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell outside the repository folder.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Prompt of the recorded shell inside the repository folder.
 */
const PROJECT_PROMPT = 'recorder@recording:~/project$ ';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'refuse-wide-walks',
  title: 'search-shadow refuses wide grep and find walks and names the way forward',
  columns: 80,
  rows: 27,
  sampleFiles: [
    {
      path: 'project/.git/keep',
      content: '',
    },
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
      text: 'search-shadow link .cache/search-shadow-bin > /dev/null',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after linking silently',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'export PATH="$HOME/.cache/search-shadow-bin:$PATH"',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after PATH is set',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'ls -A project && cat project/app/notes.txt',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the repository listing and input file',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'cd project',
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt inside the repository',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'grep -rn needle; echo "exit status: $?"',
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt after the grep refusal',
      readingPauseMs: 2_000,
    },
    {
      kind: 'type',
      text: "find . -name '*.txt'; echo \"exit status: $?\"",
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt after the find refusal',
      readingPauseMs: 2_000,
    },
    {
      kind: 'type',
      text: 'grep -rn needle app',
    },
    {
      kind: 'waitFor',
      text: PROJECT_PROMPT,
      label: 'prompt after the narrower grep search',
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
