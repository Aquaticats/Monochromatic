/**
 Controls for `mvm --backend beam run-commit`: host preflight refusals, the guest
 checkout script and the end-to-end command through the built `mvm` and the
 stand-in Beam command.

 Every repository fixture is a throwaway checkout and bare remote under the test
 sandbox, with a local `insteadOf` rewrite so the configured remote is an
 HTTPS-shaped URL the host preflight can test without network or credentials.

 @module
 */

import { execFileSync, spawn as startProcess, } from 'node:child_process';
import { once, } from 'node:events';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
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
 The environment a fixture's Git command runs with, isolated from the host.
 */
function gitEnvOf(sandbox: Sandbox,): NodeJS.ProcessEnv {
  return {
    ...fixtureGitEnvironment(),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    HOME: sandbox.home,
  };
}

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
      env: gitEnvOf(sandbox,),
    },
  ).trim();
}

/**
 Makes a checkout whose configured remote is an HTTPS-shaped URL rewritten to a
 local bare repository, with one pushed commit.
 */
async function gitFixture({
  sandbox,
  label = 'fixture',
  pushed = true,
}: {
  readonly sandbox: Sandbox;
  readonly label?: string;
  readonly pushed?: boolean;
},): Promise<GitFixture> {
  /**
   Directory holding both the checkout and the bare remote.
   */
  const root = join(
    sandbox.home,
    label,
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

/**
 Whether a machine name is the default worktree-derived shape.

 @param name - unprefixed machine name

 @returns whether it starts with `mvm-wt-` and has 12 lowercase hexadecimal digits
 */
function isWorktreeMachineName(name: string,): boolean {
  if ((!name.startsWith('mvm-wt-',)) || (name.length !== ('mvm-wt-'.length + 12)))
    return false;
  for (const character of name.slice('mvm-wt-'.length,)) {
    if (!'0123456789abcdef'.includes(character,))
      return false;
  }
  return true;
}

/**
 Starts one CLI child from a fixture worktree and answers its streams and exit.

 @param args - words after the backend words
 @param sandbox - sandbox whose home and PATH the child gets
 @param state - Beam stand-in state directory
 @param work - fixture worktree folder
 @returns the child and a promise of its ending

 @example
 ```ts
 const { child, ended } = await startRunCommitChild({ args: ['run-commit', '--', 'true'], sandbox, state, work });
 ```
 */
async function startRunCommitChild({
  args,
  sandbox,
  state,
  work,
}: {
  readonly args: readonly string[];
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly work: string;
},): Promise<{
  readonly child: ReturnType<typeof startProcess>;
  readonly ended: Promise<{
    readonly code: number;
    readonly stderr: string;
    readonly stdout: string;
  }>;
}> {
  const child = startProcess(
    process.execPath,
    [
      join(import.meta.dirname, '..', 'dist', 'final', 'node', 'cli.mjs'),
      '--backend',
      'beam',
      ...args,
    ],
    {
      cwd: work,
      env: {
        HOME: sandbox.home,
        MVM_QEMU_IMG_COMMAND: '',
        MVM_VIRSH_COMMAND: '',
        ...cliEnv({ sandbox, state, }),
      },
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
    },
  );
  const stdout: Buffer[] = [];
  const stderr: Buffer[] = [];
  child.stdout?.on('data', (chunk: Buffer,) => {
    stdout.push(chunk,);
  },);
  child.stderr?.on('data', (chunk: Buffer,) => {
    stderr.push(chunk,);
  },);
  const closed = once(child, 'close',);
  const ended = (async function waitForClose() {
    const result: readonly unknown[] = await closed;
    return {
      code: ((typeof result[0]) === 'number') ? result[0] : 1,
      stderr: Buffer.concat(stderr,).toString('utf8',),
      stdout: Buffer.concat(stdout,).toString('utf8',),
    };
  })();
  return { child, ended, };
}

/**
 Waits until the stand-in recorded one `vm exec` call.

 @param state - Beam stand-in state directory
 */
async function waitForAnExecCall(state: string,): Promise<void> {
  const deadline = Date.now() + 10_000;
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- bounded poll of the stand-in's call log
    const calls = await beamCalls({ state, },);
    if (calls.some(function isExec(call,) {
      /**
       Where `vm` stands.
       */
      const at = call.indexOf('vm',);
      return call[at + 1] === 'exec';
    },))
      return;
    // oxlint-disable-next-line no-await-in-loop -- deliberate short poll
    await wait(20,);
  }
  throw new Error('the stand-in never recorded a vm exec call',);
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
            expect(script,).toContain(`exec 9>'${RUN_COMMIT_REPOSITORY_DIR}.lock'`,);
            expect(script,).toContain('if ! flock --nonblock 9; then',);
            expect(script,).toContain('exit 75',);
            expect(script,).toContain('wait for it to finish, or run this command with another --name',);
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
          name: 'takes an older commit another checkout pushed past without moving any ref',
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
             Fixture whose checkout stays on the older commit of `main`.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             Second checkout that pushes one more commit to the bare remote.
             */
            const other = join(
              sandbox.home,
              'other-checkout',
            );
            execFileSync(
              standingGitProgram,
              [
                'clone',
                '--quiet',
                '--branch',
                'main',
                fixture.bare,
                other,
              ],
              {
                encoding: 'utf8',
                env: gitEnvOf(sandbox,),
              },
            );
            gitIn({
              args: ['config', 'user.email', 'test@example.invalid',],
              sandbox,
              work: other,
            },);
            gitIn({
              args: ['config', 'user.name', 'Test',],
              sandbox,
              work: other,
            },);
            await writeFile(
              join(
                other,
                'file.txt',
              ),
              'two\n',
            );
            gitIn({
              args: ['add', 'file.txt',],
              sandbox,
              work: other,
            },);
            gitIn({
              args: ['commit', '--quiet', '--message', 'second', '--', 'file.txt',],
              sandbox,
              work: other,
            },);
            gitIn({
              args: ['push', '--quiet', 'origin', 'main',],
              sandbox,
              work: other,
            },);
            /**
             Every branch, remote-tracking and tag name before the run.
             */
            const refsBefore = gitIn({
              args: ['for-each-ref', '--format=%(refname) %(objectname)', 'refs/heads', 'refs/remotes', 'refs/tags',],
              sandbox,
              work: fixture.work,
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
            expect(result.exitCode,).toBe(0,);
            expect(gitIn({
              args: ['for-each-ref', '--format=%(refname) %(objectname)', 'refs/heads', 'refs/remotes', 'refs/tags',],
              sandbox,
              work: fixture.work,
            },),).toBe(refsBefore,);
            expect(await beamCalls({ state, }),).not.toEqual([],);
          },
        },),
        it({
          name: 'refuses a commit whose branch was deleted from the remote',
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
             Fixture whose `main` is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            gitIn({
              args: ['switch', '--create', 'topic', '--no-track',],
              sandbox,
              work: fixture.work,
            },);
            await writeFile(
              join(
                fixture.work,
                'file.txt',
              ),
              'topic\n',
            );
            gitIn({
              args: ['add', 'file.txt',],
              sandbox,
              work: fixture.work,
            },);
            gitIn({
              args: ['commit', '--quiet', '--message', 'topic', '--', 'file.txt',],
              sandbox,
              work: fixture.work,
            },);
            /**
             The commit on the branch the remote loses.
             */
            const topicCommit = gitIn({
              args: ['rev-parse', 'HEAD',],
              sandbox,
              work: fixture.work,
            },);
            gitIn({
              args: ['push', '--quiet', 'origin', 'topic',],
              sandbox,
              work: fixture.work,
            },);
            gitIn({
              args: ['update-ref', '-d', 'refs/heads/topic',],
              sandbox,
              work: fixture.bare,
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
            expect(result.stderr,).toContain(`the commit ${topicCommit} is not pushed to 'origin'`,);
            expect(result.stderr,).toContain('git push origin topic',);
            expect(await beamCalls({ state, }),).toEqual([],);
          },
        },),
        it({
          name: 'streams the command output, returns its exit code and keeps the worktree machine standing',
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
             First run's answer.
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
             World after the first run.
             */
            const firstWorld = await readBeamWorld({ state, },);
            const names = Object.keys(firstWorld.machines,);
            expect(names,).toHaveLength(1,);
            expect(isWorktreeMachineName(names[0] ?? ''),).toBe(true,);
            expect(names[0],).not.toContain('fixture',);
            expect(names[0],).not.toContain(sandbox.home,);
            /**
             Every recorded stand-in call after the first run.
             */
            const firstCalls = await beamCalls({ state, },);
            expect(firstCalls.some(function isNew(call,) {
              return subcommandOf(call,)[0] === 'new';
            },),).toBe(true,);
            expect(firstCalls.some(function isRm(call,) {
              return subcommandOf(call,)[0] === 'rm';
            },),).toBe(false,);
            /**
             The exec call's guest words.
             */
            const execCall = firstCalls.find(function isExec(call,) {
              return subcommandOf(call,)[0] === 'exec';
            },);
            expect(execCall,).toBeDefined();
            expect(execCall?.join(' ',),).toContain(fixture.commit,);
            expect(execCall?.join(' ',),).toContain('https://example.invalid/owner/repo.git',);
            /**
             Second run in the same worktree finds the warm machine again.
             */
            const second = await runCli({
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
            expect(second.exitCode,).toBe(7,);
            const secondCalls = await beamCalls({ state, },);
            expect(secondCalls.filter(function isNew(call,) {
              return subcommandOf(call,)[0] === 'new';
            },),).toHaveLength(1,);
            const secondWorld = await readBeamWorld({ state, },);
            expect(Object.keys(secondWorld.machines,),).toEqual(names,);
          },
        },),
        it({
          name: 'gives another worktree another machine name and honours a two-letter prefix',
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
             Two separate fixture worktrees with their own remotes.
             */
            const first = await gitFixture({ label: 'first', sandbox, },);
            const second = await gitFixture({ label: 'second', sandbox, },);
            /**
             First worktree run.
             */
            const firstRun = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: first.work,
            },);
            expect(firstRun.exitCode,).toBe(0,);
            /**
             Second worktree run.
             */
            const secondRun = await runCli({
              args: ['run-commit', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: second.work,
            },);
            expect(secondRun.exitCode,).toBe(0,);
            /**
             Prefixed run of the first worktree.
             */
            const prefixedRun = await runCli({
              args: ['run-commit', '--prefix', 'qk', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: first.work,
            },);
            expect(prefixedRun.exitCode,).toBe(0,);
            /**
             Names the stand-in holds after the three runs.
             */
            const names = Object.keys((await readBeamWorld({ state, },)).machines,);
            expect(names,).toHaveLength(3,);
            expect(names.filter(isWorktreeMachineName,),).toHaveLength(2,);
            expect(names.some(function isPrefixed(name,) {
              return name.startsWith('mvm-qk-',)
                && (name.length === ('mvm-qk-'.length + 12));
            },),).toBe(true,);
            /**
             Invalid prefix refuses before any Beam call.
             */
            const invalid = await runCli({
              args: ['run-commit', '--prefix', 'Q1', '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: first.work,
            },);
            expect(invalid.exitCode,).toBe(1,);
            expect(invalid.stderr,).toContain('exactly two lowercase letters',);
          },
        },),
        it({
          name: 'refuses a second caller on one busy machine and lets the next call after it finishes run',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Name of the one standing machine.
             */
            const name = 'qk-lock';
            /**
             State directory with one machine and a slow exec.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-qk-lock': standInMachine({
                  memoryGiB: 8,
                  name: 'mvm-qk-lock',
                  tier: 'spot',
                  vcpus: 4,
                },),
              },
              sandbox,
              scenario: { execDelayMs: 8_000, },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             First caller, holding the lock while the stand-in delays its exec.
             */
            const first = await startRunCommitChild({
              args: ['run-commit', '--name', name, '--', 'true',],
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForAnExecCall(state,);
            /**
             Second caller sees the machine busy.
             */
            const second = await runCli({
              args: ['run-commit', '--name', name, '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(second.exitCode,).not.toBe(0,);
            expect(second.stderr,).toContain('already running another command',);
            expect(second.stderr,).toContain('wait for that command to finish',);
            expect(second.stderr,).toContain('another `--name`',);
            /**
             First caller finishes and the next call runs.
             */
            const firstEnding = await first.ended;
            expect(firstEnding.code,).toBe(0,);
            const third = await runCli({
              args: ['run-commit', '--name', name, '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(third.exitCode,).toBe(0,);
          },
        },),
        it({
          name: 'a caller killed while holding the lock does not block the next call',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Name of the standing machine.
             */
            const name = 'qk-killed';
            /**
             State directory with one machine and a delayed exec.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-qk-killed': standInMachine({
                  memoryGiB: 8,
                  name: 'mvm-qk-killed',
                  tier: 'spot',
                  vcpus: 4,
                },),
              },
              sandbox,
              scenario: { execDelayMs: 800, },
            },);
            /**
             Fixture whose commit is pushed.
             */
            const fixture = await gitFixture({ sandbox, },);
            /**
             First caller, killed while it holds the lock.
             */
            const first = await startRunCommitChild({
              args: ['run-commit', '--name', name, '--', 'true',],
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForAnExecCall(state,);
            first.child.kill('SIGKILL',);
            await first.ended;
            /**
             Next caller clears the dead owner's lock and runs.
             */
            const next = await runCli({
              args: ['run-commit', '--name', name, '--', 'true',],
              backendWords: ['--backend', 'beam',],
              env: cliEnv({ sandbox, state, },),
              sandbox: { ...sandbox, },
              cwd: fixture.work,
            },);
            expect(next.exitCode,).toBe(0,);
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
