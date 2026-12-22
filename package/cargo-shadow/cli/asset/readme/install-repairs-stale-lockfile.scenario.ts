/**
 Records `cargo-shadow install --frozen-lockfile` refusing a stale lockfile and
 `cargo-shadow install` repairing it offline.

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
  name: 'install-repairs-stale-lockfile',
  title: 'cargo-shadow install checks a lockfile and repairs it offline',
  columns: 100,
  rows: 22,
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
      path: 'example-repo/package/example/app/Cargo.toml',
      from: 'files/install-app-manifest.txt',
    },
    {
      path: 'example-repo/package/example/app/src/main.rs',
      from: 'files/install-app-main.txt',
    },
    {
      path: 'example-repo/package/example/helper/Cargo.toml',
      from: 'files/install-helper-manifest.txt',
    },
    {
      path: 'example-repo/package/example/helper/src/lib.rs',
      from: 'files/install-helper-lib.txt',
    },
    {
      path: 'example-repo/package/example/app/Cargo.lock',
      from: 'files/install-app-lockfile.txt',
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
      text: 'cat package/example/app/Cargo.toml',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the application manifest',
    },
    {
      kind: 'type',
      text: 'cat package/example/app/Cargo.lock',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the stale lockfile',
    },
    {
      kind: 'type',
      text: 'cargo-shadow install --frozen-lockfile',
    },
    {
      kind: 'waitFor',
      text: 'Frozen install failed. Cargo could not verify the lockfile in 1 workspace(s).',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the frozen install failed',
    },
    {
      kind: 'type',
      text: 'cargo-shadow install',
    },
    {
      kind: 'waitFor',
      text: 'Every Cargo.lock satisfies its manifests. Review the diff.',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the install repaired the lockfile',
    },
    {
      kind: 'type',
      text: 'cat package/example/app/Cargo.lock',
    },
    {
      kind: 'waitFor',
      text: 'name = "helper"',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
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
