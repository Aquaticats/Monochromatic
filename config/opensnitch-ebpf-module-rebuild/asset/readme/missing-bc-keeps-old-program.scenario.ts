/**
 Records a manual rebuild that fails because `bc` is missing and leaves the old objects in place.

 The recorder checks every field when it loads this file, see
 `package/terminal-recording/recorder/README.md`.

 @module
 */

import type { Scenario, } from '@monochromatic-dev/terminal-recording-recorder/ts';

/**
 Invented kernel release the headers tree is installed for.
 */
const NEW_RELEASE = '42.0.0-1-cachyos';

/**
 Invented kernel release the installed objects still name.
 */
const OLD_RELEASE = '41.0.0-1-cachyos';

/**
 Shell start-up that fills the empty system folders with invented files before
 the first prompt.
 */
const BASHRC = [
  '# Invented shell start-up for the recording: fills the writable system folders',
  '# mounted for the rebuild before the first prompt.',
  'mkdir --parents /usr/lib/modules/42.0.0-1-cachyos/build/include/config /usr/lib/opensnitchd/ebpf /var/lib/opensnitch-ebpf-module-rebuild',
  String.raw`printf 'all:\n' > /usr/lib/modules/42.0.0-1-cachyos/build/Makefile`,
  String.raw`printf '42.0.0-1-cachyos\n' > /usr/lib/modules/42.0.0-1-cachyos/build/include/config/kernel.release`,
  String.raw`printf 'recipe_dir=/home/recorder/aur/opensnitch-ebpf-module-git\nbuild_user=recorder\n' > /var/lib/opensnitch-ebpf-module-rebuild/opensnitch-ebpf-module-rebuild.conf`,
  'for name in opensnitch.o opensnitch-procs.o opensnitch-dns.o; do',
  String.raw`  printf 'debug /usr/lib/modules/41.0.0-1-cachyos/build/include/linux/version.h\n' > "/usr/lib/opensnitchd/ebpf/$name"`,
  'done',
  '',
].join('\n',);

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
      path: '.bashrc',
      content: BASHRC,
    },
    {
      path: 'aur/opensnitch-ebpf-module-git/PKGBUILD',
      from: 'files/recipe-missing-bc-pkgbuild.txt',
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
      kind: 'waitForPrompt',
      label: 'first prompt',
    },
    {
      kind: 'type',
      text: 'bat /etc/opensnitch-ebpf-module-rebuild.conf',
    },
    {
      kind: 'waitFor',
      text: 'build_user=recorder',
    },
    {
      kind: 'type',
      text: 'bat /usr/lib/modules/*/build/Makefile',
    },
    {
      kind: 'waitFor',
      text: 'all:\r\n',
      label: 'headers Makefile line',
    },
    {
      kind: 'type',
      text: 'bat /usr/lib/modules/*/build/include/config/kernel.release',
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
      text: 'bat /usr/lib/opensnitchd/ebpf/*.o',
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
      inShell: {
        fish: 'echo status $status',
        pwsh: 'echo "status $LASTEXITCODE"',
      },
    },
    {
      kind: 'waitFor',
      text: 'status 1\r\n',
      label: 'exit status line',
    },
    {
      kind: 'type',
      text: 'bat /usr/lib/opensnitchd/ebpf/*.o',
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
