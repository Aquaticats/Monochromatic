/**
 Records `pnpm-shadow` staying silent before `pnpm install` when the workspace
 manifests use only accepted dependency specifiers, after showing the input
 files.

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
  name: 'clean-workspace-stays-silent',
  title: 'pnpm-shadow stays silent before pnpm install when the manifests are clean',
  columns: 110,
  rows: 22,
  sampleFiles: [
    {
      path: '.bashrc',
      from: 'files/bashrc',
    },
    {
      path: 'stand-in-pnpm/pnpm',
      from: 'files/standin-pnpm',
    },
    {
      path: 'pnpm-workspace.yaml',
      from: 'files/workspace-pnpm-workspace.yaml',
    },
    {
      path: 'packages/app/package.json',
      from: 'files/workspace-clean-app-package.json',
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
      text: 'head -n 20 pnpm-workspace.yaml packages/app/package.json',
    },
    {
      kind: 'waitFor',
      text: '"eslint": "workspace:*"',
      label: 'shown input manifest',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the input files',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'pnpm install',
    },
    {
      kind: 'waitFor',
      text: 'pnpm (stand-in) received: install',
      label: 'stand-in pnpm ran with no warning',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after pnpm install',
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
