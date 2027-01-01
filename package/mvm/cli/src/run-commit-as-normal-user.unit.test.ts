/**
 Controls for `mvm run-commit --as-normal-user`: the parser reads the option,
 the guest scripts prepare and use a normal account that can use `sudo`
 without a password while the default stays root, and a place whose command is
 not a root command refuses before any machine is made.

 @module
 */

import { spawnSync, } from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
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
        expect(rootOneShot,).not.toContain('useradd',);
        expect(rootOneShot,).not.toContain('runuser',);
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
        expect(command,).toContain('runuser --user ubuntu -- env HOME=/home/ubuntu USER=ubuntu LOGNAME=ubuntu PATH="$PATH" CARGO_HOME="$CARGO_HOME" RUSTUP_HOME="$RUSTUP_HOME" GIT_CONFIG_GLOBAL="$GIT_CONFIG_GLOBAL" GIT_CONFIG_NOSYSTEM="$GIT_CONFIG_NOSYSTEM" GIT_TERMINAL_PROMPT="$GIT_TERMINAL_PROMPT" GIT_LFS_SKIP_SMUDGE="$GIT_LFS_SKIP_SMUDGE" sh -c',);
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
        expect(oneShot,).toContain('runuser --user ubuntu -- env HOME=/home/ubuntu USER=ubuntu LOGNAME=ubuntu PATH="$PATH" CARGO_HOME="$CARGO_HOME" RUSTUP_HOME="$RUSTUP_HOME" GIT_CONFIG_GLOBAL="$GIT_CONFIG_GLOBAL" GIT_CONFIG_NOSYSTEM="$GIT_CONFIG_NOSYSTEM" GIT_TERMINAL_PROMPT="$GIT_TERMINAL_PROMPT" GIT_LFS_SKIP_SMUDGE="$GIT_LFS_SKIP_SMUDGE" sh -c',);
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
      },
    },),
  ],
},);
