/**
 Records `chromapm install --frozen-lockfile` downloading a locked tool from a
 local stand-in server, linking its program and running it.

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
 Invented tool's program output, which the downloaded file prints.
 */
const PROGRAM_OUTPUT = 'trimly 1.4.0: checked 3 files';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'install-a-locked-tool',
  title: 'chromapm installs a locked tool and links its program',
  columns: 145,
  rows: 26,
  sampleFiles: [
    {
      path: '.bashrc',
      from: 'files/bashrc-with-standin-download-server',
    },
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
      from: 'files/trimly-1.4.0-linux-x64',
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
      text: PROGRAM_OUTPUT,
      label: 'stand-in download content',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the download file',
    },
    {
      kind: 'type',
      text: 'chromapm install --frozen-lockfile',
    },
    {
      kind: 'waitFor',
      text: 'chromapm install: 1 installed, 0 unchanged, 0 failed',
      label: 'install summary',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after install',
    },
    {
      kind: 'type',
      text: 'trimly',
    },
    {
      kind: 'waitFor',
      text: PROGRAM_OUTPUT,
      label: 'linked program output',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the linked program',
    },
    {
      kind: 'type',
      text: 'chromapm list',
    },
    {
      kind: 'waitFor',
      text: 'chromapm list: 1 tool in sync with chromapm.lock.json',
      label: 'list summary',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after list',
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
