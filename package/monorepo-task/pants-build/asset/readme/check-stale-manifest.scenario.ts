/**
 Records `pants-build --check` reporting that `sandbox-deps.json` differs from
 the manifest built from `pnpm-lock.yaml`.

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
 Invented workspace folder under the recorded home.
 */
const WORKSPACE = 'Projects/sandbox-demo';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'check-stale-manifest',
  title: 'pants-build --check finds a stale sandbox-deps.json',
  columns: 100,
  rows: 17,
  sampleFiles: [
    {
      path: `${WORKSPACE}/pnpm-lock.yaml`,
      from: 'files/workspace-pnpm-lock.yaml',
    },
    {
      path: `${WORKSPACE}/sandbox-deps.json`,
      from: 'files/workspace-sandbox-deps.json',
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
      text: `cat ${WORKSPACE}/pnpm-lock.yaml`,
    },
    {
      kind: 'waitFor',
      text: 'version: link:packages/widget',
      label: 'lockfile workspace dependency',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the lockfile',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: `cat ${WORKSPACE}/sandbox-deps.json`,
    },
    {
      kind: 'waitFor',
      text: '"path": "packages/old-widget"',
      label: 'stale workspace path in the manifest',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the stale manifest',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: `pants-build --root ~/${WORKSPACE} --check`,
    },
    {
      kind: 'waitFor',
      text: 'differs: sandbox-deps.json',
      label: 'stale manifest diagnostic',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the check',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'echo $?',
    },
    {
      kind: 'waitFor',
      text: '1',
      label: 'exit status of the failed check',
      readingPauseMs: 500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the exit status',
      readingPauseMs: 500,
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
