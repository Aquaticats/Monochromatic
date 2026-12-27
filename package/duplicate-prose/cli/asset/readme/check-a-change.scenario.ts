/**
 Records `duplicate-prose check` finding that a section just written repeats
 what another document already says.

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
 Document after somebody added a section to it.
 */
const FIRST_DAY_WITH_END_OF_SHIFT = [
  '# Your first day',
  '',
  'Wash your hands,',
  'tie back your hair and put on a clean apron before you touch any dough.',
  '',
  'Read the allergen list before you serve your first customer,',
  'because many people ask which of our breads contain nuts, milk or sesame.',
  '',
  '## At the end of your shift',
  '',
  'Turn the two ovens off and let them cool down with open doors,',
  'which keeps their seals from wearing out.',
  '',
  'Before you leave,',
  'the floor behind the counter is swept,',
  'the counter itself is wiped clean and every chair stands on a table.',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'check-a-change',
  title: 'duplicate-prose check shows that a new section repeats another document',
  columns: 110,
  rows: 26,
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
      kind: 'writeFile',
      path: 'Projects/shop/doc/first-day.md',
      content: FIRST_DAY_WITH_END_OF_SHIFT,
      caption: 'add a section to doc/first-day.md',
    },
    {
      kind: 'key',
      key: 'Enter',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'fresh prompt after the caption',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'git diff --unified=0',
    },
    {
      kind: 'waitFor',
      text: 'every chair stands on a table.',
      label: 'added section',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the change',
    },
    {
      kind: 'type',
      text: 'duplicate-prose check',
    },
    {
      kind: 'waitFor',
      text: '"Switch off both ovens and leave',
      label: 'statement the other document already has',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the check',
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
