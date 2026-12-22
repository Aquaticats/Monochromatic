/**
 Records `build-css` inlining a relative import and expanding mixins.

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
 Logger fallback notice printed in a folder with no `node_modules` above it.
 */
const LOGGER_NOTICE =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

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
  unorderedLines: [
    'Build complete',
    LOGGER_NOTICE,
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cat src/theme.css',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading src/theme.css',
    },
    {
      kind: 'type',
      text: 'cat src/main.css',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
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
      text: 'background-color: var(--primary);',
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
