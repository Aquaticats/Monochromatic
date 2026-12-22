/**
 Records a manual rebuild that fails because `bc` is missing and leaves the old objects in place.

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
 Invented kernel release the installed objects still name.
 */
const OLD_RELEASE = '41.0.0-1-cachyos';

/**
 Text of an old installed object.
 */
const OLD_OBJECT =
  `debug /usr/lib/modules/${OLD_RELEASE}/build/include/linux/version.h\n`;

/**
 System paths the program reads and writes, with the stand-in installed objects.
 */
const SYSTEM_PATHS = [
  {
    path: '/etc/opensnitch-ebpf-module-rebuild.conf',
    content: [
      'recipe_dir=/home/recorder/aur/opensnitch-ebpf-module-git',
      'build_user=recorder',
      '',
    ].join('\n',),
  },
  {
    path: `/usr/lib/modules/${NEW_RELEASE}/build/Makefile`,
    content: 'all:\n',
  },
  {
    path: `/usr/lib/modules/${NEW_RELEASE}/build/include/config/kernel.release`,
    content: `${NEW_RELEASE}\n`,
  },
  {
    path: '/usr/lib/opensnitchd/ebpf',
    directory: true,
  },
  {
    path: '/usr/lib/opensnitchd/ebpf/opensnitch.o',
    content: OLD_OBJECT,
  },
  {
    path: '/usr/lib/opensnitchd/ebpf/opensnitch-procs.o',
    content: OLD_OBJECT,
  },
  {
    path: '/usr/lib/opensnitchd/ebpf/opensnitch-dns.o',
    content: OLD_OBJECT,
  },
  {
    path: '/var/log',
    directory: true,
  },
  {
    path: '/run',
    directory: true,
  },
];

/**
 What the recorder types, waits for and changes.
 */
const scenario: Scenario = {
  name: 'missing-bc-keeps-old-program',
  title: 'opensnitch-ebpf-module-rebuild names missing bc and keeps the installed objects',
  columns: 100,
  rows: 16,
  sampleFiles: [
    {
      path: 'aur/opensnitch-ebpf-module-git/PKGBUILD',
      from: 'files/recipe-missing-bc-pkgbuild.txt',
    },
  ],
  systemPaths: SYSTEM_PATHS,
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
      text: 'head --lines=6 aur/opensnitch-ebpf-module-git/PKGBUILD',
    },
    {
      kind: 'waitFor',
      text: "makedepends=('bc')",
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
      text: 'The build stopped because the program bc is missing.',
    },
    {
      kind: 'type',
      text: 'echo status $?',
    },
    {
      kind: 'waitFor',
      text: 'status 1\r\n',
      label: 'exit status line',
    },
    {
      kind: 'type',
      text: 'cat /usr/lib/opensnitchd/ebpf/*.o',
    },
    {
      kind: 'waitFor',
      text: `debug /usr/lib/modules/${OLD_RELEASE}/build/include/linux/version.h`,
      label: 'old object markers after the failed rebuild',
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
