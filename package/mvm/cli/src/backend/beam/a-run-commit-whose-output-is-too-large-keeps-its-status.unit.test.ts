/**
 Controls for a `mvm --backend beam run-commit` whose command prints more than
 Beam's client passes on: the shared command script leaves the command's exit
 status in a guest file, mvm reads it with a short exec after the client's
 refusal, keeps the command's status and brings back `--pull` files; without the
 file it says what was lost and how to avoid it.

 The refusal texts are copied from real captures:
 - unwrapped: `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`,
   `mvm --backend beam exec` on 2026-12-25;
 - wrapped: the streaming probe of 2026-12-26 in the same doc, whose client
   printed `✗ rpc error: ... larger than ` then `max (20971527 vs. 16777216)`.

 @module
 */

import {
  spawn,
  spawnSync,
} from 'node:child_process';
import { once, } from 'node:events';
import {
  existsSync,
} from 'node:fs';
import {
  mkdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  fixtureGitEnvironment,
} from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';

import {
  commandStatusPathIn,
  RUN_COMMIT_COMMAND_STATUS_PATH,
  RUN_COMMIT_REPOSITORY_DIR,
  runCommitCommandScriptOf,
  runCommitSetupScriptOf,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import {
  copyGitRepository,
} from '../../fixture.git-repository.ts';
import { installGuestSyncStandIn, } from '../../fixture.guest-sync-stand-in.ts';
import {
  it,
} from '../../fixture.test-limits.ts';
import {
  beamCalls,
  beamEnv,
  prepareBeamWorld,
  readBeamWorld,
} from './fixture.beam-world.ts';

//region Fixtures

/**
 The refusal Beam's client printed when one `beam vm exec --json` answer was
 larger than the 16,777,216-byte gRPC message it accepts, captured on 2026-12-25
 from a real `mvm --backend beam exec` whose command printed 100,000,007 bytes
 of JSON. Recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
 */
const REAL_UNWRAPPED_REFUSAL =
  'Error: rpc error: code = ResourceExhausted desc = grpc: received message larger than max (100000007 vs. 16777216)\n';

/**
 The refusal Beam's client printed wrapped over two lines on the streaming path,
 captured on 2026-12-26 from a real command that printed 20 MiB on standard
 error. Recorded in
 `package/mvm/cli/doc/what-the-beam-backend-learns-from-beam.md`.
 */
const REAL_WRAPPED_REFUSAL =
  '✗ rpc error: code = ResourceExhausted desc = grpc: received message larger than \nmax (20971527 vs. 16777216)\n';

/**
 The guest result file the `--pull` cases bring back.
 */
const REPORT_GUEST_PATH = `${RUN_COMMIT_REPOSITORY_DIR}/report.txt`;

/**
 The report text the stand-in serves for that file.
 */
const REPORT_TEXT = 'the report\n';

/**
 The environment a run-commit CLI child needs to reach the stand-in and the
 host's Git.
 */
function cliEnvironment({ state, }: {
  readonly state: string;
},): Record<string, string> {
  return {
    ...beamEnv({ state, },),
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    PATH: `/usr/bin:${process.env.PATH ?? ''}`,
  };
}

/**
 Runs one long-output `run-commit` case against the Beam stand-in and reads
 what the run left behind before its sandbox is disposed.

 @param command - caller command marker the streamed refusal answers

 @param refusal - client refusal text the stand-in writes

 @param statusContent - status file text, or absent for no status file

 @param withResult - whether the stand-in holds the file `--pull` names

 @returns the CLI answer, the pulled report text when written, and the world

 @example
 ```ts
 const ran = await runLongOutput({ command: 'echo x', refusal: REAL_WRAPPED_REFUSAL, statusContent: '7\n', withResult: true });
 ```
 */
async function runLongOutput({
  command,
  refusal,
  statusContent,
  withResult = true,
}: {
  readonly command: string;
  readonly refusal: string;
  readonly statusContent?: string;
  readonly withResult?: boolean;
},) {
  await using sandbox = await createSandbox({},);
  /**
   Fixture checkout whose commit is pushed to a bare remote.
   */
  const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
  /**
   Scenario files the stand-in serves for guest paths.
   */
  const fileContents: Record<string, string> = {};
  if (statusContent !== undefined)
    fileContents[RUN_COMMIT_COMMAND_STATUS_PATH] = statusContent;
  if (withResult)
    fileContents[REPORT_GUEST_PATH] = REPORT_TEXT;
  /**
   State directory of the stand-in Beam command.
   */
  const state = await prepareBeamWorld({
    machines: {},
    sandbox,
    scenario: {
      execRefusal: refusal,
      execRefusalContains: command,
      execRefusalStderr: 'streamed err\n',
      execRefusalStdout: 'streamed out\n',
      ...((Object.keys(fileContents,).length === 0) ? {} : { fileContents, }),
    },
  },);
  /**
   What the CLI printed and returned.
   */
  const result = await runCli({
    args: [
      'run-commit',
      '--pull',
      'report.txt',
      '--',
      command,
    ],
    backendWords: ['--backend', 'beam',],
    env: cliEnvironment({ state, },),
    sandbox: { ...sandbox, },
    cwd: fixture.work,
  },);
  /**
   Host path the pull writes.
   */
  const pulledPath = join(fixture.work, 'report.txt',);
  return {
    calls: await beamCalls({ state, },),
    pulled: existsSync(pulledPath,) ? await readFile(pulledPath, 'utf8',) : undefined,
    result,
    world: await readBeamWorld({ state, },),
  };
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: 'mvm --backend beam run-commit long output',
      children: [
        it({
          name: 'keeps status 0 and a pulled file when the unwrapped refusal arrives after streamed lines',
          fn: async () => {
            /**
             What the run left behind.
             */
            const ran = await runLongOutput({
              command: 'echo mvm-long-output-zero',
              refusal: REAL_UNWRAPPED_REFUSAL,
              statusContent: '0\n',
            },);
            expect(ran.result.exitCode,).toBe(0,);
            expect(ran.pulled,).toBe(REPORT_TEXT,);
            expect(ran.result.stdout,).toBe('streamed out',);
            expect(ran.result.stderr.split('streamed err',).length - 1,).toBe(1,);
            expect(ran.result.stderr.split('ResourceExhausted',).length - 1,).toBe(1,);
            expect(ran.calls.some(function readsStatus(call,) {
              return call.join(' ',).includes(RUN_COMMIT_COMMAND_STATUS_PATH,);
            },),).toBe(true,);
            expect(Object.keys(ran.world.machines,),).toEqual([],);
          },
        },),
        it({
          name: 'keeps status 7 and a pulled file when the wrapped refusal arrives',
          fn: async () => {
            /**
             What the run left behind.
             */
            const ran = await runLongOutput({
              command: 'echo mvm-long-output-seven',
              refusal: REAL_WRAPPED_REFUSAL,
              statusContent: '7\n',
            },);
            expect(ran.result.exitCode,).toBe(7,);
            expect(ran.pulled,).toBe(REPORT_TEXT,);
            expect(ran.result.stdout,).toBe('streamed out',);
            expect(ran.result.stderr.split('streamed err',).length - 1,).toBe(1,);
            expect(ran.result.stderr.split('ResourceExhausted',).length - 1,).toBe(1,);
            expect(ran.calls.some(function readsStatus(call,) {
              return call.join(' ',).includes(RUN_COMMIT_COMMAND_STATUS_PATH,);
            },),).toBe(true,);
            expect(Object.keys(ran.world.machines,),).toEqual([],);
          },
        },),
        it({
          name: 'says what was lost and how to avoid it when the machine left no status file',
          fn: async () => {
            /**
             What the run left behind.
             */
            const ran = await runLongOutput({
              command: 'echo mvm-long-output-no-status',
              refusal: REAL_WRAPPED_REFUSAL,
              withResult: false,
            },);
            expect(ran.result.exitCode,).toBe(1,);
            expect(ran.result.stdout,).toBe('streamed out',);
            expect(ran.result.stderr,).toContain('larger than Beam passes on',);
            expect(ran.result.stderr,).toContain('no exit status file',);
            expect(ran.result.stderr,).toContain('lost',);
            expect(ran.result.stderr,).toContain('--pull',);
            expect(ran.calls.some(function readsStatus(call,) {
              return call.join(' ',).includes(RUN_COMMIT_COMMAND_STATUS_PATH,);
            },),).toBe(true,);
            expect(Object.keys(ran.world.machines,),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: runCommitCommandScriptOf.name,
      children: [
        it({
          name: 'leaves the command exit status in the guest file beside its Git configuration even when the command line exits',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            await installGuestSyncStandIn({ home: sandbox.home, },);
            /**
             Checkout and bare remote the setup script fetches.
             */
            const fixture = await copyGitRepository({ root: join(sandbox.home, 'git-fixture',), },);
            /**
             Folder holding this run's marker files.
             */
            const markerDirectory = join(sandbox.home, 'machine', 'markers',);
            /**
             Configuration path the command script reads.
             */
            const gitConfigPath = join(markerDirectory, 'gitconfig',);
            /**
             Repository folder the command script enters.
             */
            const repositoryDir = join(sandbox.home, 'machine', 'repository',);
            /**
             Setup script the command script follows.
             */
            const setup = runCommitSetupScriptOf({
              gitConfigPath,
              home: sandbox.home,
              repositoryDir,
              source: {
                commit: fixture.commit,
                remoteUrl: fixture.bare,
              },
            },);
            /**
             Command script whose own line exits with status 7.
             */
            const command = runCommitCommandScriptOf({
              gitConfigPath,
              home: sandbox.home,
              repositoryDir,
              words: ['exit 7',],
            },);
            /**
             Environment both phases run with.
             */
            const env = {
              ...fixtureGitEnvironment(),
              HOME: sandbox.home,
            };
            /**
             Result of running the setup phase with the host's shell.
             */
            const prepared = spawnSync(
              'sh',
              ['-c', setup,],
              {
                encoding: 'utf8',
                env,
              },
            );
            expect(prepared.status,).toBe(0,);
            /**
             Result of running the command phase in its own shell.
             */
            const ran = spawnSync(
              'sh',
              ['-c', command,],
              {
                encoding: 'utf8',
                env,
              },
            );
            expect(ran.status,).toBe(7,);
            expect(await readFile(commandStatusPathIn(markerDirectory,), 'utf8',),).toBe('7\n',);
          },
        },),
        it({
          name: 'leaves no status when a signal ends the shell before the command line ends',
          fn: async () => {
            await using sandbox = await createSandbox({},);
            /**
             Folder holding this run's marker files.
             */
            const markerDirectory = join(sandbox.home, 'machine', 'markers',);
            /**
             Repository folder the command script enters.
             */
            const repositoryDir = join(sandbox.home, 'machine', 'repository',);
            await mkdir(
              markerDirectory,
              { recursive: true, },
            );
            await mkdir(
              repositoryDir,
              { recursive: true, },
            );
            /**
             Command script whose line has one step that succeeds and one that is cut off.
             */
            const command = runCommitCommandScriptOf({
              gitConfigPath: join(markerDirectory, 'gitconfig',),
              home: sandbox.home,
              repositoryDir,
              words: ['echo started; true; read -r never_answered',],
            },);
            /**
             The script in bash, which runs a trap on EXIT for a shell a signal ends, in a process group of its own.
             */
            const child = spawn(
              'bash',
              ['-c', command,],
              {
                detached: true,
                env: {
                  ...fixtureGitEnvironment(),
                  HOME: sandbox.home,
                },
                stdio: ['pipe', 'pipe', 'inherit',],
              },
            );
            /**
             The end of the shell, awaited from the start so it cannot be missed.
             */
            const closed = once(child, 'close',);
            await once(child.stdout, 'data',);
            if (child.pid === undefined)
              throw new Error('bash did not start',);
            process.kill(
              -child.pid,
              'SIGTERM',
            );
            await closed;
            expect(child.signalCode,).toBe('SIGTERM',);
            expect(
              existsSync(commandStatusPathIn(markerDirectory,),),
            ).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
