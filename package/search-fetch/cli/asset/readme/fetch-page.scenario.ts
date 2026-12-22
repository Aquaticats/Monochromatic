/**
 Records `search-fetch fetch` returning stand-in sample markdown.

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
  name: 'fetch-page',
  title: 'search-fetch fetch prints the stand-in sample page as markdown',
  columns: 100,
  rows: 12,
  sampleFiles: [
    {
      path: '.bashrc',
      from: 'files/bashrc',
    },
    {
      path: 'standin/server.mjs',
      from: 'files/search-fetch-standin-server',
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
      text: 'search-fetch fetch https://docs.example.invalid/deploy',
    },
    {
      kind: 'waitFor',
      text: '# Deploy checklist (stand-in sample)',
      label: 'fetched markdown heading',
    },
    {
      kind: 'waitFor',
      text: '3. Publish the archive.',
      label: 'last line of the fetched markdown',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the fetched page',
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
