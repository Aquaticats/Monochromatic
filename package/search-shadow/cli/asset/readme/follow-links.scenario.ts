/**
 Records shadowed `grep -R` walking a tree with a link to an outside folder
 and a link circle, printing the shadow's notice and each file once.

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
 Preparation run by the invented home's `.bashrc` before the first prompt.
 */
const HOME_BASHRC = [
  'search-shadow link "$HOME/.cache/search-shadow-bin" > /dev/null',
  'export PATH="$HOME/.cache/search-shadow-bin:$PATH"',
  'ln -s ../shared "$HOME/tree/outside-link"',
  'ln -s . "$HOME/tree/loop"',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'follow-links',
  title: 'search-shadow ends a grep -R walk at a link circle and still searches a linked file',
  columns: 75,
  rows: 18,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'tree/inside.txt',
      content: 'needle inside the tree\n',
    },
    {
      path: 'shared/extra.txt',
      content: 'needle in shared\n',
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
      text: 'head tree/inside.txt shared/extra.txt && ls -F tree',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the input files and tree listing',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'grep -R needle tree',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the link-following search',
      readingPauseMs: 2_000,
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
