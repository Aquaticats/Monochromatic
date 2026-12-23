/**
 Records `vmsync sync` patching an invented VHDX base image from a leftover
 KVM overlay and committing the overlay into the qcow2 base image.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type {
  Scenario,
  ScenarioSampleFile,
} from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Prompt of the recorded shell.
 */
const PROMPT = 'recorder@recording:~$ ';

/**
 Number of NBD device slots the nbd module provides, matching `nbd.ts`.
 */
const NBD_DEVICE_COUNT = 16;

/**
 Shell start-up that enters a private user and mount namespace, mounts the
 sample NBD device sizes over `/sys/block`, and puts the labelled stand-in
 programs first on PATH.
 */
const HOME_BASHRC = [
  '# Invented shell start-up for the recording: enters a private user and mount',
  '# namespace, mounts sample NBD device sizes over /sys/block, and puts the',
  '# labelled stand-in programs first on PATH.',
  'if [[ -z "$SAMPLE_SYSTEM_MOUNTED" ]]; then',
  '  export SAMPLE_SYSTEM_MOUNTED=1',
  '  exec unshare --user --map-root-user --mount --propagation private /bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
  'fi',
  String.raw`PS1='recorder@recording:\w$ '`,
  'mount --bind "$HOME/sample-sys-block" /sys/block',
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
 Sample VM directory path inside the invented home.
 */
const VM_DIRECTORY = '.local/share/vmsync/alpine';

/**
 Sample VM configuration with unsynced KVM guest changes.
 */
const SAMPLE_CONFIG = [
  '{',
  '  "name": "alpine",',
  '  "importedFrom": "/home/recorder/images/alpine-3.21-cloud.qcow2",',
  '  "importedAt": "2026-12-22T10:00:00.000Z",',
  '  "diskSizeBytes": 2147483648,',
  '  "boot": { "memory": "8G", "cpus": 8 },',
  '  "state": {',
  '    "lastBootHypervisor": "kvm",',
  '    "lastBootAt": "2026-12-22T12:00:00.000Z",',
  '    "synced": false,',
  '    "checksums": { "qcow2": "sha256:sample-qcow2", "vhdx": "sha256:sample-vhdx" }',
  '  }',
  '}',
  '',
].join('\n',);

/**
 Builds the sample `/sys/block/nbdN/size` files, all free.

 @returns sample files for every NBD device slot
 */
function sampleNbdSizes(): readonly ScenarioSampleFile[] {
  return Array.from(
    { length: NBD_DEVICE_COUNT, },
    function sizeFile(
      _,
      index,
    ): ScenarioSampleFile {
      return {
        path: `sample-sys-block/nbd${String(index,)}/size`,
        content: '0\n',
      };
    },
  );
}

/**
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'sync-changed-blocks',
  title: 'vmsync syncs changed blocks from a KVM boot overlay to the VHDX image',
  columns: 100,
  rows: 17,
  sampleFiles: [
    {
      path: '.bashrc',
      content: HOME_BASHRC,
    },
    {
      path: 'stand-in/vm-tools.ts',
      from: 'files/standin-vm-tools.ts',
    },
    ...sampleNbdSizes(),
    {
      path: `${VM_DIRECTORY}/vmsync.jsonc`,
      content: SAMPLE_CONFIG,
    },
    {
      path: `${VM_DIRECTORY}/base.qcow2`,
      content: [
        '# qemu-img (stand-in) sample qcow2 image',
        'invented sample disk image: alpine 3.21 cloud',
        '',
      ].join('\n',),
    },
    {
      path: `${VM_DIRECTORY}/base.vhdx`,
      content: [
        '# qemu-img (stand-in) sample vhdx image',
        'invented sample disk image: alpine 3.21 cloud',
        '',
      ].join('\n',),
    },
    {
      path: `${VM_DIRECTORY}/overlay.qcow2`,
      content: [
        '# qemu-img (stand-in) sample qcow2 overlay backed by /home/recorder/.local/share/vmsync/alpine/base.qcow2',
        'changed block: sample guest writes from the boot session',
        '',
      ].join('\n',),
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
      text: `head --lines=20 ${VM_DIRECTORY}/*`,
    },
    {
      kind: 'waitFor',
      text: 'changed block: sample guest writes from the boot session',
      label: 'sample VM files and overlay',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the sample VM files',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'vmsync sync alpine',
    },
    {
      kind: 'waitFor',
      text: 'synced "alpine" (overlay -> vhdx, 2 regions patched)',
      label: 'sync result',
      readingPauseMs: 1_800,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after sync',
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
