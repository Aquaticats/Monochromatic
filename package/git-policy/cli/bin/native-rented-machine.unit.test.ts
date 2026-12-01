/**
 What one round's command line asks a rented machine for, and the few decisions a call makes off the machine.

 The command line is read here the way `mvm` reads its own (`--backend <kind>` anywhere after the action, or
 `MVM_BACKEND`), so a round may spell the backend either way and the machine's name is what follows the action. The
 rest of this file's subjects are the answers a call makes before it reaches a machine: the worktree-relative names the
 snapshot is written from, the `tar` words that write it, the deletion line an interrupted call prints, and the
 preparation's own text with the two releases it installs.
 */
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  ACTION_TIMEOUT_MS,
  main,
  rentedOptionsOf,
  RENTED_STEPS,
} from './native-rented-machine.ts';
import {
  announceTheMachineOnInterrupt,
  deleteRequestOf,
} from './native-rented-machine-interrupt-notice.ts';
import {
  repositoryRootEntries,
  snapshotEntryNames,
  snapshotTarWordsOf,
} from './native-rented-machine-worktree-snapshot.ts';
import {
  RENTED_MEMORY_SAMPLES_FILE,
  RENTED_REPOSITORY_DIR,
} from './native-rented-machine-command.ts';
import { RentedMachineError, } from './native-rented-machine-error.ts';
import {
  NEXTEST_DOWNLOAD_URL,
  prepareScriptOf,
  RENTED_ACCOUNT_HOME,
  RENTED_BTRFS_IMAGE,
  RENTED_BTRFS_IMAGE_SIZE,
  RENTED_BTRFS_ROOT,
  RENTED_GIT_LFS_RELEASE,
  RENTED_GIT_LFS_PREFIX,
  RENTED_GIT_LFS_TARBALL_SHA256,
  RENTED_GIT_LFS_TARBALL_URL,
  RENTED_GIT_PREFIX,
  RENTED_GIT_RELEASE,
  RENTED_GIT_TARBALL_SHA256,
  RENTED_GIT_TARBALL_URL,
  RENTED_MACHINE_PACKAGES,
  RENTED_OPENSSH_PREFIX,
  RENTED_OPENSSH_PRIVSEP_PATH,
  RENTED_OPENSSH_RELEASE,
  RENTED_OPENSSH_TARBALL_SHA256,
  RENTED_OPENSSH_TARBALL_URL,
  RENTED_PNPM_PREFIX,
  RUSTUP_INIT_RELEASE,
  RUSTUP_INIT_SHA256,
  RUSTUP_INIT_URL,
} from './native-rented-machine-prepare.ts';

/**
 The ZFS guest recipe this package borrows a machine's creation and removal from, whose own rustup release this
 preparation copies.
 */
const zfsGuestRecipePath = join(
  import.meta.dirname,
  '..',
  '..',
  '..',
  'zfs',
  'request-to-openzfs-kernel-device',
  'e2e',
  'run-fixture.ts',
);

/**
 The two releases a case's preparation installs, read from this repository's own lock by every call.
 */
const FIXTURE_PINS = {
  rust: 'nightly-2026-11-30',
  nextest: '0.9.152',
  pnpm: {
    release: '12.23.0',
    tarballUrl:
      'https://github.com/pnpm/pnpm/releases/download/v12.23.0/pnpm-linux-x64.tar.gz',
    tarballSha256: 'b515e29f2ac1adc0fbe63173414a6682827baff24f17e7ad3476821bdef236ac',
  },
} as const;

