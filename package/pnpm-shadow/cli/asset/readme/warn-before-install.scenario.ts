/**
 Records `pnpm-shadow` warning about a literal dependency version in a
 workspace manifest before it runs `pnpm install`, after showing the input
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
  name: 'warn-before-install',
  title: 'pnpm-shadow warns about a literal dependency version before pnpm install runs',
  columns: 110,
  rows: 28,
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
      from: 'files/workspace-bad-app-package.json',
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
      text: '"zod": "^4.6.7"',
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
      text: '1 problem in the package manifests of the pnpm workspace at /home/recorder.',
      label: 'warning summary line',
    },
    {
      kind: 'waitFor',
      text: 'pnpm (stand-in) received: install',
      label: 'stand-in pnpm run with the original argument',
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
