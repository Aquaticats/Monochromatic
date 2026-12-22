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
 Marker a stand-in object built against one headers tree carries.

 @param release - invented kernel release

 @returns the object file's text
 */
function objectText(release: string,): string {
  return `debug /usr/lib/modules/${release}/build/include/linux/version.h\n`;
}

/**
 Text of an old installed object.
 */
const OLD_OBJECT = objectText(OLD_RELEASE,);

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
  name: 'rebuild-for-new-kernel',
  title: 'opensnitch-ebpf-module-rebuild builds and installs for a new kernel release',
  columns: 100,
  rows: 18,
  sampleFiles: [
    {
      path: 'aur/opensnitch-ebpf-module-git/PKGBUILD',
      from: 'files/recipe-pkgbuild.txt',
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
      text: 'cat aur/opensnitch-ebpf-module-git/PKGBUILD',
    },
    {
      kind: 'waitFor',
      text: 'install -Dm644 object.txt "$pkgdir/usr/lib/opensnitchd/ebpf/opensnitch-dns.o"',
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