await describe({
  name: '',
  children: [
    //region The command line

    describe({
      name: rentedOptionsOf.name,
      children: [
        it({
          name: 'reads the action and the machine\'s name',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['check', 'zh-r1',], },),).toEqual({
              step: 'check',
              name: 'zh-r1',
              filterWords: [],
            },);
          },
        },),
        it({
          name: 'takes the backend word out wherever it stands',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['test', '--backend', 'ovh', 'zh-r1',], },),).toEqual({
              step: 'test',
              name: 'zh-r1',
              filterWords: [],
            },);
            expect(rentedOptionsOf({ argv: ['test', 'zh-r1', '--backend', 'ovh',], },),).toEqual({
              step: 'test',
              name: 'zh-r1',
              filterWords: [],
            },);
          },
        },),
        it({
          name: 'keeps every word after a test\'s name as a filter',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['test', 'zh-r1', 'worktree_clone', 'a b',], },),).toEqual({
              step: 'test',
              name: 'zh-r1',
              filterWords: [
                'worktree_clone',
                'a b',
              ],
            },);
          },
        },),
        it({
          name: 'keeps every word after a binary test\'s name as a filter',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['test-binary', 'zh-r1', 'worktree_removal', 'a b',], },),).toEqual({
              step: 'test-binary',
              name: 'zh-r1',
              filterWords: [
                'worktree_removal',
                'a b',
              ],
            },);
          },
        },),
        it({
          name: 'reads a word that only looks like the backend flag as a filter',
          fn: async () => {
            expect(rentedOptionsOf({ argv: ['test', 'zh-r1', '--setminus',], },),).toEqual({
              step: 'test',
              name: 'zh-r1',
              filterWords: ['--setminus',],
            },);
          },
        },),
        ...(['nonsense', '',]).map(function mapped(word,) {
          return it({
            name: `refuses '${word}' as an action`,
            fn: async () => {
              expect(function reads(): void {
                rentedOptionsOf({ argv: [word, 'zh-r1',], },);
              },).toThrow(RentedMachineError,);
            },
          },);
        },),
        it({
          name: 'refuses a call that names no machine',
          fn: async () => {
            /**
             The refusal this case reads, absent when the line was read.
             */
            let caught: unknown;
            try {
              rentedOptionsOf({ argv: ['check',], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain('no machine named',);
            expect((caught as Error).message,).toContain('native:rented:check',);
          },
        },),
        it({
          name: 'refuses a word after an action that takes none',
          fn: async () => {
            /**
             The refusal this case reads, absent when the line was read.
             */
            let caught: unknown;
            try {
              rentedOptionsOf({ argv: ['clippy', 'zh-r1', 'stray',], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain("takes no words after the machine's name",);
          },
        },),
        it({
          name: 'refuses a destroy that names its machine and then a word',
          fn: async () => {
            /**
             The refusal this case reads, absent when the line was read.
             */
            let caught: unknown;
            try {
              rentedOptionsOf({ argv: ['destroy', 'zh-r1', 'stray',], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain("takes no words after the machine's name",);
          },
        },),
        it({
          name: 'names every step it runs, and nothing else',
          fn: async () => {
            expect(RENTED_STEPS,).toEqual([
              'check',
              'clippy',
              'test',
              'test-binary',
              'destroy',
            ],);
          },
        },),
      ],
    },),

    //endregion The command line

    //region Where the machine stands

    describe({
      name: deleteRequestOf.name,
      children: [
        it({
          name: 'spells the deletion with the machine\'s own backend words',
          fn: async () => {
            expect(deleteRequestOf({
              name: 'zh-r1',
              removeWords: [
                '--backend',
                'ovh',
              ],
            },),).toBe('mvm --backend ovh destroy zh-r1',);
          },
        },),
        it({
          name: 'leaves out no word the backend was named by',
          fn: async () => {
            expect(deleteRequestOf({
              name: 'zh-r1',
              removeWords: [
                '--backend',
                'libvirt',
              ],
            },),).toBe('mvm --backend libvirt destroy zh-r1',);
          },
        },),
      ],
    },),

    describe({
      name: announceTheMachineOnInterrupt.name,
      children: [
        it({
          name: 'takes its watch away when the call has ended',
          fn: async () => {
            /**
             The signal listeners this case counts, before and after the watch is asked for.
             */
            const before = process.listenerCount('SIGINT',);

            /**
             One scope that keeps the watch and ends it as the scope ends.
             */
            function withinTheWatch(): void {
              using _watch = announceTheMachineOnInterrupt({
                name: 'zh-r1',
                removeWords: [
                  '--backend',
                  'ovh',
                ],
              },);
              expect(process.listenerCount('SIGINT',),).toBe(before + 1,);
            }

            withinTheWatch();
            expect(process.listenerCount('SIGINT',),).toBe(before,);
          },
        },),
      ],
    },),

    //endregion Where the machine stands

    //region The worktree's snapshot

    describe({
      name: snapshotEntryNames.name,
      children: [
        it({
          name: 'names each entry below the worktree it sits in',
          fn: async () => {
            expect(snapshotEntryNames({
              root: '/work',
              entries: [
                {
                  from: '/work/package/git-policy/cli/Cargo.toml',
                  to: '/work/package/git-policy/cli/Cargo.toml',
                },
                {
                  from: '/work/package/zfs/request-to-openzfs-kernel-device/src',
                  to: '/work/package/zfs/request-to-openzfs-kernel-device/src',
                },
              ],
            },),).toEqual([
              'package/git-policy/cli/Cargo.toml',
              'package/zfs/request-to-openzfs-kernel-device/src',
            ],);
          },
        },),
        it({
          name: 'refuses an entry outside the worktree',
          fn: async () => {
            /**
             The refusal this case reads, absent when the names were made.
             */
            let caught: unknown;
            try {
              snapshotEntryNames({
                root: '/work',
                entries: [{
                  from: '/other/package/git-policy/cli/Cargo.toml',
                  to: '/work/package/git-policy/cli/Cargo.toml',
                },],
              },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(RentedMachineError,);
            expect((caught as Error).message,).toContain('is not inside the worktree',);
          },
        },),
      ],
    },),

    describe({
      name: repositoryRootEntries.name,
      children: [
        it({
          name: 'copies the settings file the crate\'s configuration controls read, and the root clippy.toml',
          fn: async () => {
            /**
             The root the entries are named below, which is this worktree.
             */
            const root = join(
              import.meta.dirname,
              '..',
              '..',
              '..',
              '..',
            );
            /**
             The names the entries give, which the archive is written from.
             */
            const names = snapshotEntryNames({
              root,
              entries: await repositoryRootEntries({ root, },),
            },);
            expect(names,).toEqual([
              'clippy.toml',
              'monochromatic-git-policy-cli.config.jsonc',
            ],);
          },
        },),
      ],
    },),

    describe({
      name: snapshotTarWordsOf.name,
      children: [
        it({
          name: 'reads the names out of the worktree itself, which keeps every modification time',
          fn: async () => {
            expect(snapshotTarWordsOf({
              archivePath: '/logs/subject.tar.gz',
              listPath: '/logs/snapshot-files.txt',
              root: '/work',
            },),).toEqual([
              '--create',
              '--gzip',
              '--file',
              '/logs/subject.tar.gz',
              '--directory',
              '/work',
              '--files-from',
              '/logs/snapshot-files.txt',
            ],);
          },
        },),
      ],
    },),

    //endregion The worktree's snapshot

    //region The preparation

    describe({
      name: prepareScriptOf.name,
      children: [
        it({
          name: 'names the SSH programs a real SSH question needs',
          fn: async () => {
            // A throwaway `sshd` is what the terminal controls ask a real SSH question of, and its own release comes
            // from the packages below; a machine without it fails those controls, naming the program.
            expect(RENTED_MACHINE_PACKAGES,).toContain('openssh-client',);
            expect(RENTED_MACHINE_PACKAGES,).toContain('openssh-server',);
          },
        },),
        it({
          name: 'asks for every package the crate\'s build and its controls need',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`for package in ${RENTED_MACHINE_PACKAGES.join(' ',)}; do`,);
            expect(script,).toContain('dpkg-query --list "$package"',);
            expect(script,).toContain("grep --quiet '^ii'",);
          },
        },),
        it({
          name: 'installs the toolchain and the runner this repository pins',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`rustup toolchain install ${FIXTURE_PINS.rust} --profile minimal --component clippy`,);
            expect(script,).toContain(`rustup default ${FIXTURE_PINS.rust}`,);
            expect(script,).toContain(`${NEXTEST_DOWNLOAD_URL}/${FIXTURE_PINS.nextest}/linux`,);
          },
        },),
        it({
          name: 'checks the install program against the digest the recipe checks it against',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`printf '%s  %s\\n' ${RUSTUP_INIT_SHA256} /root/rustup-init | sha256sum --check --strict -`,);
            expect(script,).toContain(RUSTUP_INIT_URL,);
          },
        },),
        it({
          name: 'builds the Git release the crate\'s fixtures need, checked against its published digest',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(RENTED_GIT_TARBALL_URL,);
            expect(RENTED_GIT_TARBALL_URL.endsWith(`${RENTED_GIT_RELEASE}.tar.xz`,),).toBe(true,);
            expect(script,).toContain(`printf '%s  %s\\n' ${RENTED_GIT_TARBALL_SHA256} /root/git.tar.xz | sha256sum --check --strict -`,);
            expect(script,).toContain(`prefix=${RENTED_GIT_PREFIX}`,);
            expect(script,).toContain('NO_GETTEXT=1',);
            expect(script,).toContain(`export PATH=${RENTED_GIT_PREFIX}/bin:$PATH`,);
          },
        },),
        it({
          name: 'gives /usr/bin/git the built release as one file, so the executable a command runs is the path the fixtures name',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`if test -L /usr/bin/git || ! test /usr/bin/git -ef ${RENTED_GIT_PREFIX}/bin/git; then`,);
            expect(script,).toContain(`  ln --force ${RENTED_GIT_PREFIX}/bin/git /usr/bin/git`,);
            // A link would leave `/proc/<pid>/exe` naming the release under `/opt`, which is not the path a fixture
            // compares the running Git with; the hard link makes the two one file.
            expect(script,).not.toContain(`ln --force --symbolic ${RENTED_GIT_PREFIX}/bin/git /usr/bin/git`,);
          },
        },),
        it({
          name: 'installs the git-lfs release the gate image carries, checked against the digest its own release publishes',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(RENTED_GIT_LFS_TARBALL_URL,);
            expect(RENTED_GIT_LFS_TARBALL_URL.endsWith(`v${RENTED_GIT_LFS_RELEASE}/git-lfs-linux-amd64-v${RENTED_GIT_LFS_RELEASE}.tar.gz`,),).toBe(true,);
            expect(script,).toContain(`printf '%s  %s\\n' ${RENTED_GIT_LFS_TARBALL_SHA256} /root/git-lfs.tar.gz | sha256sum --check --strict -`,);
            expect(script,).toContain(`if test ! -x ${RENTED_GIT_LFS_PREFIX}/git-lfs; then`,);
            expect(script,).toContain(`install --mode=0755 /root/git-lfs-${RENTED_GIT_LFS_RELEASE}/git-lfs ${RENTED_GIT_LFS_PREFIX}/git-lfs`,);
            expect(script,).toContain(`ln --force --symbolic ${RENTED_GIT_LFS_PREFIX}/git-lfs /usr/bin/git-lfs`,);
            expect(script,).toContain('git-lfs --version',);
          },
        },),
        it({
          name: 'installs the pnpm release this repository\'s lock names, checked against the digest that lock records',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(FIXTURE_PINS.pnpm.tarballUrl,);
            expect(script,).toContain(`printf '%s  %s\\n' ${FIXTURE_PINS.pnpm.tarballSha256} /root/pnpm.tar.gz | sha256sum --check --strict -`,);
            expect(script,).toContain(`if test ! -x ${RENTED_PNPM_PREFIX}/pnpm; then`,);
            expect(script,).toContain(`ln --force --symbolic ${RENTED_PNPM_PREFIX}/pnpm /usr/local/bin/pnpm`,);
            expect(script,).toContain('pnpm --version',);
          },
        },),
        it({
          name: 'builds the SSH release the terminal controls outgrow, into a prefix of its own, checked against its published digest',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(RENTED_OPENSSH_TARBALL_URL,);
            expect(RENTED_OPENSSH_TARBALL_URL.endsWith(`${RENTED_OPENSSH_RELEASE}.tar.gz`,),).toBe(true,);
            expect(script,).toContain(`printf '%s  %s\\n' ${RENTED_OPENSSH_TARBALL_SHA256} /root/openssh.tar.gz | sha256sum --check --strict -`,);
            expect(script,).toContain(`if test ! -x ${RENTED_OPENSSH_PREFIX}/sbin/sshd; then`,);
            expect(script,).toContain(`prefix=${RENTED_OPENSSH_PREFIX}`,);
            // The privilege separation directory is inside the prefix, so the install writes nothing of the machine's own.
            expect(script,).toContain(`--with-privsep-path=${RENTED_OPENSSH_PRIVSEP_PATH}`,);
            expect(RENTED_OPENSSH_PRIVSEP_PATH.startsWith(`${RENTED_OPENSSH_PREFIX}/`,),).toBe(true,);
            // The release's own target without `host-key` and `check-config`: the controls make their own host key.
            expect(script,).toContain('make install-nokeys',);
          },
        },),
        it({
          name: 'never writes the machine\'s own sshd, its configuration, its host keys or its unit',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            /**
             The script's lines that name the path the machine's own SSH starts for every connection.
             */
            const linesNamingIt = script.split('\n',)
              .filter(function namesThePath(line: string,): boolean {
                return line.includes('/usr/sbin/sshd',);
              },);
            // The one line that names it only prints its version: a link or a copy over it is what left two machines
            // answering no SSH, because `ssh.socket` starts that path for every connection rather than keeping a
            // listener of its own.
            expect(linesNamingIt,).toEqual(['/usr/sbin/sshd -V',],);
            expect(script,).not.toContain('/etc/ssh',);
            expect(script,).not.toContain('ssh-keygen',);
            expect(script,).not.toContain('ssh.socket',);
            expect(script,).not.toContain('ssh.service',);
          },
        },),
        it({
          name: 'writes every deletion and every folder it makes as a literal path',
          fn: async () => {
            /**
             The script's lines that delete or make something.
             */
            const lines = prepareScriptOf({ pins: FIXTURE_PINS, },)
              .split('\n',)
              .filter(function deletesOrMakes(line: string,): boolean {
                return line.startsWith('rm ',) || line.startsWith('mkdir ',);
              },);
            expect(lines.length,).toBeGreaterThan(0,);
            for (const line of lines)
              expect(line,).not.toContain('$',);
          },
        },),
        it({
          name: 'gives the crate a btrfs fixture root and the user namespace its controls ask for',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`if ! mountpoint --quiet ${RENTED_BTRFS_ROOT}; then`,);
            expect(script,).toContain(`truncate --size=${RENTED_BTRFS_IMAGE_SIZE} ${RENTED_BTRFS_IMAGE}`,);
            expect(script,).toContain(`mkfs.btrfs --quiet ${RENTED_BTRFS_IMAGE}`,);
            expect(script,).toContain(`mount --options=loop,user_subvol_rm_allowed ${RENTED_BTRFS_IMAGE} ${RENTED_BTRFS_ROOT}`,);
            expect(script,).toContain(RENTED_MACHINE_PACKAGES.includes('btrfs-progs',),);
            expect(script,).toContain('sysctl --quiet --write kernel.apparmor_restrict_unprivileged_userns=0',);
            expect(script,).toContain('ln --force --symbolic /bin/bash /bin/sh',);
          },
        },),
        it({
          name: 'does the whole preparation only where it is missing',
          fn: async () => {
            /**
             The preparation's whole text.
             */
            const script = prepareScriptOf({ pins: FIXTURE_PINS, },);
            expect(script,).toContain(`if test ! -x ${RENTED_ACCOUNT_HOME}/.cargo/bin/rustup; then`,);
            expect(script,).toContain(`if test ! -x ${RENTED_ACCOUNT_HOME}/.cargo/bin/cargo-nextest; then`,);
            expect(script,).toContain(`--directory ${RENTED_ACCOUNT_HOME}/.cargo/bin`,);
            expect(script,).toContain('if test "$missing_packages" != \'\'; then',);
          },
        },),
      ],
    },),

    describe({
      name: 'the rustup release this preparation installs',
      children: [
        it({
          name: 'is the release the ZFS guest recipe downloads',
          fn: async () => {
            /**
             The recipe's own text.
             */
            const recipe = await readFile(
              zfsGuestRecipePath,
              'utf8',
            );
            expect(recipe,).toContain(`const RUSTUP_VERSION = '${RUSTUP_INIT_RELEASE}';`,);
            expect(recipe,).toContain(`const RUSTUP_INIT_SHA256 = '${RUSTUP_INIT_SHA256}';`,);
            expect(recipe,).toContain(`\`https://static.rust-lang.org/rustup/archive/\${RUSTUP_VERSION}/x86_64-unknown-linux-gnu/rustup-init\``,);
          },
        },),
      ],
    },),

    //endregion The preparation

    //region What a call keeps

    describe({
      name: 'a call\'s own bounds and folders',
      children: [
        it({
          name: 'keeps the crate\'s build folder beside the tree it replaces',
          fn: async () => {
            expect(RENTED_REPOSITORY_DIR,).not.toBe(RENTED_MEMORY_SAMPLES_FILE,);
            expect(RENTED_REPOSITORY_DIR,).toContain('/repository',);
            expect(RENTED_MEMORY_SAMPLES_FILE,).toContain('/meminfo-used-mib',);
          },
        },),
        it({
          name: 'gives one action the bound this crate\'s guest build is given',
          fn: async () => {
            expect(ACTION_TIMEOUT_MS,).toBe(2_400_000,);
          },
        },),
      ],
    },),

    //endregion What a call keeps

    //region A call reads its backend before anything else

    describe({
      name: main.name,
      children: [
        it({
          name: 'refuses a backend it cannot drive before anything reaches a provider',
          fn: async () => {
            /**
             The refusal this case reads, absent when the call went on.
             */
            let caught: unknown;
            try {
              await main({ argv: ['destroy', '--backend', 'nonsense', 'zh-r1',], },);
            }
            catch (error) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain("unknown backend 'nonsense'",);
          },
        },),
      ],
    },),

    //endregion A call reads its backend before anything else
  ],
},);
