/**
 Controls for a `run-commit` command sent through `beam vm exec` that does not
 start: mvm asks whether the guest start claim exists after a short bound, sends
 a phase that never started again, leaves a silent phase that did start alone,
 and never runs the command twice when two sendings arrive.

 Every case runs the built `mvm` against the Beam stand-in in a disposable home.
 The stand-in models the first sending's start but runs no guest command; the
 guest script's own exclusive claim is verified beside it with the host's shell.

 @module
 */

import {
  spawn as startProcess,
  spawnSync,
} from 'node:child_process';
import { once, } from 'node:events';
import { readFile, } from 'node:fs/promises';
import { join, } from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  commandStartClaimLines,
  RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS,
  STREAM_EXEC_TIMEOUT_ENV,
} from '../../../dist/final/node/index.mjs';
import {
  checkedSandboxEnvironment,
  CLI_PATH,
  createSandbox,
  runCli,
  type Sandbox,
} from '../../fixture.cli-harness.ts';
import { copyGitRepository, } from '../../fixture.git-repository.ts';
import { installGuestSyncStandIn, } from '../../fixture.guest-sync-stand-in.ts';
import {
  it,
  LAST_RESORT_MS,
} from '../../fixture.test-limits.ts';
import { releaseStandIns, } from '../../fixture.stand-in-hold.ts';
import { STAND_IN_PAUSE_ENV, } from '../../fixture.stand-in-pause.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from './fixture.beam-world.ts';

//region Constants

/**
 Milliseconds a case lets mvm wait with no output before it asks the machine
 whether the command started, short so a case runs in a moment.
 */
const CASE_START_WAIT_MS = '400';

/**
 Bound of one short question the stand-in answers at once, long enough for an
 ordinary stand-in start.
 */
const CASE_QUESTION_TIMEOUT_MS = '3000';

/**
 Stream bound this case gives the hanging sending, so a missing claim retry
 fails at the sending's own bound instead of waiting the production hour.
 */
const CASE_STREAM_TIMEOUT_MS = '60000';

/**
 File the stand-in appends one line per phase command it actually ran.
 */
const PHASE_RUNS_FILE = 'phase-runs.log';

/**
 Poll interval while a case waits for a stand-in event.
 */
const POLL_MS = 20;

//endregion Constants

//region Helpers

/**
 A question bound that lets every stand-in wait out its configured pause before
 it answers, so a slowed stand-in cannot turn an answering question into no
 answer.

 @param baseMs - bound the case wants at ordinary speed

 @returns bound in milliseconds
 */
function slowQuestionTimeoutMs({
  baseMs,
}: {
  readonly baseMs: number;
},): number {
  /**
   Milliseconds each stand-in waits before it answers, unreadable or unset
   values ask for none.
   */
  const paused = Number(process.env[STAND_IN_PAUSE_ENV] ?? '',);
  /**
   Positive configured pause, or zero when none was asked.
   */
  const pauseMs = (Number.isFinite(paused,) && (paused > 0)) ? paused : 0;
  return baseMs + (2 * pauseMs);
}

/**
 The environment a run-commit CLI child needs to reach the stand-in and the
 host's Git.

 @param state - Beam stand-in state directory

 @returns environment variables
 */
function cliEnvironment({ state, }: { readonly state: string; },): Record<string, string> {
  return {
    ...beamEnv({ state, },),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    MVM_BEAM_COMMAND_START_WAIT_MS: CASE_START_WAIT_MS,
    MVM_BEAM_MACHINE_QUESTION_TIMEOUT_MS: String(slowQuestionTimeoutMs({ baseMs: Number(CASE_QUESTION_TIMEOUT_MS,), },),),
    PATH: `/usr/bin:${process.env.PATH ?? ''}`,
  };
}

/**
 Runs one `run-commit` command against the stand-in.

 @param sandbox - sandbox holding the disposable home

 @param work - fixture worktree

 @param state - stand-in state directory

 @param command - command line under test

 @returns what the CLI printed and returned
 */
async function runCommand({
  command,
  env = {},
  sandbox,
  state,
  work,
}: {
  readonly command: string;
  readonly env?: Readonly<Record<string, string>>;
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
    backendWords: ['--backend', 'beam',],
    env: {
      ...cliEnvironment({ state, },),
      ...env,
    },
    sandbox: { ...sandbox, },
    cwd: work,
  },);
}

/**
 Reads the phase-run lines the stand-in wrote, empty when it ran none.

 @param state - stand-in state directory

 @returns one line per phase command that ran
 */
