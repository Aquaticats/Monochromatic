/**
 Records `vmsync import` copying an invented qcow2 disk image to qcow2 and
 vhdx and writing the VM configuration.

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
 What the recorder types and waits for.
 */
const scenario: Scenario = {
  name: 'import-an-image',
  title: 'vmsync imports an existing disk image',
  columns: 100,
  rows: 18,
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
      path: 'images/alpine-3.21-cloud.qcow2',
      content: [
        'invented sample disk image: alpine 3.21 cloud',
        '# 2 GiB UEFI disk with an EFI System Partition',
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
      text: 'cat images/alpine-3.21-cloud.qcow2',
    },
    {
      kind: 'waitFor',
      text: '2 GiB UEFI disk with an EFI System Partition',
      label: 'sample image contents',
      readingPauseMs: 700,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after the sample image',
      readingPauseMs: 300,
    },
    {
      kind: 'type',
      text: 'vmsync import images/alpine-3.21-cloud.qcow2 --name alpine',
    },
    {
      kind: 'waitFor',
      text: 'imported "alpine" (qcow2 -> qcow2 + vhdx)',
      label: 'import result',
      readingPauseMs: 1_800,
    },
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'prompt after import',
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
