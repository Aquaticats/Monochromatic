/**
 Records `wg-allowedips` warning when disallowed input leaves loopback uncovered.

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
 What the recorder types, waits for and checks.
 */
const scenario: Scenario = {
  name: 'uncovered-loopback',
  title: 'wg-allowedips warns when disallowed input leaves loopback uncovered',
  columns: 110,
  rows: 14,
  sampleFiles: [
    {
      path: 'allowed.txt',
      content: '192.0.2.0/24\n',
    },
    {
      path: 'disallowed.txt',
      content: '192.0.2.128/25\n',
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
      text: 'head allowed.txt disallowed.txt',
    },
    {
      kind: 'waitFor',
      text: '192.0.2.128/25',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after showing the files',
    },
    {
      kind: 'type',
      text: 'wg-allowedips --allowed allowed.txt --disallowed disallowed.txt',
    },
    {
      kind: 'waitFor',
      text: 'uncovered: 127.0.0.0/8, ::1/128',
    },
    {
      kind: 'waitFor',
      text: '192.0.2.0/25',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the warning and value',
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
