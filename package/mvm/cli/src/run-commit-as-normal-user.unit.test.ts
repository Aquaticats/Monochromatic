/**
 Controls for `mvm run-commit --as-normal-user`: the parser reads the option,
 the guest scripts prepare and use a normal account that can use `sudo`
 without a password while the default stays root, and a place whose command is
 not a root command refuses before any machine is made.

 @module
 */

import {
  execFileSync,
  spawnSync,
} from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  mkdtempDisposable,
  readFile,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { parseSync, } from '@optique/core/parser';

import {
  attemptsThatCanRunAsNormalUser,
  parser,
  runCommitCommandScriptOf,
  runCommitScriptOf,
  runCommitSetupScriptOf,
  type RunCommitAttempt,
} from '../dist/final/node/index.mjs';
import { copyGitRepository, } from './fixture.git-repository.ts';
import { gitFixture, } from './fixture.pushed-commit.ts';
import { installGuestSyncStandIn, } from './fixture.guest-sync-stand-in.ts';
import { createSandbox, runCli, } from './fixture.cli-harness.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
} from './backend/beam/fixture.beam-world.ts';
import { it, } from './fixture.test-limits.ts';

/**
 A source commit the script builders expect.
 */
const SOURCE = {
  commit: 'a'.repeat(40,),
  remoteUrl: 'https://example.invalid/owner/repo.git',
} as const;

/**
 Installs a stand-in `runuser` under a fixture home that runs the command it is
 given, so the command script can run on this computer without root.

 @param home - fixture home whose `.local/bin` is first on the script's PATH
 */
async function installRunuserStandIn(home: string,): Promise<void> {
  /**
   Folder the command script puts first on PATH.
   */
  const bin = join(
    home,
    '.local',
    'bin',
  );
  await mkdir(bin, { recursive: true, },);
  await writeFile(
    join(bin, 'runuser',),
    [
      '#!/bin/sh',
      'while [ "$1" != "--" ]; do shift; done',
      'shift',
      'exec "$@"',
      '',
    ].join('\n',),
    { mode: 0o755, },
  );
}

/**
 Moves the guest script's fixed root paths under a throwaway image root, so the
 script touches only that folder.

 @param script - guest shell script text

 @param root - throwaway image root

 @returns script text with those paths under the root

 @example
 ```ts
 moveGuestPathsUnderRoot('chown ubuntu:ubuntu /opt/mvm-dev-tools', '/tmp/root');
 ```
 */
function moveGuestPathsUnderRoot(script: string, root: string,): string {
  /**
   Guest absolute paths the script uses outside the checkout and host fixtures.
   */
  const guestPaths = ['/home/ubuntu', '/opt/mvm-dev-tools', '/run/systemd/system', '/etc', '/tmp',];
  let moved = '';
  let index = 0;
  while (index < script.length) {
    if (script.startsWith(root, index)) {
      moved += root;
      index += root.length;
      for (const path of guestPaths) {
        if (!script.startsWith(path, index))
          continue;
        moved += path;
        index += path.length;
        break;
      }
      continue;
    }
    // The scratch folder of the machine that runs this test stays where it is: the pushed fixture repository lies in it. On
    // a rented machine that folder is below `/home/ubuntu` too, and was moved away with the guest's own paths.
    if (script.startsWith(`${scratchRoot()}/`, index)) {
      moved += scratchRoot();
      index += scratchRoot().length;
      continue;
    }
    /**
     Guest path starting at this position, when one does.
     */
    let found = '';
    for (const path of guestPaths) {
      if (script.startsWith(path, index)) {
        found = path;
        break;
      }
    }
    if (found === '') {
      moved += script.charAt(index,);
      index += 1;
      continue;
    }
    moved += `${root}${found}`;
    index += found.length;
  }
  return moved;
}

/**
 Commits a symbolic link into the pushed fixture and answers the new commit.

 @param fixture - pushed fixture checkout

 @param path - path of the link inside the checkout

 @param target - folder the link points at

 @returns the new pushed commit hash

 @example
 ```ts
 await commitSymlinkInFixture({ fixture, path: 'node_modules/pkg', target: '/store/pkg' });
 ```
 */