async function phaseRunLines({ state, }: { readonly state: string; },): Promise<readonly string[]> {
  try {
    return (await readFile(
      join(
        state,
        PHASE_RUNS_FILE,
      ),
      'utf8',
    ))
      .split('\n',)
      .filter(function notEmpty(line,) {
        return line !== '';
      },);
  }
  catch (error: unknown) {
    if (Error.isError(error,) && ('code' in error) && (error.code === 'ENOENT'))
      return [];
    throw error;
  }
}

/**
 Waits until the stand-in recorded a call whose words include all given words.

 @param state - stand-in state directory

 @param atLeast - fewest matching calls that must stand, defaulting to one

 @param includes - words the recorded call must include

 @param child - CLI child whose early end fails the wait

 @param what - text naming what never came

 @returns a promise that settles once the calls stand
 */
async function waitForCall({
  atLeast = 1,
  child,
  includes,
  state,
  what,
}: {
  readonly atLeast?: number;
  readonly child: ReturnType<typeof startProcess>;
  readonly includes: readonly string[];
  readonly state: string;
  readonly what: string;
},): Promise<void> {
  /**
   When this bounded wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  const ended = { value: false, };
  child.once(
    'close',
    function noteEnd(): void {
      ended.value = true;
    },
  );
  while (Date.now() < deadline) {
    // oxlint-disable-next-line no-await-in-loop -- one look at a time
    const calls = await beamCalls({ state, },);
    /**
     Calls recorded so far whose words include every given word.
     */
    const matching = calls.filter(function hasWords(call,) {
      const joined = call.join(' ',);
      return includes.every(function hasWord(word,) {
        return joined.includes(word,);
      },);
    },);
    if (matching.length >= atLeast)
      return;
    if (ended.value)
      throw new Error(what,);
    // oxlint-disable-next-line no-await-in-loop -- one pause between looks
    await delay(POLL_MS,);
  }
  throw new Error(what,);
}

/**
 Starts one CLI child for a case that must release a stand-in hold meanwhile.

 @param sandbox - sandbox holding the disposable home

 @param work - fixture worktree

 @param state - stand-in state directory

 @param command - command line under test

 @returns the child and its ending with both streams
 */
