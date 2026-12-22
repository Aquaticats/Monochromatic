/**
 Records `rust-cli-fy` compiling and running a Rust expression against a small
 local crate, after showing the crate files the expression reads.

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
  name: 'evaluate-an-expression',
  title: 'rust-cli-fy evaluates a Rust expression in a local crate',
  columns: 97,
  rows: 34,
  sampleFiles: [
    {
      path: 'example-crate/Cargo.toml',
      from: 'files/example-crate-package.toml',
    },
    {
      path: 'example-crate/src/lib.rs',
      from: 'files/badge-source.txt',
    },
    {
      path: 'example-crate/Cargo.lock',
      from: 'files/example-crate-lock.lock',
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
      text: 'cat example-crate/Cargo.toml',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the manifest',
    },
    {
      kind: 'type',
      text: 'cat example-crate/src/lib.rs',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the crate source',
    },
    {
      kind: 'type',
      text: 'head example-crate/Cargo.lock',
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the lockfile',
    },
    {
      kind: 'type',
      text: 'rust-cli-fy example-crate/Cargo.toml --expr \'Badge::new("ready").framed()\'',
    },
    {
      kind: 'waitFor',
      text: '[ready]',
      label: 'expression result',
      timeoutMs: 120_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the expression',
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
