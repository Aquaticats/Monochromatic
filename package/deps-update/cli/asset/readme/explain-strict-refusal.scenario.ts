/**
 Records `deps-update` explaining pnpm's strict `minimumReleaseAge` refusal:
 which version is too new, when it passes the age gate, and who pulls it in.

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
  name: 'explain-strict-refusal',
  title: 'deps-update explains a strict minimumReleaseAge refusal',
  columns: 100,
  rows: 42,
  knownDefectLines: [
    {
      issue: 7_174,
      text: 'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"',
      maxOccurrences: 1,
    },
  ],
  sampleFiles: [
    {
      path: '.bashrc',
      from: 'files/bashrc',
    },
    {
      path: 'stand-in/pnpm',
      from: 'files/standin-pnpm',
    },
    {
      path: 'stand-in/registry.mjs',
      from: 'files/standin-registry.txt',
    },
    {
      path: 'package.json',
      from: 'files/workspace-root-package.json',
    },
    {
      path: 'pnpm-workspace.yaml',
      from: 'files/workspace-pnpm-workspace.yaml',
    },
    {
      path: 'package/agent-core/package.json',
      from: 'files/workspace-agent-core-package.json',
    },
    {
      path: 'package/agent-cli/package.json',
      from: 'files/workspace-agent-cli-package.json',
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
      text: 'cat pnpm-workspace.yaml package/agent-*/package.json',
    },
    {
      kind: 'waitFor',
      text: '"@invented/rocket": "^1.4.0"',
      label: 'shown workspace manifests',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the manifests',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'deps-update',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the refusal report',
      readingPauseMs: 2_500,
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