async function commitSymlinkInFixture({
  fixture,
  path,
  target,
}: {
  readonly fixture: Awaited<ReturnType<typeof gitFixture>>;
  readonly path: string;
  readonly target: string;
},): Promise<string> {
  /**
   Environment in which the fixture commits without the wrapper.
   */
  const env = {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: fixture.root,
  };
  /**
   Host path of the link.
   */
  const linkPath = join(fixture.work, path,);
  await mkdir(dirname(linkPath,), { recursive: true, },);
  await symlink(target, linkPath, 'dir',);
  execFileSync(standingGitProgram, ['-C', fixture.work, 'add', '--', path,], { env, },);
  execFileSync(standingGitProgram, ['-C', fixture.work, 'commit', '--quiet', '--message', 'link', '--', path,], { env, },);
  execFileSync(standingGitProgram, ['-C', fixture.work, 'push', '--quiet', fixture.bare, 'HEAD:refs/heads/main',], { env, },);
  return execFileSync(standingGitProgram, ['-C', fixture.work, 'rev-parse', 'HEAD',], { encoding: 'utf8', env, },).trim();
}

/**
 Installs the stand-ins a guest script needs to run in a throwaway root
 without root privileges, including a `chown` that makes `ubuntu` paths
 writable and a `pnpm` that answers one store path.

 @param chownLog - file recording every path the stand-in chown gives to the account

 @param guestHome - throwaway root's home folder

 @param pnpmCalls - file recording every call the stand-in pnpm receives

 @param pnpmStore - store path the stand-in pnpm answers

 @param loginctlCalls - file recording every call the stand-in loginctl receives

 @param systemctlCalls - file recording every call the stand-in systemctl receives
 */
async function installThrowawayRootStandIns({
  chownLog,
  guestHome,
  loginctlCalls,
  pnpmCalls,
  pnpmStore,
  systemctlCalls,
}: {
  readonly chownLog: string;
  readonly guestHome: string;
  readonly loginctlCalls: string;
  readonly pnpmCalls: string;
  readonly pnpmStore: string;
  readonly systemctlCalls: string;
},): Promise<void> {
  await installRunuserStandIn(guestHome,);
  /**
   Folder the guest script's PATH puts first.
   */
  const bin = join(guestHome, '.local', 'bin',);
  await writeFile(join(bin, 'useradd',), '#!/bin/sh\nexit 0\n', { mode: 0o755, },);
  await writeFile(
    join(bin, 'id',),
    [
      '#!/bin/sh',
      'if [ "$1" = ubuntu ]; then exit 0; fi',
      `if [ "$1" = --user ] && [ "$2" = ubuntu ]; then printf '%s\\n' 4242; exit 0; fi`,
      'exec /usr/bin/id "$@"',
      '',
    ].join('\n',),
    { mode: 0o755, },
  );
  await writeFile(
    join(bin, 'chown',),
    [
      '#!/bin/sh',
      'while [ $# -gt 0 ]; do case "$1" in -*) shift ;; *) break ;; esac; done',
      'account="$1"; shift',
      'if [ "$account" != ubuntu:ubuntu ]; then exit 0; fi',
      'for path do',
      `  printf '%s\\n' "$path" >> '${chownLog}'`,
      '  if [ -L "$path" ]; then continue; fi',
      '  if [ -d "$path" ]; then chmod --recursive u+rwX "$path"; else chmod u+rw "$path"; fi',
      'done',
      '',
    ].join('\n',),
    { mode: 0o755, },
  );
  await writeFile(
    join(bin, 'pnpm',),
    [
      '#!/bin/sh',
      `printf '%s\\n' "$*" >> '${pnpmCalls}'`,
      `printf '%s\\n' '${pnpmStore}'`,
      '',
    ].join('\n',),
    { mode: 0o755, },
  );
  await writeFile(loginctlCalls, '',);
  await writeFile(systemctlCalls, '',);
  await writeFile(
    join(bin, 'loginctl',),
    [
      '#!/bin/sh',
      `printf '%s\\n' "$*" >> '${loginctlCalls}'`,
      'exit 0',
      '',
    ].join('\n',),
    { mode: 0o755, },
  );
  await writeFile(
    join(bin, 'systemctl',),
    [
      '#!/bin/sh',
      `printf '%s\\n' "$*" >> '${systemctlCalls}'`,
      'exit 0',
      '',
    ].join('\n',),
    { mode: 0o755, },
  );
}

