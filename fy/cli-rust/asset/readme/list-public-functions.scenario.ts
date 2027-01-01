/**
 Records `rust-cli-fy --list` printing a small local crate's public free
 functions, after showing the crate files the listing reads.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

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
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat example-crate/Cargo.toml',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the manifest',
    },
    {
      kind: 'type',
      text: 'bat example-crate/src/lib.rs',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the crate source',
    },
    {
      kind: 'type',
      text: 'head example-crate/Cargo.lock',
    },
    {
      kind: 'waitForPrompt',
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
    },
    {
      kind: 'waitForPrompt',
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
