/**
 Records `build-css` refusing a circular mixin reference and naming its chain.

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
  name: 'circular-mixin-error',
  title: 'build-css refuses a circular mixin reference and names the chain',
  columns: 82,
  rows: 19,
  sampleFiles: [
    {
      path: 'src/cycle.css',
      from: 'files/cycle.css',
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
      text: 'cat src/cycle.css',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading src/cycle.css',
    },
    {
      kind: 'type',
      text: 'build-css src/cycle.css dist/cycle.css',
    },
    {
      kind: 'waitFor',
      text: 'CircularCssMixinError: Circular @apply reference between mixins: --a -> --b -> --a',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the refused build',
    },
    {
      kind: 'type',
      text: 'exit',
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
