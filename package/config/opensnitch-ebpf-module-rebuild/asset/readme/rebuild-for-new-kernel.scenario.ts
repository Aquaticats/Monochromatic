/**
 Records a manual rebuild for an invented kernel release, then a second run that builds nothing.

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
 Invented kernel release the headers tree is installed for.
 */
const NEW_RELEASE = '42.0.0-1-cachyos';

/**
 Invented kernel release the installed objects name before the rebuild.
 */
const OLD_RELEASE = '41.0.0-1-cachyos';

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'rebuild-for-new-kernel',
  title: 'opensnitch-ebpf-module-rebuild builds and installs for a new kernel release',
  columns: 100,
  rows: 18,
  sampleFiles: [
    {
      path: '.bashrc',
      from: 'files/system-setup-bashrc.txt',
    },
    {
      path: 'aur/opensnitch-ebpf-module-git/PKGBUILD',
      from: 'files/recipe-pkgbuild.txt',
    },
  ],
  container: {
    writableFolders: [
      '/usr/lib/modules',
      '/usr/lib/opensnitchd/ebpf',
      '/var/log',
      '/run',
      '/var/lib/opensnitch-ebpf-module-rebuild',
    ],
  },
  steps: [
    {
      kind: 'waitFor',
      text: PROMPT,
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'cat /etc/opensnitch-ebpf-module-rebuild.conf',
    },
    {
      kind: 'waitFor',
      text: 'build_user=recorder',
    },
    {
      kind: 'type',
      text: 'cat /usr/lib/modules/*/build/Makefile',
    },
    {
      kind: 'waitFor',
      text: 'all:\r\n',
      label: 'headers Makefile line',
    },
    {
      kind: 'type',
      text: 'cat /usr/lib/modules/*/build/include/config/kernel.release',
    },
    {
      kind: 'waitFor',
      text: `${NEW_RELEASE}\r\n`,
      label: 'headers release line',
    },
    {
      kind: 'type',
      text: 'head --lines=11 aur/opensnitch-ebpf-module-git/PKGBUILD',
    },
    {
      kind: 'waitFor',
      text: 'release="$(uname -r)"',
    },
    {
      kind: 'type',
      text: 'cat /usr/lib/opensnitchd/ebpf/*.o',
    },
    {
      kind: 'waitFor',
      text: `debug /usr/lib/modules/${OLD_RELEASE}/build/include/linux/version.h`,
    },
    {
      kind: 'type',
      text: 'sudo opensnitch-ebpf-module-rebuild --release 42.0.0-1-cachyos',
    },
    {
      kind: 'waitFor',
      text: `OpenSnitch kernel program was rebuilt against the headers of kernel ${NEW_RELEASE} and installed.`,
    },
    {
      kind: 'type',
      text: 'cat /usr/lib/opensnitchd/ebpf/*.o',
    },
    {
      kind: 'waitFor',
      text: `debug /usr/lib/modules/${NEW_RELEASE}/build/include/linux/version.h`,
    },
    {
      kind: 'type',
      text: 'sudo opensnitch-ebpf-module-rebuild --release 42.0.0-1-cachyos',
    },
    {
      kind: 'waitFor',
      text: `OpenSnitch kernel program is already built for kernel ${NEW_RELEASE}; nothing was built.`,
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
