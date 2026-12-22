/**
 Records `cargo-shadow update` resolving a stale workspace lockfile offline
 and keeping the new lockfile.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell in the invented home.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Prompt of the recorded shell inside the example repository.
 */
const REPO_PROMPT = 'recorder@recording:~/example-repo$ ';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'update-rewrites-the-lockfile',
  title: 'cargo-shadow update rewrites a stale lockfile offline',
  columns: 100,
  rows: 15,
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
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cd example-repo',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt inside the example repository',
    },
    {
      kind: 'type',
      text: 'cat Cargo.toml',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the manifest',
    },
    {
      kind: 'type',
      text: 'cat Cargo.lock',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the stale lockfile',
    },
    {
      kind: 'type',
      text: 'cargo-shadow update',
    },
    {
      kind: 'waitFor',
      text: 'Kept the new lockfiles.',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the update',
    },
    {
      kind: 'type',
      text: 'cat Cargo.lock',
    },
    {
      kind: 'waitFor',
      text: 'version = "0.2.0"',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the updated lockfile',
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
