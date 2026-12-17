/**
 Controls for `mvm --backend beam run-commit`: host preflight refusals, the guest
 checkout script and the end-to-end command through the built `mvm` and the
 stand-in Beam command.

 Every repository fixture is a throwaway checkout and bare remote under the test
 sandbox, with a local `insteadOf` rewrite so the configured remote is an
 HTTPS-shaped URL the host preflight can test without network or credentials.

 @module
 */

import { execFileSync, } from 'node:child_process';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
  standingGitProgram,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  anonymousRemoteUrlOf,
  isFullCommitHashOf,
  RUN_COMMIT_REPOSITORY_DIR,
  runCommitScriptOf,
} from '../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from './fixture.cli-harness.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
  standInMachine,
} from './backend/beam/fixture.beam-world.ts';

//region Helpers

/**
 The directory holding the host's plain `git` for the tests, where no wrapper
 launcher needs Node on the restricted test `PATH`.
 */
const GIT_DIRECTORY = '/usr/bin';

/**
 One fixture checkout with its bare remote.
 */
type GitFixture = {
  readonly bare: string;
  readonly commit: string;
  readonly work: string;
};

/**
 Runs one Git command in a fixture checkout with no global or system config.
 */
function gitIn({
  sandbox,
  work,
  args,
}: {
  readonly sandbox: Sandbox;
  readonly work: string;
  readonly args: readonly string[];
},): string {
  return execFileSync(
    standingGitProgram,
    [
      '-C',
      work,
      ...args,
    ],
    {
      encoding: 'utf8',
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
      },
    },
  ).trim();
}

/**
 Makes a checkout whose configured remote is an HTTPS-shaped URL rewritten to a
 local bare repository, with one pushed commit.
 */