async function startCommand({
  command,
  env = {},
  sandbox,
  state,
  work,
}: {
  readonly command: string;
  readonly env?: Readonly<Record<string, string>>;
  readonly sandbox: Sandbox;
  readonly state: string;
  readonly work: string;
},) {
  const child = startProcess(
    process.execPath,
    [
      CLI_PATH,
      '--backend',
      'beam',
      'run-commit',
      '--',
      command,
    ],
    {
      cwd: work,
      env: checkedSandboxEnvironment({
        env: {
          ...cliEnvironment({ state, },),
          ...env,
        },
        home: sandbox.home,
      },),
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
  const ended = (async function waitForClose() {
    const result = await once(
      child,
      'close',
    );
    return {
      code: ((typeof result[0]) === 'number') ? result[0] : 1,
      stderr: Buffer.concat(stderr,).toString('utf8',),
      stdout: Buffer.concat(stdout,).toString('utf8',),
    };
  })();
  return {
    child,
    ended,
    stderrSoFar: function stderrSoFar(): string {
      return Buffer.concat(stderr,).toString('utf8',);
    },
  };
}

/**
 Waits until the child's standard error holds the wanted line, so a case can
 release a held stand-in after the program reported the bound and before it asks
 again, without judging by elapsed time.

 @param child - CLI child whose early end fails the wait

 @param stderrSoFar - standard error collected so far

 @param includes - text the standard error must hold

 @param what - text naming what never came
 */
async function waitForStderr({
  child,
  includes,
  stderrSoFar,
  what,
}: {
  readonly child: ReturnType<typeof startProcess>;
  readonly includes: string;
  readonly stderrSoFar: () => string;
  readonly what: string;
},): Promise<void> {
  /**
   When this bounded wait gives up.
   */
  const deadline = Date.now() + LAST_RESORT_MS;
  const ended = { value: false, };
  child.once(
    'close',
    function noteEnd(): void {
      ended.value = true;
    },
  );
  while (Date.now() < deadline) {
    if (stderrSoFar().includes(includes,))
      return;
    if (ended.value)
      throw new Error(what,);
    // oxlint-disable-next-line no-await-in-loop -- one pause between looks
    await delay(POLL_MS,);
  }
  throw new Error(what,);
}

//endregion Helpers

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'run-commit a command that does not start at Beam',
      children: [
        it({
          name: 'sends a command again when the first sending never starts and runs it once',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                phaseSends: [{
                  behavior: 'never-starts',
                  contains: 'echo mvm-never-starts',
                  reply: {
                    exit_code: 0,
                    stderr: '',
                    stdout: 'the second sending ran\n',
                  },
                },],
              },
            },);
            const result = await runCommand({
              command: 'echo mvm-never-starts',
              sandbox,
              state,
              work: fixture.work,
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.stdout,).toBe('the second sending ran',);
            expect(result.stderr.split('sent again',).length - 1,).toBe(1,);
            const calls = await beamCalls({ state, },);
            expect(calls.filter(function isPhaseSending(call,) {
              const joined = call.join(' ',);
              return joined.includes('echo mvm-never-starts',) && joined.includes('vm exec',);
            },),).toHaveLength(2,);
            expect(await phaseRunLines({ state, },),).toHaveLength(1,);
            const world = await readBeamWorld({ state, },);
            expect(Object.keys(world.machines,),).toEqual([],);
          },
        },),
        it({
          name: 'follows the first sending that starts late and runs the command once',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                phaseSends: [{
                  behavior: 'starts-late',
                  contains: 'echo mvm-starts-late',
                  reply: {
                    exit_code: 7,
                    stderr: '',
                    stdout: 'the late first sending ran\n',
                  },
                },],
              },
            },);
            const result = await runCommand({
              command: 'echo mvm-starts-late',
              sandbox,
              state,
              work: fixture.work,
            },);
            expect(result.exitCode,).toBe(7,);
            expect(result.stdout,).toBe('the late first sending ran',);
            expect(result.stderr.split('sent again',).length - 1,).toBe(1,);
            expect(await phaseRunLines({ state, },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'ignores a failed second sending while the first holds the claim and keeps its whole output',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                phaseSends: [{
                  behavior: 'first-holds-second-fails',
                  contains: 'echo mvm-second-fails',
                  reply: {
                    exit_code: 7,
                    stderr: '',
                    stdout: 'the whole output\n',
                  },
                },],
              },
            },);
            const { child, ended, } = await startCommand({
              command: 'echo mvm-second-fails',
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForCall({
              atLeast: 2,
              child,
              includes: ['vm', 'exec', 'echo mvm-second-fails',],
              state,
              what: 'mvm never sent the phase twice',
            },);
            await waitForCall({
              child,
              includes: ['vm', 'exec', 'cat --',],
              state,
              what: 'mvm never asked which sending holds the claim after the second ended',
            },);
            await releaseStandIns(state,);
            const result = await ended;
            expect(result.code,).toBe(7,);
            expect(result.stdout,).toBe('the whole output\n',);
            const calls = await beamCalls({ state, },);
            expect(calls.filter(function isPhaseSending(call,) {
              const joined = call.join(' ',);
              return joined.includes('echo mvm-second-fails',) && joined.includes('vm exec',);
            },),).toHaveLength(2,);
            expect(await phaseRunLines({ state, },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'asks again who holds the claim when the first token question gets no answer',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                phaseSends: [{
                  behavior: 'never-starts',
                  contains: 'echo mvm-claim-question-retry',
                  reply: {
                    exit_code: 7,
                    stderr: '',
                    stdout: 'the whole retried output\n',
                  },
                },],
                claimQuestionHangsTimes: 1,
              },
            },);
            const { child, ended, stderrSoFar, } = await startCommand({
              command: 'echo mvm-claim-question-retry',
              env: {
                MVM_BEAM_MACHINE_QUESTION_TIMEOUT_MS: String(slowQuestionTimeoutMs({ baseMs: Number(CASE_QUESTION_TIMEOUT_MS,), },),),
                [STREAM_EXEC_TIMEOUT_ENV]: CASE_STREAM_TIMEOUT_MS,
              },
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForStderr({
              child,
              includes: 'did not answer the question whether the command started',
              stderrSoFar,
              what: 'mvm never reported the unanswered claim question',
            },);
            await releaseStandIns(state,);
            const result = await ended;
            expect(result.code,).toBe(7,);
            expect(result.stdout,).toBe('the whole retried output\n',);
            expect(result.stderr.split('did not answer the question whether the command started',).length - 1,).toBe(1,);
            const calls = await beamCalls({ state, },);
            expect(calls.filter(function isPhaseSending(call,) {
              const joined = call.join(' ',);
              return joined.includes('echo mvm-claim-question-retry',) && joined.includes('vm exec',);
            },),).toHaveLength(2,);
            expect(await phaseRunLines({ state, },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'leaves a command that started silently alone however long it prints nothing',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                phaseSends: [{
                  behavior: 'silent-started',
                  contains: 'echo mvm-silent-started',
                  reply: {
                    exit_code: 0,
                    stderr: '',
                    stdout: 'finished later\n',
                  },
                },],
              },
            },);
            const { child, ended, } = await startCommand({
              command: 'echo mvm-silent-started',
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForCall({
              child,
              includes: [
                'vm',
                'exec',
                'test -e',
              ],
              state,
              what: 'mvm never asked the machine whether the command started',
            },);
            await releaseStandIns(state,);
            const result = await ended;
            expect(result.code,).toBe(0,);
            expect(result.stdout,).toBe('finished later\n',);
            expect(result.stderr,).not.toContain('sent again',);
            const calls = await beamCalls({ state, },);
            expect(calls.filter(function isPhaseSending(call,) {
              const joined = call.join(' ',);
              return joined.includes('echo mvm-silent-started',) && joined.includes('vm exec',);
            },),).toHaveLength(1,);
            expect(await phaseRunLines({ state, },),).toHaveLength(1,);
          },
        },),
      ],
    },),
    describe({
      name: commandStartClaimLines.name,
      children: [
        it({
          name: 'lets exactly one of two sendings claim a started command in one exclusive create',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            await installGuestSyncStandIn({ home: sandbox.home, },);
            const claimPath = join(sandbox.home, 'machine-start-claim',);
            const markerPath = join(sandbox.home, 'ran',);
            const script = [
              'set -eu',
              ...commandStartClaimLines({ claimPath, }),
              `printf '%s\\n' ran >> '${markerPath}'`,
              '',
            ].join('\n',);
            const env = {
              ...fixtureGitEnvironment(),
              HOME: sandbox.home,
              MVM_RUN_COMMIT_CLAIM_TOKEN: 'sending-0',
            };
            const first = spawnSync(
              'sh',
              ['-c', script,],
              { encoding: 'utf8', env, },
            );
            const second = spawnSync(
              'sh',
              ['-c', script,],
              { encoding: 'utf8', env: { ...env, MVM_RUN_COMMIT_CLAIM_TOKEN: 'sending-1', }, },
            );
            expect(first.status,).toBe(0,);
            expect(second.status,).toBe(RUN_COMMIT_PHASE_CLAIM_TAKEN_EXIT_STATUS,);
            expect(await readFile(markerPath, 'utf8',),).toBe('ran\n',);
            expect((await readFile(claimPath, 'utf8',)).trim(),).toBe('sending-0',);
          },
        },),
      ],
    },),
    describe({
      name: 'run-commit refuses a command whose sendings never start',
      children: [
        it({
          name: 'refuses with the reason when a command does not start after its last sending',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                phaseSends: [{
                  behavior: 'never-starts-always',
                  contains: 'echo mvm-never-starts-always',
                },],
              },
            },);
            const result = await runCommand({
              command: 'echo mvm-never-starts-always',
              sandbox,
              state,
              work: fixture.work,
            },);
            expect(result.exitCode,).toBe(1,);
            expect(result.stderr,).toContain('did not start in the beam machine after 2 sendings',);
            const calls = await beamCalls({ state, },);
            expect(calls.filter(function isPhaseSending(call,) {
              const joined = call.join(' ',);
              return joined.includes('echo mvm-never-starts-always',) && joined.includes('vm exec',);
            },),).toHaveLength(2,);
            expect(await phaseRunLines({ state, },),).toEqual([],);
          },
        },),
        it({
          name: 'keeps waiting when start questions hang several times and keeps the command status and all output',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
            const state = await prepareBeamWorld({
              machines: {},
              sandbox,
              scenario: {
                phaseSends: [{
                  behavior: 'silent-started',
                  contains: 'echo mvm-question-hangs',
                  reply: {
                    exit_code: 7,
                    stderr: 'command error line\n',
                    stdout: 'the first output line\nthe second output line\n',
                  },
                },],
                questionHangsTimes: 3,
              },
            },);
            const { child, ended, } = await startCommand({
              command: 'echo mvm-question-hangs',
              env: { MVM_BEAM_MACHINE_QUESTION_TIMEOUT_MS: String(slowQuestionTimeoutMs({ baseMs: Number(CASE_QUESTION_TIMEOUT_MS,), },),), },
              sandbox,
              state,
              work: fixture.work,
            },);
            await waitForCall({
              atLeast: 4,
              child,
              includes: ['vm', 'exec', 'test -e',],
              state,
              what: 'mvm never asked the start question four times',
            },);
            await releaseStandIns(state,);
            const result = await ended;
            expect(result.code,).toBe(7,);
            expect(result.stdout,).toBe('the first output line\nthe second output line\n',);
            expect(result.stderr,).toContain('command error line\n',);
            expect(result.stderr.split('did not answer the question whether the command started',).length - 1,).toBe(1,);
            expect(result.stderr,).not.toContain('sent again',);
            const calls = await beamCalls({ state, },);
            expect(calls.filter(function isPhaseSending(call,) {
              const joined = call.join(' ',);
              return joined.includes('echo mvm-question-hangs',) && joined.includes('vm exec',);
            },),).toHaveLength(1,);
          },
        },),
      ],
    }),
  ],
},);
