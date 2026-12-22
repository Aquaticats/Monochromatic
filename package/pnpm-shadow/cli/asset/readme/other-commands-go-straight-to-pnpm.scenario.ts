/**
 Records `pnpm-shadow` skipping the manifest scan for `pnpm run` and naming
 itself after `pnpm --version`, after showing the workspace manifest that a
 scan would report.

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
  name: 'other-commands-go-straight-to-pnpm',
  title: 'pnpm-shadow skips the scan for pnpm run and names itself after pnpm --version',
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
      text: 'pnpm run build',
    },
    {
      kind: 'waitFor',
      text: 'pnpm (stand-in) received: run build',
      label: 'stand-in pnpm ran without a warning',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after pnpm run',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'pnpm --version',
    },
    {
      kind: 'waitFor',
      text: '12.29.0',
      label: 'pnpm version from the stand-in',
    },
    {
      kind: 'waitFor',
      text: 'shadowing pnpm at /home/recorder/stand-in-pnpm/pnpm',
      label: 'pnpm-shadow notice after the version',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the version',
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
