/**
 Records `search-fetch search` returning stand-in sample results as JSONL.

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
  name: 'search-web',
  title: 'search-fetch search returns stand-in sample results as JSONL',
  columns: 100,
  rows: 10,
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
      text: 'search-fetch search -- deploy checklist',
    },
    {
      kind: 'waitFor',
      text: '"title":"Stand-in sample: deploy checklist"',
      label: 'first stand-in result line',
    },
    {
      kind: 'waitFor',
      text: '"title":"Stand-in sample: release notes"',
      label: 'second stand-in result line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the search results',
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
