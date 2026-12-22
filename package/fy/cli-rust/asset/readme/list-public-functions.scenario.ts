/**
 Records `rust-cli-fy --list` printing a small local crate's public free
 functions, after showing the crate files the listing reads.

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
  name: 'list-public-functions',
  title: 'rust-cli-fy lists a local crate\'s public free functions',
  columns: 66,
  rows: 36,
  sampleFiles: [
    {
      path: 'example-crate/Cargo.toml',
      from: 'files/example-crate-package.toml',
    },
    {
      path: 'example-crate/src/lib.rs',
      from: 'files/listing-source.txt',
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
      text: 'rust-cli-fy example-crate/Cargo.toml --list',
    },
    {
      kind: 'waitFor',
      text: 'text::shout',
      label: 'function list',
      timeoutMs: 120_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the list',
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
