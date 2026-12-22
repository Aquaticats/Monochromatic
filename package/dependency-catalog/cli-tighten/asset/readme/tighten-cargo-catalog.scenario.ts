/**
 Records `catalog-tighten` raising floors in `rust-catalog.toml` from the
 consuming crate's lockfile and showing the rewritten catalog file, after
 showing the input files.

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
  name: 'tighten-cargo-catalog',
  title: 'catalog-tighten raises Cargo catalog floors from crate lockfiles',
  columns: 120,
  rows: 32,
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
      from: 'files/cargo/pnpm-workspace.yaml',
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
      path: 'node_modules/yaml/package.json',
      from: 'files/workspace/node_modules/yaml/package.json',
    },
    {
      path: 'rust-catalog.toml',
      from: 'files/cargo/rust-catalog.toml',
    },
    {
      path: 'package/grp/crate/Cargo.toml',
      from: 'files/cargo/package/grp/crate/Cargo.toml',
    },
    {
      path: 'package/grp/crate/Cargo.lock',
      from: 'files/cargo/package/grp/crate/Cargo.lock',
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
      text: 'cat pnpm-workspace.yaml',
    },
    {
      kind: 'waitFor',
      text: '\'yaml\': \'>=2.8.1\'',
      label: 'pnpm catalog floor',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the pnpm catalog',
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
      text: 'cat rust-catalog.toml',
    },
    {
      kind: 'waitFor',
      text: 'anyhow = \'>=1.0.0\'',
      label: 'rust catalog floor',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the rust catalog',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat package/grp/crate/Cargo.toml',
    },
    {
      kind: 'waitFor',
      text: 'anyhow = ">=1.0.0"',
      label: 'crate dependencies',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the crate manifest',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'cat package/grp/crate/Cargo.lock',
    },
    {
      kind: 'waitFor',
      text: 'version = "1.0.104"',
      label: 'locked anyhow version',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the crate lockfile',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'catalog-tighten',
    },
    {
      kind: 'waitFor',
      text: 'Wrote 2 tightened floors to rust-catalog.toml',
      label: 'cargo write confirmation',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the write',
      readingPauseMs: 1_500,
    },
    {
      kind: 'type',
      text: 'cat rust-catalog.toml',
    },
    {
      kind: 'waitFor',
      text: 'anyhow = \'>=1.0.104\'',
      label: 'tightened anyhow line',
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
