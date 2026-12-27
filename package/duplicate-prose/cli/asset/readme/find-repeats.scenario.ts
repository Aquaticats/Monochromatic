/**
 Records `duplicate-prose score` comparing an invented shop's documents and
 `duplicate-prose report` showing the one thing they say twice.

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
  name: 'find-repeats',
  title: 'duplicate-prose finds two documents that say the same thing in other words',
  columns: 110,
  rows: 22,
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
      text: 'duplicate-prose score',
    },
    {
      kind: 'waitFor',
      text: 'US dollars spent:',
      label: 'cost of the scoring',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the scoring',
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
      label: 'prompt after the report',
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
