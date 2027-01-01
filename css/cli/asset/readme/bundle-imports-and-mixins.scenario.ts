/**
 Records `build-css` inlining a relative import and expanding mixins.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'bundle-imports-and-mixins',
  title: 'build-css inlines an import and expands mixins',
  columns: 126,
  rows: 19,
  sampleFiles: [
    {
      path: 'src/theme.css',
      from: 'files/theme.css',
    },
    {
      path: 'src/main.css',
      from: 'files/main.css',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat src/theme.css',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after reading src/theme.css',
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
      text: 'background-color: var(--primary);',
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
