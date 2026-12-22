/**
 Records `catalog-tighten` raising a pnpm catalog floor and showing the
 rewritten workspace file, after showing the input files.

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
 Line reported when `picomatch` can be tightened from its floor to the
 installed release, spelled after the comparison version mask.
 */
const TIGHT_PICOMATCH_LINE = 'TIGHT picomatch: >=<version> -> >=<version> (installed <version>)';

/**
 Line reported when `yaml` matches its floor, spelled after the comparison
 version mask.
 */
const OK_YAML_LINE = 'OK    yaml: >=<version> -- installed <version> (already tight)';

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'tighten-pnpm-catalog',
  title: 'catalog-tighten raises a pnpm catalog floor to the installed version',
  columns: 80,
  rows: 25,
  sampleFiles: [
    {
      path: '.bashrc',
      from: 'files/bashrc',
    },
    {
      path: 'bin/pnpm',
      from: 'files/pnpm',
    },
    {
      path: 'pnpm-workspace.yaml',
      from: 'files/workspace/pnpm-workspace.yaml',
    },
    {
      path: 'package.json',
      from: 'files/workspace/package.json',
    },
    {
      path: 'package/grp/app/package.json',
      from: 'files/workspace/package/grp/app/package.json',
    },
    {
      path: 'node_modules/picomatch/package.json',
      from: 'files/workspace/node_modules/picomatch/package.json',
    },
    {
      path: 'node_modules/yaml/package.json',
      from: 'files/workspace/node_modules/yaml/package.json',
    },
  ],
  unorderedLines: [
    TIGHT_PICOMATCH_LINE,
    OK_YAML_LINE,
  ],
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cat pnpm-workspace.yaml',
    },
    {
      kind: 'waitFor',
      text: '\'picomatch\': \'>=4.0.0\'',
      label: 'workspace catalog floor',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the workspace catalog',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat node_modules/picomatch/package.json',
    },
    {
      kind: 'waitFor',
      text: '"version": "4.0.2"',
      label: 'installed picomatch version',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the picomatch manifest',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat node_modules/yaml/package.json',
    },
    {
      kind: 'waitFor',
      text: '"version": "2.8.1"',
      label: 'installed yaml version',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the yaml manifest',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'catalog-tighten',
    },
    {
      kind: 'waitFor',
      text: 'Wrote 1 tightened entries to pnpm-workspace.yaml.',
      label: 'write confirmation',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the write',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'cat pnpm-workspace.yaml',
    },
    {
      kind: 'waitFor',
      text: '\'picomatch\': \'>=4.0.2\'',
      label: 'tightened workspace line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after reading the file',
      readingPauseMs: 2_000,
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
