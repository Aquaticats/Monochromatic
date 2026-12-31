/**
 Records `search-shadow link` creating the shadow links, then a shadowed
 `grep` answering its version with the shadow's line and finding a match.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'link-tools',
  title: 'search-shadow links the installed tools, then shadows grep',
  columns: 96,
  rows: 16,
  sampleFiles: [
    {
      path: '.bashrc',
      content: 'export PATH="$HOME/.cache/search-shadow-bin:$PATH"\n',
    },
    {
      path: 'project/app/notes.txt',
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
      text: 'search-shadow link .cache/search-shadow-bin',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the link report',
      readingPauseMs: 2_000,
    },
    {
      kind: 'type',
      text: 'grep --version > /dev/null',
      inShell: {
        // fish calls grep through a function of its own that adds an option.
        fish: 'command grep --version > /dev/null',
        // zsh remembers where it found grep before the link was there.
        zsh: 'rehash; grep --version > /dev/null',
      },
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the shadow version line',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'bat project/app/notes.txt',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the input file',
      readingPauseMs: 1_200,
    },
    {
      kind: 'type',
      text: 'grep -rn needle project/app',
    },
    {
      kind: 'waitForPrompt',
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