async function gitFixture({
  sandbox,
  pushed = true,
}: {
  readonly sandbox: Sandbox;
  readonly pushed?: boolean;
},): Promise<GitFixture> {
  /**
   Directory holding both the checkout and the bare remote.
   */
  const root = join(
    sandbox.home,
    'fixture',
  );
  await mkdir(
    join(
      root,
      'bare.git',
    ),
    { recursive: true, },
  );
  await mkdir(
    join(
      root,
      'work',
    ),
    { recursive: true, },
  );
  /**
   Bare repository path.
   */
  const bare = join(
    root,
    'bare.git',
  );
  /**
   Checkout path.
   */
  const work = join(
    root,
    'work',
  );
  /**
   HTTPS-shaped configured remote, rewritten locally to the bare repository.
   */
  const remoteUrl = 'https://example.invalid/owner/repo.git';
  execFileSync(
    standingGitProgram,
    ['init', '--bare', '--quiet', bare,],
    {
      encoding: 'utf8',
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
      },
    },
  );
  execFileSync(
    standingGitProgram,
    ['init', '--quiet', work,],
    {
      encoding: 'utf8',
      env: {
        ...fixtureGitEnvironment(),
        GIT_CONFIG_GLOBAL: '/dev/null',
        GIT_CONFIG_NOSYSTEM: '1',
        HOME: sandbox.home,
      },
    },
  );
  gitIn({
    args: ['config', 'user.email', 'test@example.invalid',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['config', 'user.name', 'Test',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['remote', 'add', 'origin', remoteUrl,],
    sandbox,
    work,
  },);
  gitIn({
    args: ['config', `url.${bare}.insteadOf`, remoteUrl,],
    sandbox,
    work,
  },);
  await writeFile(
    join(
      work,
      'file.txt',
    ),
    'one\n',
  );
  gitIn({
    args: ['add', 'file.txt',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['commit', '--quiet', '--message', 'first', '--', 'file.txt',],
    sandbox,
    work,
  },);
  gitIn({
    args: ['branch', '--move', 'main',],
    sandbox,
    work,
  },);
  if (pushed) {
    gitIn({
      args: ['push', '--quiet', 'origin', 'main',],
      sandbox,
      work,
    },);
  }
  if (!pushed) {
    gitIn({
      args: ['push', '--quiet', 'origin', 'main',],
      sandbox,
      work,
    },);
    await writeFile(
      join(
        work,
        'file.txt',
      ),
      'two\n',
    );
    gitIn({
      args: ['add', 'file.txt',],
      sandbox,
      work,
    },);
    gitIn({
      args: ['commit', '--quiet', '--message', 'second', '--', 'file.txt',],
      sandbox,
      work,
    },);
  }
  return {
    bare,
    commit: gitIn({
      args: ['rev-parse', 'HEAD',],
      sandbox,
      work,
    },),
    work,
  };
}

/**
 The environment a test's CLI needs to find both the stand-in Beam command and
 the host's Git for its preflight.
 */
function cliEnv({
  sandbox,
  state,
}: {
  readonly sandbox: Sandbox;
  readonly state: string;
},): Record<string, string> {
  return {
    ...beamEnv({ state, }),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
  };
}

/**
 The words after `vm` and its subcommand of one recorded stand-in call.

 @param call - recorded call

 @returns the words after `vm <subcommand>`

 @example
 ```ts
 subcommandOf(['--no-input', 'vm', 'exec', 'name']);
 ```
 */
function subcommandOf(call: readonly string[],): string[] {
  /**
   Where `vm` stands.
   */
  const at = call.indexOf('vm',);
  return call.slice(at + 1,);
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: anonymousRemoteUrlOf.name,
      children: [
        it({
          name: 'strips credentials, query and fragment from HTTPS and rewrites SSH and scp forms',
          fn: async () => {
            expect(
              anonymousRemoteUrlOf('https://user:token@example.invalid/owner/repo.git?x=1#frag',),
            ).toEqual({
              kind: 'anonymous',
              url: 'https://example.invalid/owner/repo.git',
            },);
            expect(anonymousRemoteUrlOf('git@example.invalid:owner/repo.git',),)
              .toEqual({
                kind: 'anonymous',
                url: 'https://example.invalid/owner/repo.git',
              },);
            expect(anonymousRemoteUrlOf('ssh://git@example.invalid:2222/owner/repo.git',),)
              .toEqual({
                kind: 'anonymous',
                url: 'https://example.invalid/owner/repo.git',
              },);
          },
        },),
        it({
          name: 'refuses local paths, file URLs and empty text',
          fn: async () => {
            expect(anonymousRemoteUrlOf('/home/someone/repo',),).toEqual({ kind: 'refused', },);
            expect(anonymousRemoteUrlOf('file:///home/someone/repo',),).toEqual({ kind: 'refused', },);
            expect(anonymousRemoteUrlOf('   ',),).toEqual({ kind: 'refused', },);
            expect(anonymousRemoteUrlOf('https://example.invalid/',),).toEqual({ kind: 'refused', },);
            expect(anonymousRemoteUrlOf('example.invalid:owner/repo.git',),)
              .toEqual({
                kind: 'anonymous',
                url: 'https://example.invalid/owner/repo.git',
              },);
            expect(anonymousRemoteUrlOf('not a remote',),).toEqual({ kind: 'refused', },);
          },
        },),
      ],
    },),
    describe({
      name: isFullCommitHashOf.name,
      children: [
        it({
          name: 'accepts only 40 or 64 lowercase hexadecimal characters',
          fn: async () => {
            expect(
              isFullCommitHashOf('a'.repeat(40,),),
            ).toBe(true,);
            expect(
              isFullCommitHashOf('0'.repeat(64,),),
            ).toBe(true,);
            expect(
              isFullCommitHashOf('a'.repeat(39,),),
            ).toBe(false,);
            expect(
              isFullCommitHashOf('A'.repeat(40,),),
            ).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: runCommitScriptOf.name,
      children: [
        it({
          name: 'checks out the exact commit anonymously, keeps ignored files and runs the quoted command',
          fn: async () => {
            /**
             Commit hash the script checks.
             */
            const commit = 'a'.repeat(40,);
            /**
             The generated guest script.
             */
            const script = runCommitScriptOf({
              source: {
                commit,
                remoteUrl: 'https://example.invalid/owner/repo.git',
              },
              words: ['sh', '-c', 'echo "it\'s here"',],
            },);
            expect(script,).toContain(`git -C '${RUN_COMMIT_REPOSITORY_DIR}' fetch --quiet --depth=1 origin '${commit}'`,);
            expect(script,).toContain(`git -C '${RUN_COMMIT_REPOSITORY_DIR}' clean --force -d --quiet`,);
            expect(script,).not.toContain(' clean --force -x',);
            expect(script,).toContain(`cd '${RUN_COMMIT_REPOSITORY_DIR}'`,);
            expect(script,).toContain(`'sh' '-c' 'echo "it'\\''s here"'`,);
            expect(script,).toContain('export GIT_TERMINAL_PROMPT=0',);
          },
        },),
        it({
          name: 'treats one word as a whole shell line and refuses no words',
          fn: async () => {
            expect(runCommitScriptOf({
              source: {
                commit: 'b'.repeat(40,),
                remoteUrl: 'https://example.invalid/owner/repo.git',
              },
              words: ['printf "one; two"',],
            },),).toContain('\nprintf "one; two"\n',);
            let caught: unknown;
            try {
              runCommitScriptOf({
                source: {
                  commit: 'b'.repeat(40,),
                  remoteUrl: 'https://example.invalid/owner/repo.git',
                },
                words: [],
              },);
            }
            catch (error: unknown) {
              caught = error;
            }
            expect(caught,).toBeInstanceOf(Error,);
            expect((caught as Error).message,).toContain('needs a command line after --',);
          },
        },),
      ],
    },),
    describe({
      name: 'run-commit through the built command',
      concurrency: 1,
      children: [
        it({
          name: 'refuses a worktree with uncommitted changes before making a machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
            },);
            /**
             Fixture whose pushed commit is then modified in the worktree.
             */
            const fixture = await gitFixture({ sandbox, },);
            await writeFile(
              join(
                fixture.work,
                'file.txt',
              ),
              'dirty\n',
            );
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('changes that are not committed',);
            expect(await beamCalls({ state, }),).toEqual([],);
          },
        },),
        it({
          name: 'refuses an unpushed commit and names the push command',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
            },);
            /**
             Fixture whose HEAD is ahead of its remote.
             */
            const fixture = await gitFixture({
              pushed: false,
              sandbox,
            },);
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain(`the commit ${fixture.commit} is not pushed to 'origin'`,);
            expect(result.stderr,).toContain('git push origin main',);
            expect(await beamCalls({ state, }),).toEqual([],);
          },
        },),
        it({
          name: 'streams the command output, returns its exit code and destroys the ephemeral machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execReply: {
                  exit_code: 7,
                  stderr: 'hello err\n',
                  stdout: 'hello out\n',
                },
              },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'echo', 'hi',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(7,);
            expect(result.stdout,).toBe('hello out',);
            expect(result.stderr,).toContain('hello err',);
            /**
             Every recorded stand-in call.
             */
            const calls = await beamCalls({ state, },);
            expect(calls.some(function isNew(call,) {
              return subcommandOf(call,)[0] === 'new';
            },),).toBe(true,);
            expect(calls.some(function isRm(call,) {
              return (subcommandOf(call,)[0] === 'rm');
            },),).toBe(true,);
            /**
             The exec call's guest words.
             */
            const execCall = calls.find(function isExec(call,) {
              return subcommandOf(call,)[0] === 'exec';
            },);
            expect(execCall,).toBeDefined();
            expect(execCall?.join(' ',),).toContain(fixture.commit,);
            expect(execCall?.join(' ',),).toContain('https://example.invalid/owner/repo.git',);
            /**
             World after the run.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
          },
        },),
        it({
          name: 'reuses a named machine and leaves it standing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Name the run reuses.
             */
            const name = 'qk-dev';
            /**
             State directory of the stand-in Beam command.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-qk-dev': standInMachine({
                  memoryGiB: 8,
                  name: 'mvm-qk-dev',
                  tier: 'spot',
                  vcpus: 4,
                },),
              },
              sandbox,
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--name', name, '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({
                sandbox,
                state,
              },),
              sandbox: {
                ...sandbox,
              },
              cwd: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            /**
             Every recorded stand-in call.
             */
            const calls = await beamCalls({ state, },);
            expect(calls.some(function isNew(call,) {
              return subcommandOf(call,)[0] === 'new';
            },),).toBe(false,);
            expect(calls.some(function isRm(call,) {
              return (subcommandOf(call,)[0] === 'rm');
            },),).toBe(false,);
            /**
             World after the run.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual(['mvm-qk-dev',],);
          },
        },),
        it({
          name: 'refuses run-commit on a backend other than beam and does not touch the machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             What the child command printed and returned.
             */
            const result = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'libvirt',],
              env: {
                PATH: `${sandbox.bin}:${GIT_DIRECTORY}`,
              },
              sandbox: {
                ...sandbox,
              },
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('runs only on the beam backend',);
          },
        },),
      ],
    },),
  ],
},);
