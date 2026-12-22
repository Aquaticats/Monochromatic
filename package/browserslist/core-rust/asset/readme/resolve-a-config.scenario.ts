/**
 Records `monochromatic-browserslist resolve` printing the resolved target list
 of the repository's `.browserslistrc`, after showing the config and lock
 versions the answer depends on.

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
 Shell start-up that builds the sample lock and cache before the first prompt.

 @returns `.bashrc` text for the sample file
 */
function bashrcText(): string {
  return [
    '# Invented shell start-up for the recording: builds the sample lock and browser data cache.',
    'node "$HOME/helpers/browserslist-sample.ts"',
    '',
  ].join('\n',);
}

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'resolve-a-config',
  title: 'monochromatic-browserslist resolves a .browserslistrc to target browsers',
  columns: 100,
  rows: 26,
  sampleFiles: [
    {
      path: '.bashrc',
      content: bashrcText(),
    },
    {
      path: 'helpers/browserslist-sample.ts',
      from: 'files/browserslist-sample.ts',
    },
    {
      path: 'sample-data/caniuse-lite-1.0.30001835.tgz.base64.txt',
      from: 'files/caniuse-lite-1.0.30001835.tgz.base64.txt',
    },
    {
      path: 'sample-data/node-releases-2.0.69.tgz.base64.txt',
      from: 'files/node-releases-2.0.69.tgz.base64.txt',
    },
    {
      path: '.browserslistrc',
      from: 'files/workspace-browserslistrc.txt',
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
      text: 'cat .browserslistrc',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the config',
    },
    {
      kind: 'type',
      text: 'grep --regexp=version --regexp=firefoxEsr browserslist-data.lock.json',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the lock versions',
    },
    {
      kind: 'type',
      text: 'monochromatic-browserslist resolve --config .browserslistrc',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the resolved target list',
      readingPauseMs: 1_500,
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
