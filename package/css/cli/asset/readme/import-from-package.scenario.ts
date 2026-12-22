/**
 Records `build-css` importing CSS from a package through its `exports` map
 and a relative file, with a layer condition kept.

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
  name: 'import-from-package',
  title: 'build-css imports CSS from a package through its exports map',
  columns: 80,
  rows: 29,
  sampleFiles: [
    {
      path: 'src/main.css',
      from: 'files/package-main.css',
    },
    {
      path: 'src/base.css',
      from: 'files/package-base.css',
    },
    {
      path: 'node_modules/@invented/design-tokens/package.json',
      from: 'files/design-tokens-package.json',
    },
    {
      path: 'node_modules/@invented/design-tokens/dist/index.css',
      from: 'files/design-tokens-index.css',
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
      text: 'build-css src/main.css dist/bundle.css',
    },
    {
      kind: 'waitFor',
      text: 'Build complete',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the build',
    },
    {
      kind: 'type',
      text: 'cat dist/bundle.css',
    },
    {
      kind: 'waitFor',
      text: '@layer tokens {',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the bundle',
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
