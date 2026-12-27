/**
 Records a repeat that is meant to stay being written into
 `duplicate-prose.ignore.txt`, after which the report leaves it out.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell in the sample repository.
 */
const PROMPT = 'recorder@recording:~/Projects/shop$ ';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'dismiss-a-repeat',
  title: 'a repeat dismissed with its reason is gone from the report',
  columns: 110,
  rows: 18,
  sampleFiles: [
    {
      path: '.bashrc',
      from: 'files/shell-start-up.txt',
    },
    {
      path: 'stand-in/voyage.ts',
      from: 'files/standin-voyage.ts',
    },
    {
      path: 'stand-in/voyage-scores.json',
      from: 'files/voyage-scores.json',
    },
    {
      path: 'stand-in/score-first',
      content: '',
    },
    {
      path: 'Projects/shop/README.md',
      from: 'files/shop-readme.txt',
    },
    {
      path: 'Projects/shop/doc/closing-the-shop.md',
      from: 'files/closing-the-shop.txt',
    },
    {
      path: 'Projects/shop/doc/first-day.md',
      from: 'files/first-day.txt',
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
      text: 'duplicate-prose report',
    },
    {
      kind: 'waitFor',
      text: '"Loaves nobody bought by then',
      label: 'statement the other document repeats',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the first report',
    },
    {
      kind: 'type',
      text: "echo '777fa8e6a917 # kept on purpose' >> duplicate-prose.ignore.txt",
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the dismissal',
    },
    {
      kind: 'type',
      text: 'duplicate-prose report',
    },
    {
      kind: 'waitFor',
      text: 'dismissed: 1',
      label: 'summary with the dismissal',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the second report',
      readingPauseMs: 3_000,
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
