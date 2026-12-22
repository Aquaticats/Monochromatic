/**
 Records `catalog-tighten --dry-run` previewing pnpm catalog changes without
 writing the workspace file, after showing the input files.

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
  name: 'preview-pnpm-catalog',
  title: 'catalog-tighten previews pnpm catalog changes without writing',
  columns: 80,
  rows: 17,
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
      text: 'catalog-tighten --dry-run',
    },
    {
      kind: 'waitFor',
      text: 'No rust-catalog.toml; skipping the Cargo catalog.',
      label: 'cargo catalog skip line',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the preview',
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