await describe({
  name: 'run-commit --as-normal-user',
  children: [
    it({
      name: 'parses --as-normal-user and leaves it unset by default',
      fn: async () => {
        /**
         What the parser read with the flag.
         */
        const withFlag = parseSync(parser, ['run-commit', '--as-normal-user', '--', 'true',],);
        expect(withFlag.success,).toBe(true,);
        expect(withFlag.success ? withFlag.value : undefined,).toMatchObject({
          asNormalUser: true,
          cmd: 'runCommit',
          words: ['true',],
        },);
        /**
         What the parser read without the flag.
         */
        const withoutFlag = parseSync(parser, ['run-commit', '--', 'true',],);
        expect(withoutFlag.success,).toBe(true,);
        expect(withoutFlag.success ? withoutFlag.value : undefined,).not.toHaveProperty('asNormalUser',);
      },
    },),
    it({
      name: 'prepares the account and gives it the checkout, home, Cargo and temporary folders while keeping root the default',
      fn: async () => {
        /**
         Repository folder the scripts check out.
         */
        const repositoryDir = '/root/mvm-run-commit/repository';
        /**
         Git configuration file of the run.
         */
        const gitConfigPath = '/root/.mvm/gitconfig';
        /**
         Setup script for the account.
         */
        const setup = runCommitSetupScriptOf({
          asNormalUser: true,
          gitConfigPath,
          repositoryDir,
          source: SOURCE,
        },);
        expect(setup,).toContain('useradd --create-home --shell /bin/bash ubuntu',);
        expect(setup,).toContain('ubuntu ALL=(ALL) NOPASSWD:ALL',);
        expect(setup,).toContain('/etc/sudoers.d/mvm-normal-user',);
        expect(setup,).toContain('chmod 0440 /etc/sudoers.d/mvm-normal-user',);
        expect(setup,).toContain('loginctl --no-ask-password enable-linger ubuntu',);
        expect(setup,).toContain('systemctl --no-ask-password start "user@$(id --user ubuntu).service"',);
        expect(setup,).toContain('no systemd user manager answers on this machine, so systemctl --user and systemd-run --user fail inside the command',);
        expect(setup,).toContain(`chmod a+rx '/root'`,);
        expect(setup,).toContain(`chown --recursive ubuntu:ubuntu '${repositoryDir}' '/home/ubuntu'`,);
        expect(setup,).toContain(`chown --recursive ubuntu:ubuntu '/root/.cargo'`,);
        expect(setup,).toContain(`chown ubuntu:ubuntu '/root/.mvm'`,);
        expect(setup,).toContain(`chown ubuntu:ubuntu '${gitConfigPath}'`,);
        expect(setup,).toContain(`chown ubuntu:ubuntu '/tmp'`,);
        /**
         One-shot script for the account.
         */
        const oneShot = runCommitScriptOf({
          asNormalUser: true,
          repositoryDir,
          source: SOURCE,
          words: ['true',],
        },);
        expect(oneShot,).toContain('useradd --create-home --shell /bin/bash ubuntu',);
        expect(oneShot,).toContain('ubuntu ALL=(ALL) NOPASSWD:ALL',);
        expect(oneShot,).toContain('loginctl --no-ask-password enable-linger ubuntu',);
        expect(oneShot,).toContain('systemctl --no-ask-password start "user@$(id --user ubuntu).service"',);
        expect(oneShot,).toContain(`chown --recursive ubuntu:ubuntu '${repositoryDir}' '/home/ubuntu'`,);
        expect(oneShot,).toContain(`chown ubuntu:ubuntu '/tmp'`,);
        /**
         Root default scripts.
         */
        const rootSetup = runCommitSetupScriptOf({ gitConfigPath, repositoryDir, source: SOURCE, },);
        const rootOneShot = runCommitScriptOf({ repositoryDir, source: SOURCE, words: ['true',], },);
        expect(rootSetup,).not.toContain('useradd',);
        expect(rootSetup,).not.toContain('sudoers.d',);
        expect(rootSetup,).not.toContain('ubuntu:ubuntu',);
        expect(rootSetup,).not.toContain('enable-linger',);
        expect(rootOneShot,).not.toContain('useradd',);
        expect(rootOneShot,).not.toContain('runuser',);
        expect(rootOneShot,).not.toContain('enable-linger',);
      },
    },),
    it({
      name: 'runs the command through runuser with the account home, user and logname',
      fn: async () => {
        /**
         Command script for the account.
         */
        const command = runCommitCommandScriptOf({
          asNormalUser: true,
          words: ['echo hi',],
        },);
        expect(command,).toContain('runuser --user ubuntu -- env HOME=/home/ubuntu USER=ubuntu LOGNAME=ubuntu PATH="$PATH" XDG_RUNTIME_DIR="/run/user/$(id --user ubuntu 2>/dev/null)" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$(id --user ubuntu 2>/dev/null)/bus" CARGO_HOME="$CARGO_HOME" RUSTUP_HOME="$RUSTUP_HOME" GIT_CONFIG_GLOBAL="$GIT_CONFIG_GLOBAL" GIT_CONFIG_NOSYSTEM="$GIT_CONFIG_NOSYSTEM" GIT_TERMINAL_PROMPT="$GIT_TERMINAL_PROMPT" GIT_LFS_SKIP_SMUDGE="$GIT_LFS_SKIP_SMUDGE" sh -c',);
        expect(command,).toContain(`sh -c 'echo hi'`,);
        /**
         Root default command script.
         */
        const rootCommand = runCommitCommandScriptOf({ words: ['echo hi',], },);
        expect(rootCommand,).not.toContain('runuser',);
        expect(rootCommand,).toContain('echo hi',);
        /**
         One-shot script for the account.
         */
        const oneShot = runCommitScriptOf({
          asNormalUser: true,
          source: SOURCE,
          words: ['echo hi',],
        },);
        expect(oneShot,).toContain('runuser --user ubuntu -- env HOME=/home/ubuntu USER=ubuntu LOGNAME=ubuntu PATH="$PATH" XDG_RUNTIME_DIR="/run/user/$(id --user ubuntu 2>/dev/null)" DBUS_SESSION_BUS_ADDRESS="unix:path=/run/user/$(id --user ubuntu 2>/dev/null)/bus" CARGO_HOME="$CARGO_HOME" RUSTUP_HOME="$RUSTUP_HOME" GIT_CONFIG_GLOBAL="$GIT_CONFIG_GLOBAL" GIT_CONFIG_NOSYSTEM="$GIT_CONFIG_NOSYSTEM" GIT_TERMINAL_PROMPT="$GIT_TERMINAL_PROMPT" GIT_LFS_SKIP_SMUDGE="$GIT_LFS_SKIP_SMUDGE" sh -c',);
        expect(oneShot,).toContain(`sh -c 'echo hi'`,);
      },
    },),
    it({
      name: 'keeps output, exit status, signals and a time-limited command through the account',
      fn: async () => {
        await using home = await mkdtempDisposable(join(scratchRoot(), 'mvm-normal-user-script-',),);
        await installRunuserStandIn(home.path,);
        await installGuestSyncStandIn({ home: home.path, },);
        /**
         Repository folder the command script enters.
         */
        const repositoryDir = join(home.path, 'repository',);
        await mkdir(repositoryDir, { recursive: true, },);
        /**
         Git configuration path under the fixture home.
         */
        const gitConfigPath = join(home.path, '.mvm', 'gitconfig',);
        /**
         Runs one command word through the command phase script.
         */
        function runCommand(word: string,) {
          /**
           Command script of the run.
           */
          const script = runCommitCommandScriptOf({
            asNormalUser: true,
            gitConfigPath,
            home: home.path,
            repositoryDir,
            words: [word,],
          },);
          return spawnSync('sh', ['-c', script,], {
            cwd: home.path,
            encoding: 'utf8',
            env: { HOME: home.path, PATH: process.env.PATH ?? '', },
          },);
        }
        /**
         Output, status, home, user and logname of a command that fails.
         */
        const printed = runCommand('echo out; exit 7',);
        expect(printed.status,).toBe(7,);
        expect(printed.stdout,).toBe('out\n',);
        expect(printed.stderr,).toBe('',);
        /**
         Home, user and logname printed before exit, checked in its own run.
         */
        const identity = runCommand(`printf '%s|%s|%s\\n' "$HOME" "$USER" "$LOGNAME"`,);
        expect(identity.status,).toBe(0,);
        expect(identity.stdout,).toBe('/home/ubuntu|ubuntu|ubuntu\n',);
        expect(identity.stderr,).toBe('',);
        /**
         Status of a command that kills itself with a signal.
         */
        const signalled = runCommand('kill -TERM $$',);
        expect(signalled.status,).toBe(143,);
        /**
         Output of a command ended by `timeout`, and the file it wrote first.
         */
        const timed = runCommand('timeout 0.2 sleep 3; echo after=$?; echo wrote > wrote.txt',);
        expect(timed.status,).toBe(0,);
        expect(timed.stdout,).toBe('after=124\n',);
        expect(timed.stderr,).toBe('',);
        expect(await readFile(join(repositoryDir, 'wrote.txt',), 'utf8',),).toBe('wrote\n',);
      },
    },),
    it({
      name: 'refuses a place whose command is not run as root before anything is created',
      fn: async () => {
        /**
         Offers that cannot run the command as the account.
         */
        const attempts = [
          {
            create: {},
            provider: 'podman',
            port: {
              kind: 'podman',
              normalUserRefusal: 'a container has no normal user account',
            },
          },
        ] as unknown as readonly RunCommitAttempt[];
        /**
         Why the offers were passed over.
         */
        const passovers: string[] = [];
        /**
         Sentences logged.
         */
        const logged: string[] = [];
        let caught: unknown;
        try {
          attemptsThatCanRunAsNormalUser({
            asNormalUser: true,
            attempts,
            notePassover: function note(reason: string,): void {
              passovers.push(reason,);
            },
            rl: {
              info: function info(line: string,): void {
                logged.push(line,);
              },
            },
          },);
        }
        catch (error: unknown) {
          caught = error;
        }
        expect(caught,).toBeInstanceOf(Error,);
        expect((caught as Error).message,).toBe('mvm run-commit --as-normal-user cannot run the command as a normal user on the podman backend: a container has no normal user account',);
        expect(passovers,).toEqual([],);
        expect(logged,).toEqual([],);
        /**
         A port whose command is root today stays in the list.
         */
        const supported = [
          {
            create: {},
            provider: 'beam',
            port: {
              kind: 'beam',
              runsCommandsAsRoot: true,
            },
          },
        ] as unknown as readonly RunCommitAttempt[];
        expect(attemptsThatCanRunAsNormalUser({
          asNormalUser: true,
          attempts: supported,
          notePassover: function notePassover() {},
          rl: { info: function info() {}, },
        },),).toEqual(supported,);
        /**
         A passed-over offer beside a working one says its sentence once.
         */
        const mixedLogged: string[] = [];
        const mixedPassovers: string[] = [];
        expect(attemptsThatCanRunAsNormalUser({
          asNormalUser: true,
          attempts: [...attempts, ...supported,],
          notePassover: function noteMixed(reason: string,): void {
            mixedPassovers.push(reason,);
          },
          rl: {
            info: function infoMixed(line: string,): void {
              mixedLogged.push(line,);
            },
          },
        },),).toEqual(supported,);
        expect(mixedLogged,).toEqual(['mvm run-commit --as-normal-user cannot run the command as a normal user on the podman backend: a container has no normal user account',],);
        expect(mixedPassovers,).toEqual(['the podman provider: a container has no normal user account',],);
      },
    },),
    it({
      name: 'runs the real guest script in a throwaway root so the command can write into linked packages, the pnpm store and the tools folder',
      fn: async () => {
        /**
         Throwaway image root.
         */
        const root = await mkdtemp(join(scratchRoot(), 'mvm-normal-user-root-',),);
        const guestHome = join(root, 'root',);
        const repositoryDir = join(root, 'mvm-run-commit', 'repository',);
        const gitConfigPath = join(guestHome, '.mvm', 'gitconfig',);
        const storePath = join(guestHome, '.local', 'share', 'pnpm', 'store', 'v11',);
        const linkedPackage = join(storePath, 'links', 'electron', 'dist',);
        const toolsRoot = join(root, 'opt', 'mvm-dev-tools',);
        const toolchains = join(toolsRoot, 'rustup', 'toolchains',);
        const chownLog = join(root, 'chown-calls',);
        const loginctlCalls = join(root, 'loginctl-calls',);
        const pnpmCalls = join(root, 'pnpm-calls',);
        const systemctlCalls = join(root, 'systemctl-calls',);
        await mkdir(join(root, 'run', 'systemd', 'system',), { recursive: true, },);
        await mkdir(linkedPackage, { recursive: true, },);
        await writeFile(join(linkedPackage, 'index.js',), 'old\n',);
        await mkdir(toolchains, { recursive: true, },);
        await writeFile(join(toolsRoot, 'manifest',), 'tools\n',);
        await mkdir(join(root, 'tmp',), { recursive: true, },);
        await chmod(storePath, 0o555,);
        await chmod(linkedPackage, 0o555,);
        await chmod(join(linkedPackage, 'index.js',), 0o444,);
        await chmod(toolsRoot, 0o555,);
        await chmod(toolchains, 0o555,);
        await chmod(join(toolsRoot, 'manifest',), 0o444,);
        const fixture = await gitFixture({ files: { 'pnpm-lock.yaml': 'lockfileVersion: 9.0\n', }, },);
        const commit = await commitSymlinkInFixture({
          fixture,
          path: 'node_modules/linked-package',
          target: linkedPackage,
        },);
        await installThrowawayRootStandIns({
          chownLog,
          guestHome,
          loginctlCalls,
          pnpmCalls,
          pnpmStore: storePath,
          systemctlCalls,
        },);
        const source = { commit, remoteUrl: fixture.bare, };
        const env = {
          ...fixtureGitEnvironment(),
          HOME: root,
        };
        const setup = moveGuestPathsUnderRoot(
          runCommitSetupScriptOf({ asNormalUser: true, gitConfigPath, home: guestHome, repositoryDir, source, },),
          root,
        );
        const ranSetup = spawnSync('sh', ['-c', setup,], { encoding: 'utf8', env, },);
        expect(ranSetup.stderr,).toBe('',);
        expect(ranSetup.status,).toBe(0,);
        expect(await readFile(loginctlCalls, 'utf8',),).toBe('--no-ask-password enable-linger ubuntu\n',);
        expect(await readFile(systemctlCalls, 'utf8',),).toBe('--no-ask-password start user@4242.service\n',);
        expect(await readFile(pnpmCalls, 'utf8',),).toContain('store path',);
        const commandLine = [
          `printf 'linked\\n' > node_modules/linked-package/new.txt`,
          `printf 'store\\n' > '${storePath}/probe.txt'`,
          `mkdir --parents '${toolchains}/probe/bin'`,
          `printf 'rustc\\n' > '${toolchains}/probe/bin/rustc'`,
          `printf '%s|%s\\n' "$XDG_RUNTIME_DIR" "$DBUS_SESSION_BUS_ADDRESS" > runtime-env.txt`,
        ].join('\n',);
        const command = moveGuestPathsUnderRoot(
          runCommitCommandScriptOf({ asNormalUser: true, gitConfigPath, home: guestHome, repositoryDir, words: [commandLine,], },),
          root,
        );
        const ranCommand = spawnSync('sh', ['-c', command,], { encoding: 'utf8', env, },);
        expect(ranCommand.stderr,).toBe('',);
        expect(ranCommand.status,).toBe(0,);
        expect(await readFile(join(repositoryDir, 'node_modules', 'linked-package', 'new.txt',), 'utf8',),).toBe('linked\n',);
        expect(await readFile(join(storePath, 'probe.txt',), 'utf8',),).toBe('store\n',);
        expect(await readFile(join(toolchains, 'probe', 'bin', 'rustc',), 'utf8',),).toBe('rustc\n',);
        expect(await readFile(join(repositoryDir, 'runtime-env.txt',), 'utf8',),).toBe('/run/user/4242|unix:path=/run/user/4242/bus\n',);
        const chowned = await readFile(chownLog, 'utf8',);
        expect(chowned,).not.toContain(`${root}/etc`,);
        expect(chowned,).not.toContain(`${root}/usr`,);
      },
    },),
    it({
      name: 'asks pnpm nothing for a checkout without pnpm',
      fn: async () => {
        const root = await mkdtemp(join(scratchRoot(), 'mvm-normal-user-no-pnpm-',),);
        const guestHome = join(root, 'root',);
        const repositoryDir = join(root, 'mvm-run-commit', 'repository',);
        const gitConfigPath = join(guestHome, '.mvm', 'gitconfig',);
        const pnpmCalls = join(root, 'pnpm-calls',);
        const loginctlCalls = join(root, 'loginctl-calls',);
        const systemctlCalls = join(root, 'systemctl-calls',);
        await mkdir(join(root, 'run', 'systemd', 'system',), { recursive: true, },);
        await writeFile(pnpmCalls, '',);
        const fixture = await gitFixture();
        await installThrowawayRootStandIns({
          chownLog: join(root, 'chown-calls',),
          guestHome,
          loginctlCalls,
          pnpmCalls,
          pnpmStore: join(root, 'unused-store',),
          systemctlCalls,
        },);
        const setup = moveGuestPathsUnderRoot(
          runCommitSetupScriptOf({
            asNormalUser: true,
            gitConfigPath,
            home: guestHome,
            repositoryDir,
            source: { commit: fixture.commit, remoteUrl: fixture.bare, },
          },),
          root,
        );
        const ranSetup = spawnSync('sh', ['-c', setup,], {
          encoding: 'utf8',
          env: { ...fixtureGitEnvironment(), HOME: root, },
        },);
        expect(ranSetup.stderr,).toBe('',);
        expect(ranSetup.status,).toBe(0,);
        expect(await readFile(pnpmCalls, 'utf8',),).toBe('',);
      },
    },),
    it({
      name: 'says one line naming what fails when the machine answers no user manager',
      fn: async () => {
        const root = await mkdtemp(join(scratchRoot(), 'mvm-normal-user-no-manager-',),);
        const guestHome = join(root, 'root',);
        const repositoryDir = join(root, 'mvm-run-commit', 'repository',);
        const gitConfigPath = join(guestHome, '.mvm', 'gitconfig',);
        const loginctlCalls = join(root, 'loginctl-calls',);
        const systemctlCalls = join(root, 'systemctl-calls',);
        const fixture = await gitFixture();
        await installThrowawayRootStandIns({
          chownLog: join(root, 'chown-calls',),
          guestHome,
          loginctlCalls,
          pnpmCalls: join(root, 'pnpm-calls',),
          pnpmStore: join(root, 'unused-store',),
          systemctlCalls,
        },);
        const setup = moveGuestPathsUnderRoot(
          runCommitSetupScriptOf({
            asNormalUser: true,
            gitConfigPath,
            home: guestHome,
            repositoryDir,
            source: { commit: fixture.commit, remoteUrl: fixture.bare, },
          },),
          root,
        );
        const ranSetup = spawnSync('sh', ['-c', setup,], {
          encoding: 'utf8',
          env: { ...fixtureGitEnvironment(), HOME: root, },
        },);
        expect(ranSetup.status,).toBe(0,);
        expect(ranSetup.stderr,).toBe('mvm run-commit --as-normal-user: no systemd user manager answers on this machine, so systemctl --user and systemd-run --user fail inside the command\n',);
        expect(await readFile(loginctlCalls, 'utf8',),).toBe('',);
        expect(await readFile(systemctlCalls, 'utf8',),).toBe('',);
      },
    },),
    it({
      name: 'passes --as-normal-user from the command line into both guest phase scripts',
      fn: async () => {
        await using sandbox = await createSandbox({},);
        /**
         Pushed fixture checkout copied into this case's sandbox.
         */
        const fixture = await copyGitRepository({
          root: join(
            sandbox.home,
            'git-fixture',
          ),
        },);
        /**
         State directory of the stand-in Beam command.
         */
        const state = await prepareBeamWorld({
          machines: {},
          sandbox,
        },);
        /**
         What the run printed and returned.
         */
        const result = await runCli({
          args: ['run-commit', '--as-normal-user', '--', 'true',],
          backendWords: ['--backend', 'beam',],
          env: {
            ...beamEnv({ state, },),
            GIT_CONFIG_GLOBAL: '/dev/null',
            GIT_CONFIG_NOSYSTEM: '1',
            PATH: `${sandbox.bin}:/usr/bin`,
          },
          sandbox: { ...sandbox, },
          cwd: fixture.work,
        },);
        expect(result.exitCode === 0 ? '' : result.stderr,).toBe('',);
        expect(result.exitCode,).toBe(0,);
        /**
         Guest scripts the stand-in Beam command was given.
         */
        const scripts = (await beamCalls({ state, },))
          .map(function joined(call,) {
            return call.join(' ',);
          },)
          .join('\n',);
        expect(scripts,).toContain('useradd --create-home --shell /bin/bash ubuntu',);
        expect(scripts,).toContain('ubuntu ALL=(ALL) NOPASSWD:ALL',);
        expect(scripts,).toContain('chown --recursive ubuntu:ubuntu',);
        expect(scripts,).toContain('/root/mvm-run-commit/repository',);
        expect(scripts,).toContain('/home/ubuntu',);
        expect(scripts,).toContain('runuser --user ubuntu -- env HOME=/home/ubuntu USER=ubuntu LOGNAME=ubuntu',);
        expect(scripts,).toContain('loginctl --no-ask-password enable-linger ubuntu',);
      },
    },),
  ],
},);
