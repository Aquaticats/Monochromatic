/**
 Records `build-css` refusing a circular mixin reference and naming its chain.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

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
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat src/cycle.css',
    },
    {
      kind: 'waitForPrompt',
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
      kind: 'waitForPrompt',
      label: 'prompt after the refused build',
    },
    {
      kind: 'type',
      text: 'exit',
      inShell: {
        // Plain `exit` ends PowerShell with 0 whatever the last command returned.
        pwsh: 'exit $LASTEXITCODE',
      },
    },
    {
      kind: 'waitForExit',
      code: 1,
    },
  ],
};

export default scenario;
