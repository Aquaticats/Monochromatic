/**
 Records `cargo run --offline` started through the shadow named `cargo`: the
 shadow repairs the stale lockfile offline before cargo builds and runs the
 application.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'shadow-fixes-lockfile-before-cargo',
  title: 'the cargo shadow repairs a stale lockfile before cargo runs',
  columns: 100,
  rows: 14,
  container: {
    packages: ['rust-nightly',],
  },
  sampleFiles: [
    {
      path: 'example-repo/rust-catalog.toml',
      from: 'files/rust-catalog.txt',
    },
    {
      path: 'example-repo/chromapm.lock.json',
      from: 'files/toolchain-lock.txt',
    },
    {
      path: 'example-repo/Cargo.toml',
      from: 'files/shadow-manifest.txt',
    },
    {
      path: 'example-repo/Cargo.lock',
      from: 'files/shadow-lockfile.txt',
    },
    {
      path: 'example-repo/src/main.rs',
      from: 'files/shadow-main.txt',
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cd example-repo',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt inside the example repository',
    },
    {
      kind: 'type',
      text: 'bat Cargo.toml',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the manifest',
    },
    {
      kind: 'type',
      text: 'bat Cargo.lock',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the stale lockfile',
    },
    {
      kind: 'type',
      text: 'cargo run --offline --quiet',
    },
    {
      kind: 'waitFor',
      text: 'app version 2',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after cargo ran',
    },
    {
      kind: 'type',
      text: 'bat Cargo.lock',
    },
    {
      kind: 'waitFor',
      text: 'version = "0.2.0"',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the repaired lockfile',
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
