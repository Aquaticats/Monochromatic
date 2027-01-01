/**
 Records `repository-link-check` reporting that the invented 860 drive is not
 mounted yet, and the shell showing its exit status.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Invented filesystem UUID of the 860 drive.
 */
const DRIVE_UUID = '00000000-0000-4000-8000-000000000860';

/**
 Invented filesystem UUID of the NVMe that holds the repository before the move.
 */
const NVME_UUID = '00000000-0000-4000-8000-000000000001';

/**
 Invented first commit hash of `main`, written into the root-commit marker.
 */
const ROOT_COMMIT = '1a2b3c4d5e6f7a8b9c0d1e2f3a4b5c6d7e8f9a0b';

/**
 Invented identity the check reads from the identity file.
 */
const IDENTITY = {
  linkPath: '/home/recorder/Projects/example-repo',
  linkText: '/mnt/encrypted/repository/example-repo',
  canonicalRoot: '/mnt/encrypted/repository/example-repo',
  mountPoint: '/mnt/encrypted',
  driveUuid: DRIVE_UUID,
  nvmeUuid: NVME_UUID,
  rootCommit: ROOT_COMMIT,
  phase: 'after',
} as const;

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'drive-not-mounted',
  title: 'repository-link-check reports that the drive is not mounted',
  columns: 100,
  rows: 21,
  sampleFiles: [
    {
      path: '.bashrc',
      content: [
        'mkdir -p ~/Projects',
        'ln -s /mnt/encrypted/repository/example-repo ~/Projects/example-repo',
        '',
      ].join('\n',),
    },
    {
      path: '.config/monochromatic-dev/repository-link.json',
      content: `${JSON.stringify(
        IDENTITY,
        undefined,
        2,
      )}\n`,
    },
  ],
  steps: [
    {
      kind: 'waitForPrompt',
      label: 'first prompt',
      timeoutMs: 10_000,
    },
    {
      kind: 'type',
      text: 'bat ~/.config/monochromatic-dev/repository-link.json',
    },
    {
      kind: 'waitFor',
      text: '"phase": "after"',
    },
    {
      kind: 'waitForPrompt',
      label: 'prompt after the identity file',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'readlink ~/Projects/example-repo',
    },
    {
      kind: 'waitFor',
      text: '/mnt/encrypted/repository/example-repo',
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'repository-link-check; echo "exit status: $?"',
      inShell: {
        fish: 'repository-link-check; echo "exit status: $status"',
        pwsh: 'repository-link-check; echo "exit status: $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitFor',
      text: 'exit status: 75',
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
