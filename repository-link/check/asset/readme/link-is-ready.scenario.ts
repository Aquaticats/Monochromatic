/**
 Records `repository-link-check` reporting that the repository link and its
 invented drive are ready.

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
 Shell start-up that mounts an invented drive and repository layout in a
 private user and mount namespace before the first prompt.
 */
const HOME_BASHRC = [
  "exec /usr/bin/unshare --user --map-root-user --mount --propagation private /bin/bash --noprofile --norc -c '",
  'set -e',
  'mount -t tmpfs tmpfs /mnt',
  'mkdir -p /mnt/encrypted',
  'mount -t tmpfs /dev/fakedrive-860 /mnt/encrypted',
  'mkdir -p /mnt/encrypted/repository/example-repo/.git',
  `printf "%s\\n" ${ROOT_COMMIT} > /mnt/encrypted/repository/example-repo/.git/monochromatic-root-commit`,
  'mkdir -p "$HOME/Projects"',
  'ln -s /mnt/encrypted/repository/example-repo "$HOME/Projects/example-repo"',
  'chmod +x "$HOME/bin/repository-link-check"',
  'export PATH="$HOME/bin:$PATH"',
  'eval "exec $RECORDING_START"',
  "'",
  '',
].join('\n',);

/**
 Runs the real check with the invented drive in `/dev`. The shell itself keeps
 the real `/dev`, which it and its prompt need.
 */
const CHECK_WITH_INVENTED_DRIVE = [
  '#!/bin/sh',
  "exec unshare --mount --propagation private /bin/sh -c '",
  '  set -e',
  '  mkdir -p "$HOME/.keepdev"',
  '  touch "$HOME/.keepdev/null"',
  '  mount --bind /dev/null "$HOME/.keepdev/null"',
  '  mount -t tmpfs tmpfs /dev',
  '  touch /dev/null',
  '  mount --bind "$HOME/.keepdev/null" /dev/null',
  '  mkdir -p /dev/disk/by-uuid /dev/fakedrive-860',
  `  ln -s /dev/fakedrive-860 /dev/disk/by-uuid/${DRIVE_UUID}`,
  '  exec /recording/input/bin/repository-link-check "$@"',
  "' sh \"$@\"",
  '',
].join('\n',);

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
  name: 'link-is-ready',
  title: 'repository-link-check reports that the repository link is ready',
  columns: 100,
  rows: 21,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'bin/repository-link-check',
      content: CHECK_WITH_INVENTED_DRIVE,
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
      text: 'bat ~/Projects/example-repo/.git/monochromatic-root-commit',
    },
    {
      kind: 'waitFor',
      text: ROOT_COMMIT,
      readingPauseMs: 500,
    },
    {
      kind: 'type',
      text: 'repository-link-check',
    },
    {
      kind: 'waitFor',
      text: 'is ready (on the 860)',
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
