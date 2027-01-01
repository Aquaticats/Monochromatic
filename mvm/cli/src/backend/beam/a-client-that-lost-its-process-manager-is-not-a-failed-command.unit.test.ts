/**
 Controls for a Beam client that ends with the words its process manager is
 unavailable: `run-commit`, `exec` and `run` ask Beam once whether the machine
 still runs, end with the gone status and sentence when it does not, end with
 the lost-connection status when it does, and leave a command that printed the
 same words itself with its own status 1.

 Every case runs the built `mvm` against the Beam stand-in in a disposable home.
 No provider is reached and no machine exists anywhere.

 @module
 */

import {
  join,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { copyGitRepository, } from '../../fixture.git-repository.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
  standInMachine,
} from './fixture.beam-world.ts';

//region Constants

/**
 The two lines Beam's client printed on 2026-12-28 when its sandbox process
 manager address was unavailable, copied from the captured log in
 `doc/troubleshooting/beam-process-manager-gone-during-a-run-commit.md`.
 */
const CLIENT_GONE_WORDS = [
  '! Unable to cancel process 1076: <_InactiveRpcError of RPC that terminated with:',
  '        status = StatusCode.DEADLINE_EXCEEDED',
  '        details = "Deadline Exceeded"',
  '>',
  '✗ sandbox process manager address unavailable',
  '',
].join('\n',);

/**
 Marker the streaming wrapper prints after the guest script's own output.
 */
const STREAM_END_MARKER = '__MVM_BEAM_STREAM_END_5c2f0a__';

/**
 Command marker `run-commit` puts in the command phase so the scenario answers
 only that phase, never setup.
 */
const RUN_COMMIT_MARKER = 'echo mvm-client-gone-run-commit';

/**
 Command marker the `exec` and `run` cases use.
 */
const COMMAND_MARKER = 'mvm-client-gone-command';

/**
 The reason a stopped machine's record carries in the gone-with-reason case.
 */
const STOPPED_REASON = 'spot capacity was reclaimed';

//endregion Constants

//region Helpers

/**
 Environment a CLI child needs to reach the stand-in and the host's Git.

 @param state - Beam stand-in state directory

 @returns environment variables
 */
function cliEnvironment({ state, }: { readonly state: string; },): Record<string, string> {
  return {
    ...beamEnv({ state, },),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: `/usr/bin:${process.env.PATH ?? ''}`,
  };
}

/**
 Runs one `run-commit` child against the Beam stand-in.

 @param command - command line under test

 @param sandbox - sandbox holding the disposable home

 @param state - Beam stand-in state directory

 @param work - fixture worktree

 @returns what the CLI printed and returned
 */
async function runCommit({
  command,
  sandbox,
  state,
  work,
}: {
  readonly command: string;
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly work: string;
},) {
  return await runCli({
    args: [
      'run-commit',
      '--',
      command,
    ],
    backendWords: [
      '--backend',
      'beam',
    ],
    env: cliEnvironment({ state, },),
    sandbox: { ...sandbox, },
    cwd: work,
  },);
}

/**
 Prepares a Beam world and a pushed commit checkout for one `run-commit` case.

 @param sandbox - sandbox holding the disposable home

 @param scenario - scenario the stand-in answers

 @returns the stand-in state directory and the fixture worktree
 */
