/**
 Records `chromapm store status` hashing a downloaded file and comparing it
 with the SHA-256 the lock records.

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
 Shell text of the stand-in download file, whose SHA-256 the lock records.
 */
const STANDIN_DOWNLOAD = [
  '#!/bin/sh',
  '# Stand-in download for the recording: an invented trimly 1.4.0.',
  'echo "trimly 1.4.0: checked 3 files"',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'verify-a-downloaded-archive',
  title: 'chromapm checks a downloaded file against the lock',
  columns: 170,
  rows: 22,
  sampleFiles: [
    {
      path: 'chromapm.plan.jsonc',
      from: 'files/workspace-chromapm-plan.jsonc',
    },
    {
      path: 'chromapm.lock.json',
      from: 'files/workspace-chromapm-lock.json',
    },
    {
      path: 'standin/downloads/trimly-1.4.0-linux-x64',
      content: STANDIN_DOWNLOAD,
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
      text: 'cat chromapm.plan.jsonc',
    },
    {
      kind: 'waitFor',
      text: 'github:invented/trimly@1.4.0',
      label: 'invented plan entry',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the plan',
    },
    {
      kind: 'type',
      text: 'cat chromapm.lock.json',
    },
    {
      kind: 'waitFor',
      text: 'https://127.0.0.1:8443/downloads/trimly-1.4.0-linux-x64',
      label: 'lock download URL',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the lock',
    },
    {
      kind: 'type',
      text: 'cat standin/downloads/trimly-1.4.0-linux-x64',
    },
    {
      kind: 'waitFor',
      text: 'trimly 1.4.0: checked 3 files',
      label: 'download file content',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the file',
    },
    {
      kind: 'type',
      text: 'chromapm store status trimly standin/downloads/trimly-1.4.0-linux-x64',
    },
    {
      kind: 'waitFor',
      text: 'matches the lock for trimly 1.4.0 on linux-x64',
      label: 'verification answer',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the check',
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
