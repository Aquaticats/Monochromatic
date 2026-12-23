/**
 Records `cargo-shadow lean run --dry-run --only records` previewing the
 removal of one old verification run record in a checkout.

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
const REPO_PROMPT = 'recorder@recording:~/Projects/demo$ ';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'preview-lean-run-records',
  title: 'cargo-shadow lean run --dry-run lists an old run record it would remove',
  columns: 100,
  rows: 5,
  sampleFiles: [
    {
      path: 'Projects/demo/.git/HEAD',
      from: 'files/lean-git-head.txt',
    },
    {
      path: 'Projects/demo/target/verification/test-old-1/log.txt',
      from: 'files/lean-old-record.txt',
      modifiedAt: '2026-01-01T00:00:00Z',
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
      text: 'cd Projects/demo',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt inside the example repository',
    },
    {
      kind: 'type',
      text: 'cat target/verification/test-old-1/log.txt',
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the old record',
    },
    {
      kind: 'type',
      text: 'cargo-shadow lean run --dry-run --only records | head --lines=2',
    },
    {
      kind: 'waitFor',
      text: 'run records: 1 verification directories read; would remove 1 records',
      readingPauseMs: 2_000,
    },
    {
      kind: 'waitFor',
      text: REPO_PROMPT,
      label: 'prompt after the dry run',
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