async function prepareRunCommitCase({
  sandbox,
  scenario,
}: {
  readonly sandbox: Sandbox;
  readonly scenario: NonNullable<Parameters<typeof prepareBeamWorld>[0]['scenario']>;
},): Promise<{
  readonly state: string;
  readonly work: string;
}> {
  /**
   Fixture checkout whose commit is pushed to a bare remote.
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
    scenario,
  },);
  return {
    state,
    work: fixture.work,
  };
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'mvm --backend beam run-commit when the client ends with the gone words',
      children: [
        it({
          name: 'ends 121 with the gone sentence and saves no template when Beam no longer names the machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             What the CLI printed and returned.
             */
            const {
              state,
              work,
            } = await prepareRunCommitCase({
              sandbox,
              scenario: {
                clientEndsWithGoneWords: {
                  machineAfter: { remove: true, },
                  whenCommandIncludes: RUN_COMMIT_MARKER,
                },
              },
            },);
            /**
             The run's answer.
             */
            const result = await runCommit({
              command: RUN_COMMIT_MARKER,
              sandbox,
              state,
              work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
            expect(result.stderr,).toContain('mvm: the machine mvm-',);
            expect(result.stderr,).toContain('on beam is gone',);
            /**
             World after the run: the machine and every template are gone.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
            expect(Object.keys(world.templates ?? {},),).toEqual([],);
          },
        },),
        it({
          name: 'ends 121 and names Beam\'s reason when the listing shows the machine stopped',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             What the CLI set up for the run.
             */
            const {
              state,
              work,
            } = await prepareRunCommitCase({
              sandbox,
              scenario: {
                clientEndsWithGoneWords: {
                  machineAfter: {
                    error: STOPPED_REASON,
                    status: 'stopped',
                  },
                  whenCommandIncludes: RUN_COMMIT_MARKER,
                },
              },
            },);
            /**
             The run's answer.
             */
            const result = await runCommit({
              command: RUN_COMMIT_MARKER,
              sandbox,
              state,
              work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
            expect(result.stderr,).toContain('on beam is gone because',);
            expect(result.stderr,).toContain(STOPPED_REASON,);
            /**
             World after the run: no template was saved from the gone machine.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
            expect(Object.keys(world.templates ?? {},),).toEqual([],);
          },
        },),
        it({
          name: 'ends 121 and says Beam took the spot machine back when its record says preempted',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             What the CLI set up for the run.
             */
            const {
              state,
              work,
            } = await prepareRunCommitCase({
              sandbox,
              scenario: {
                clientEndsWithGoneWords: {
                  machineAfter: {
                    stopReason: 'preempted',
                    status: 'stopped',
                  },
                  whenCommandIncludes: RUN_COMMIT_MARKER,
                },
              },
            },);
            /**
             The run's answer.
             */
            const result = await runCommit({
              command: RUN_COMMIT_MARKER,
              sandbox,
              state,
              work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
            expect(result.stderr,).toContain('mvm: the spot machine mvm-',);
            expect(result.stderr,).toContain('on beam was taken back by Beam',);
            /**
             World after the run: no template was saved from the gone machine.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
            expect(Object.keys(world.templates ?? {},),).toEqual([],);
          },
        },),
        it({
          name: 'ends 123 with the lost-connection sentence and saves no template when the machine still runs',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             What the CLI set up for the run.
             */
            const {
              state,
              work,
            } = await prepareRunCommitCase({
              sandbox,
              scenario: {
                clientEndsWithGoneWords: {
                  whenCommandIncludes: RUN_COMMIT_MARKER,
                },
              },
            },);
            /**
             The run's answer.
             */
            const result = await runCommit({
              command: RUN_COMMIT_MARKER,
              sandbox,
              state,
              work,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,);
            expect(result.stderr,).toContain('broke off while its machine still runs',);
            /**
             World after the run: the machine was destroyed and no template kept.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
            expect(Object.keys(world.templates ?? {},),).toEqual([],);
          },
        },),
        it({
          name: 'keeps status 1 and the command\'s own output when the command prints those words itself',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             What the CLI set up for the run.
             */
            const {
              state,
              work,
            } = await prepareRunCommitCase({
              sandbox,
              scenario: {
                execContainsReplies: [
                  {
                    contains: RUN_COMMIT_MARKER,
                    exit_code: 1,
                    stderr: CLIENT_GONE_WORDS,
                    stdout: '',
                  },
                ],
              },
            },);
            /**
             The run's answer.
             */
            const result = await runCommit({
              command: RUN_COMMIT_MARKER,
              sandbox,
              state,
              work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('✗ sandbox process manager address unavailable',);
            expect(result.stderr,).not.toContain(STREAM_END_MARKER,);
            /**
             World after the run: the normal template was saved from the finished command.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
            expect(Object.keys(world.templates ?? {},).length,).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: 'mvm --backend beam exec when the client ends with the gone words',
      children: [
        it({
          name: 'ends 121 with the gone sentence when Beam no longer names the machine',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Stand-in world holding one machine that disappears.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-dev': standInMachine({
                  memoryGiB: 8,
                  name: 'mvm-dev',
                  tier: 'spot',
                  vcpus: 4,
                },),
              },
              sandbox,
              scenario: {
                clientEndsWithGoneWords: {
                  machineAfter: { remove: true, },
                  whenCommandIncludes: COMMAND_MARKER,
                },
              },
            },);
            /**
             What the exec printed and returned.
             */
            const result = await runCli({
              args: [
                'exec',
                'dev',
                '--',
                COMMAND_MARKER,
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
            expect(result.stderr,).toContain('mvm: the machine mvm-dev on beam is gone',);
          },
        },),
        it({
          name: 'ends 123 with the lost-connection sentence when the machine still runs',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Stand-in world holding one machine that keeps running.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-dev': standInMachine({
                  memoryGiB: 8,
                  name: 'mvm-dev',
                  tier: 'spot',
                  vcpus: 4,
                },),
              },
              sandbox,
              scenario: {
                clientEndsWithGoneWords: {
                  whenCommandIncludes: COMMAND_MARKER,
                },
              },
            },);
            /**
             What the exec printed and returned.
             */
            const result = await runCli({
              args: [
                'exec',
                'dev',
                '--',
                COMMAND_MARKER,
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,);
            expect(result.stderr,).toContain('broke off while its machine still runs',);
            /**
             The machine still stands.
             */
            const world = await readBeamWorld({ state, },);
            expect(world.machines['mvm-dev']?.status,).toBe('running',);
          },
        },),
        it({
          name: 'keeps status 1 and the command\'s own output when the command prints those words itself',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Stand-in world whose command prints the words itself.
             */
            const state = await prepareBeamWorld({
              machines: {
                'mvm-dev': standInMachine({
                  memoryGiB: 8,
                  name: 'mvm-dev',
                  tier: 'spot',
                  vcpus: 4,
                },),
              },
              sandbox,
              scenario: {
                execContainsReplies: [
                  {
                    contains: COMMAND_MARKER,
                    exit_code: 1,
                    stderr: CLIENT_GONE_WORDS,
                    stdout: '',
                  },
                ],
              },
            },);
            /**
             What the exec printed and returned.
             */
            const result = await runCli({
              args: [
                'exec',
                'dev',
                '--',
                COMMAND_MARKER,
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('✗ sandbox process manager address unavailable',);
            expect(result.stderr,).not.toContain('mvm: the machine');
          },
        },),
      ],
    },),
    describe({
      name: 'mvm --backend beam run when the client ends with the gone words',
      children: [
        it({
          name: 'ends 121 with the gone sentence when the machine disappears during the command',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Stand-in world whose fresh machine disappears during the command.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                clientEndsWithGoneWords: {
                  machineAfter: { remove: true, },
                  whenCommandIncludes: COMMAND_MARKER,
                },
              },
            },);
            /**
             What the run printed and returned.
             */
            const result = await runCli({
              args: [
                'run',
                '--',
                COMMAND_MARKER,
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
            expect(result.stderr,).toContain('on beam is gone',);
            /**
             The ephemeral machine left nothing behind.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
          },
        },),
        it({
          name: 'ends 123 with the lost-connection sentence when the machine still runs',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Stand-in world whose fresh machine keeps running.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                clientEndsWithGoneWords: {
                  whenCommandIncludes: COMMAND_MARKER,
                },
              },
            },);
            /**
             What the run printed and returned.
             */
            const result = await runCli({
              args: [
                'run',
                '--',
                COMMAND_MARKER,
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(result.exitCode,).toBe(RUN_COMMIT_CONNECTION_LOST_EXIT_STATUS,);
            expect(result.stderr,).toContain('broke off while its machine still runs',);
            /**
             The ephemeral machine was destroyed.
             */
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
          },
        },),
        it({
          name: 'keeps status 1 and the command\'s own output when the command prints those words itself',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Stand-in world whose command prints the words itself.
             */
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                execContainsReplies: [
                  {
                    contains: COMMAND_MARKER,
                    exit_code: 1,
                    stderr: CLIENT_GONE_WORDS,
                    stdout: '',
                  },
                ],
              },
            },);
            /**
             What the run printed and returned.
             */
            const result = await runCli({
              args: [
                'run',
                '--',
                COMMAND_MARKER,
              ],
              backendWords: [
                '--backend',
                'beam',
              ],
              env: beamEnv({ state, },),
              sandbox,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('✗ sandbox process manager address unavailable',);
            expect(result.stderr,).not.toContain('mvm: the machine');
          },
        },),
      ],
    },),
  ],
},);
