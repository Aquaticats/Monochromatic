/**
 Records `monochromatic-browserslist resolve` refusing a query outside its
 seven supported lines with a `not implemented` error naming the line.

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
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'refuse-an-unsupported-query',
  title: 'monochromatic-browserslist refuses an unsupported query',
  columns: 100,
  rows: 10,
  sampleFiles: [
    {
      path: 'browserslist-data.lock.json',
      from: 'files/workspace-browserslist-data.lock.json',
    },
    {
      path: 'unsupported.browserslistrc',
      content: [
        '# a project query outside the supported subset',
        'last 2 Chrome versions',
        '',
      ].join('\n',),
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
      text: 'cat unsupported.browserslistrc',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the config',
    },
    {
      kind: 'type',
      text: 'monochromatic-browserslist resolve --config unsupported.browserslistrc',
    },
    {
      kind: 'waitFor',
      text: 'not implemented: query "last 2 Chrome versions" on line 2',
      label: 'not implemented error',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the refused query',
      readingPauseMs: 1_500,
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
