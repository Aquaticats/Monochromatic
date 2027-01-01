/**
 Records `build-css` importing CSS from a package through its `exports` map
 and a relative file, with a layer condition kept.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'import-from-package',
  title: 'build-css imports CSS from a package through its exports map',
  columns: 67,
  rows: 28,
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
      path: 'node_modules/tokens/package.json',
      from: 'files/design-tokens-package.json',
    },
    {
      path: 'node_modules/tokens/src/index.css',
      from: 'files/design-tokens-index.css',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat src/main.css',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading src/main.css',
    },
    {
      kind: 'type',
      text: 'bat src/base.css',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading src/base.css',
    },
    {
      kind: 'type',
      text: 'bat node_modules/tokens/package.json',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the package manifest',
    },
    {
      kind: 'type',
      text: 'bat node_modules/tokens/src/index.css',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading the package stylesheet',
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
      kind: 'waitForPrompt',
      label: 'prompt after the build',
    },
    {
      kind: 'type',
      text: 'bat dist/bundle.css',
    },
    {
      kind: 'waitFor',
      text: '@layer tokens {',
    },
    {
      kind: 'waitForPrompt',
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
