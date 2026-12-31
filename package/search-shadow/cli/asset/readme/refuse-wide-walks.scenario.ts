/**
 Records shadowed `grep` and `find` refusing an unbounded walk from a
 repository root, then the same search running on a narrower path.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Preparation run by the invented home's `.bashrc` before the first prompt.
 */
const HOME_BASHRC = [
  'search-shadow link "$HOME/.cache/search-shadow-bin" > /dev/null',
  'export PATH="$HOME/.cache/search-shadow-bin:$PATH"',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'refuse-wide-walks',
  title: 'search-shadow refuses wide grep and find walks and names the way forward',
  columns: 80,
  rows: 24,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'Projects/demo/.git/keep',
      content: '',
    },
    {
      path: 'Projects/demo/src/notes.txt',
      content: 'needle in the app\n',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'ls -A Projects/demo && cat Projects/demo/src/notes.txt',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the repository listing and input file',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'grep -rn needle Projects/demo; echo "exit status: $?"',
      inShell: {
        fish: 'grep -rn needle Projects/demo; echo "exit status: $status"',
        pwsh: 'grep -rn needle Projects/demo; echo "exit status: $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the grep refusal',
      readingPauseMs: 2_000,
    },
    {
      kind: 'type',
      text: "find Projects/demo -name '*.txt'; echo \"exit status: $?\"",
      inShell: {
        fish: "find Projects/demo -name '*.txt'; echo \"exit status: $status\"",
        pwsh: "find Projects/demo -name '*.txt'; echo \"exit status: $LASTEXITCODE\"",
      },
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the find refusal',
      readingPauseMs: 2_000,
    },
    {
      kind: 'type',
      text: 'grep -rn needle Projects/demo/src',
    },
    {
      kind: 'waitForPrompt',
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
