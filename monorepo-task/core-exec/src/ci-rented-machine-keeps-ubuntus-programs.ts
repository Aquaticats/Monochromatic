/**
 How a machine `mvm` rented comes to have what a machine of GitHub has, and nothing twice (doc/decision/ci-provider.md).

 `mvm` prepares its machines for a developer and brings programs of its own for that. Our crates' tests name Ubuntu's.

 Imports only `node:` modules and sibling files that do, because the step runs with a Node that has no package installed
 yet.

 @module
 */

import { runProgramOrEnd, } from './github-actions-step-support.ts';

/**
 The programs `mvm` links into `/usr/local/bin` although Ubuntu brings them too. A machine of GitHub has each of them once,
 and a program of ours that looks in the usual folders without a search path would find another version than its test.
 */
const PROGRAMS_THAT_ARE_THERE_TWICE = [
  'crun',
  'fuse-overlayfs',
  'fusermount3',
  'git',
  'passt',
  'passt.avx2',
  'pasta',
  'pasta.avx2',
  'podman',
  'runc',
  'scp',
  'sftp',
  'ssh',
  'ssh-add',
  'ssh-agent',
  'ssh-keygen',
  'ssh-keyscan',
] as const;

/**
 The settings `mvm` places for the Podman it brings. Ubuntu's Podman would read them too, and start a helper that was
 built without the system's journal.
 */
const SETTINGS_OF_THE_OTHER_PODMAN = [
  'containers.conf',
  'policy.json',
  'registries.conf',
  'storage.conf',
] as const;

/**
 The folder with the helpers of the Podman `mvm` brings. Ubuntu's Podman looks there before it looks for its own.
 */
const HELPERS_OF_THE_OTHER_PODMAN = '/usr/local/lib/podman';

/**
 The one program of `mvm`'s that stays, in the place of Ubuntu's. GitHub's machines and Namespace's have git-lfs 3.8 from
 its makers' own package source. Ubuntu 26.04 has 3.7.1, which hangs once a server has refused a login, as the Git
 wrapper's tests showed on 2027-01-01.
 */
const NEWER_GIT_LFS = '/opt/mvm-dev-tools/git-lfs/git-lfs';

/**
 Where Ubuntu puts git-lfs.
 */
const UBUNTUS_GIT_LFS = '/usr/bin/git-lfs';

/**
 The setting with which Google's Ubuntu asks for packages built for newer processors. The source of the newer Git has none
 of those, so Git would stay as old as Ubuntu's own.
 */
const SETTING_FOR_NEWER_PROCESSORS = '/etc/apt/apt.conf.d/90arch-variant';

/**
 Takes away what `mvm` brought although Ubuntu has it too, before Ubuntu's packages are installed. `mvm` also puts its own
 Git in the place of `/usr/bin/git`, and Ubuntu's comes back there.

 @example
 ```ts
 await keepOnlyUbuntusPrograms();
 ```
 */
export async function keepOnlyUbuntusPrograms(): Promise<void> {
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'rm',
      '--force',
      '--recursive',
      '/usr/bin/git',
      HELPERS_OF_THE_OTHER_PODMAN,
      SETTING_FOR_NEWER_PROCESSORS,
      ...PROGRAMS_THAT_ARE_THERE_TWICE.map(function linkOf(program,) {
        return `/usr/local/bin/${program}`;
      },),
      ...SETTINGS_OF_THE_OTHER_PODMAN.map(function settingsOf(name,) {
        return `/etc/containers/${name}`;
      },),
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'dpkg-divert',
      '--local',
      '--rename',
      '--remove',
      '/usr/bin/git',
    ],
    cwd: process.cwd(),
  },);
  // A diversion keeps apt from putting its own file there later.
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'dpkg-divert',
      '--local',
      '--rename',
      '--add',
      UBUNTUS_GIT_LFS,
    ],
    cwd: process.cwd(),
  },);
  await runProgramOrEnd({
    file: 'sudo',
    args: [
      'ln',
      '--symbolic',
      '--force',
      NEWER_GIT_LFS,
      UBUNTUS_GIT_LFS,
    ],
    cwd: process.cwd(),
  },);
}
