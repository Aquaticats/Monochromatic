/**
 Records `vmsync list`, `vmsync config` and `vmsync status` reading and
 updating one managed VM's boot settings.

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
 Shell start-up that puts the labelled stand-in programs first on PATH.
 */
const HOME_BASHRC = [
  'mkdir --parents "$HOME/bin"',
  'chmod u+x "$HOME/stand-in/vm-tools.ts"',
  'ln --symbolic --force -- "$HOME/stand-in/vm-tools.ts" "$HOME/bin/qemu-img"',
  'ln --symbolic --force -- "$HOME/stand-in/vm-tools.ts" "$HOME/bin/qemu-nbd"',
  'ln --symbolic --force -- "$HOME/stand-in/vm-tools.ts" "$HOME/bin/fdisk"',
  'ln --symbolic --force -- "$HOME/stand-in/vm-tools.ts" "$HOME/bin/modprobe"',
  'ln --symbolic --force -- "$HOME/stand-in/vm-tools.ts" "$HOME/bin/dd"',
  'export PATH="$HOME/bin:$PATH"',
  '',
].join('\n',);

/**
 Sample VM configuration the commands read.
 */
const SAMPLE_CONFIG = [
  '{',
  '  "name": "alpine",',
  '  "importedFrom": "/home/recorder/images/alpine-3.21-cloud.qcow2",',
  '  "importedAt": "2026-12-22T10:00:00.000Z",',
  '  "diskSizeBytes": 2147483648,',
  '  "boot": { "memory": "4G", "cpus": 4 },',
  '  "state": {',
  '    "lastBootHypervisor": "kvm",',
  '    "lastBootAt": "2026-12-22T12:00:00.000Z",',
  '    "synced": true,',
  '    "checksums": { "qcow2": "sha256:sample-qcow2", "vhdx": "sha256:sample-vhdx" }',
  '  }',
  '}',
  '',
].join('\n',);

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'update-boot-settings',
  title: 'vmsync lists a VM, updates its boot settings and shows the new status',
  columns: 100,
  rows: 19,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'stand-in/vm-tools.ts',
      from: 'files/standin-vm-tools.ts',
    },
    {
      path: '.local/share/vmsync/alpine/vmsync.jsonc',
      content: SAMPLE_CONFIG,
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
      text: 'cat .local/share/vmsync/alpine/vmsync.jsonc',
    },
    {
      kind: 'waitFor',
      text: '"synced": true',
      label: 'sample VM configuration',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the configuration',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'vmsync list',
    },
    {
      kind: 'waitFor',
      text: 'alpine              synced    kvm       4G  4cpu',
      label: 'managed VM list',
      readingPauseMs: 800,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the VM list',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'vmsync config alpine --memory 8G --cpus 8',
    },
    {
      kind: 'waitFor',
      text: 'updated "alpine": memory=8G, cpus=8',
      label: 'config update result',
      readingPauseMs: 1_000,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the config update',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'vmsync status alpine',
    },
    {
      kind: 'waitFor',
      text: 'memory:     8G',
      label: 'updated memory in the VM status',
      readingPauseMs: 1_500,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the status',
      readingPauseMs: 300,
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
