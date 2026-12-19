/**
 A comparison ended by SIGTERM ends the process group of the task arm it started
 and exits with the status a process ended by that signal reports.
 */

/* oxlint-disable no-restricted-syntax/no-nullish-union -- scoped suppression justified in README.md */

import {
  spawn as spawnProcess,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  chmod,
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  constants,
} from 'node:os';
import {
  join,
} from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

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
  scratchRoot,
} from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  KILL_GRACE_MILLISECONDS,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Offset a shell adds to the signal number that ended a process.
 */
const SIGNAL_STATUS_OFFSET = 128;

/**
 Extra time a poll waits past the comparison's grace period to observe a child leaving.
 */
const GRACE_OBSERVATION_MARGIN_MILLISECONDS = 1_000;

/**
 Write a file under a fixture root, creating parent folders.

 @param root - fixture root

 @param relativePath - file path relative to the root

 @param text - file contents
 */
async function writeFixtureFile(root: string, relativePath: string, text: string,): Promise<void> {
  const absolute = join(root, relativePath,);
  await mkdir(join(absolute, '..',), { recursive: true, },);
  await writeFile(absolute, text,);
}

/**
 Fixture package whose arm leaves a long-lived child.

 @param root - fixture repository root

 @param runner - folder holding the stand-in arm

 @returns stand-in arm paths and child process id marker
 */
async function writeSignalFixture({
  root,
  runner,
}: {
  readonly root: string;
  readonly runner: string;
},): Promise<{
  readonly taskRunCommand: string;
  readonly pantsCommand: string;
  readonly childPidMarker: string;
}> {
  /**
   Milliseconds the stand-in arm and its child stay alive unless signalled.
   */
  const standInLifetimeMilliseconds = KILL_GRACE_MILLISECONDS * 5;
  await writeFixtureFile(root, 'pants.toml', '[GLOBAL]\npants_version = "2.33.2"\n',);
  await mkdir(join(root, 'node_modules',), { recursive: true, },);
  await writeFixtureFile(root, 'pnpm-lock.yaml', "lockfileVersion: '9.0'\nimporters:\n  .:\n",);
  await writeFixtureFile(root, 'package/monorepo-task/pants-build/src/sandbox-setup.ts', '// fixture setup\n',);
  await writeFixtureFile(root, 'mise.toml', '[tasks.root]\nrun = "node root.js"\n',);
  await writeFixtureFile(root, 'package/demo/ts/package.json', '{"name":"@demo/ts"}\n',);
  await writeFixtureFile(root, 'package/demo/ts/mise.toml', '[tasks.lingering]\nrun = "node lingering.js"\n',);
  const childPidMarker = join(runner, 'child-pid.txt',);
  const standIn = join(runner, 'lingering-arm.mjs',);
  await writeFile(standIn, `#!${process.execPath}
import { spawn } from 'node:child_process'
import { writeFileSync } from 'node:fs'
const child = spawn(process.execPath, ['-e', 'setTimeout(() => {}, ${standInLifetimeMilliseconds})'], { stdio: 'ignore' })
writeFileSync(${JSON.stringify(childPidMarker)}, String(child.pid))
setTimeout(() => {}, ${standInLifetimeMilliseconds})
`,);
  await chmod(standIn, 0o755,);
  async function runGit(args: readonly string[],): Promise<void> {
    const { spawn } = await import('node:child_process');
    const child = spawn(standingGitProgram, [...args,], {
      cwd: root,
      env: fixtureGitEnvironment(),
      stdio: [
        'ignore',
        'ignore',
        'pipe',
      ],
    },);
    const stderrChunks: string[] = [];
    child.stderr?.on('data', function collect(chunk: Buffer,): void {
      stderrChunks.push(chunk.toString('utf8',),);
    },);
    const status = await new Promise<number | null>(function wait(resolve,) {
      child.once('error', function onError(): void {
        resolve(null,);
      },);
      child.once('close', function onClose(code: number | null,): void {
        resolve(code,);
      },);
    },);
    if (status !== 0) {
      throw new Error(`git ${args.join(' ',)} failed: ${stderrChunks.join('',)}`,);
    }
  }
  await runGit(['init', '--quiet',],);
  await runGit(['add', '--',
    'pants.toml',
    'pnpm-lock.yaml',
    'mise.toml',
    'package/monorepo-task/pants-build/src/sandbox-setup.ts',
    'package/demo/ts/package.json',
    'package/demo/ts/mise.toml',
  ],);
  await runGit([
    '-c',
    'user.name=Fixture',
    '-c',
    'user.email=fixture@example.invalid',
    'commit',
    '--quiet',
    '-m',
    'fixture',
    '--',
    'pants.toml',
    'pnpm-lock.yaml',
    'mise.toml',
    'package/monorepo-task/pants-build/src/sandbox-setup.ts',
    'package/demo/ts/package.json',
    'package/demo/ts/mise.toml',
  ],);
  return {
    taskRunCommand: standIn,
    pantsCommand: standIn,
    childPidMarker,
  };
}

//endregion Fixtures

await describe({
  name: '',
  children: [
    describe({
      name: 'termination signals',
      children: [
        it({
          name: 'ends the arm process group and exits with the signal status when the comparison receives SIGTERM',
          timeout: KILL_GRACE_MILLISECONDS * 30,
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'pants-compare-signal-fixture-',),);
            await using runner = await mkdtempDisposable(join(scratchRoot(), 'pants-compare-signal-runner-',),);
            await using work = await mkdtempDisposable(join(scratchRoot(), 'pants-compare-signal-work-',),);
            const setup = await writeSignalFixture({
              root: fixture.path,
              runner: runner.path,
            },);
            const generatePath = join(import.meta.dirname, '..', 'dist', 'final', 'node', 'generate.mjs',);
            const comparison = spawnProcess(
              process.execPath,
              [
                generatePath,
                'compare',
                '--package',
                'package/demo/ts',
                '--only',
                'lingering',
                '--root',
                fixture.path,
                '--work-dir',
                work.path,
                '--timeout',
                '30',
                '--task-run-command',
                setup.taskRunCommand,
                '--pants-command',
                setup.pantsCommand,
              ],
              {
                stdio: [
                  'ignore',
                  'pipe',
                  'pipe',
                ],
              },
            );
            const outputChunks: string[] = [];
            comparison.stdout?.on('data', function collect(chunk: Buffer,): void {
              outputChunks.push(chunk.toString('utf8',),);
            },);
            comparison.stderr?.on('data', function collect(chunk: Buffer,): void {
              outputChunks.push(chunk.toString('utf8',),);
            },);
            using _cleanup = {
              [Symbol.dispose](): void {
                if ((comparison.exitCode === null) && (comparison.signalCode === null)) {
                  comparison.kill('SIGKILL',);
                }
              },
            };
            const closed = new Promise<{
              readonly code: number | null;
              readonly signal: NodeJS.Signals | null;
            }>(function waitForComparison(resolve,) {
              comparison.once(
                'error',
                function onError(): void {
                  resolve({
                    code: null,
                    signal: null,
                  },);
                },
              );
              comparison.once(
                'close',
                function onClose(code: number | null, signal: NodeJS.Signals | null,): void {
                  resolve({
                    code,
                    signal,
                  },);
                },
              );
            },);
            await once(comparison, 'spawn',);
            let childPid = 0;
            const markerDeadline = performance.now() + (KILL_GRACE_MILLISECONDS * 15);
            while ((childPid === 0) && (performance.now() < markerDeadline)) {
              if ((comparison.exitCode !== null) || (comparison.signalCode !== null)) {
                break;
              }
              try {
                // oxlint-disable-next-line eslint/no-await-in-loop -- polls for the stand-in arm to write its child's process id
                childPid = Number(await readFile(setup.childPidMarker, 'utf8',),);
              }
              catch (error) {
                if ((error as NodeJS.ErrnoException).code !== 'ENOENT') {
                  throw error;
                }
                // oxlint-disable-next-line eslint/no-await-in-loop -- polls for the stand-in arm to write its child's process id
                await delay(20,);
              }
            }
            if (childPid === 0) {
              throw new Error(`comparison did not start its arm within the wait deadline: ${outputChunks.join('',)}`,);
            }
            comparison.kill('SIGTERM',);
            let childAlive = true;
            const graceDeadline = performance.now()
              + KILL_GRACE_MILLISECONDS
              + GRACE_OBSERVATION_MARGIN_MILLISECONDS;
            while (childAlive && (performance.now() < graceDeadline)) {
              try {
                process.kill(childPid, 0,);
              }
              catch (error) {
                if ((error as NodeJS.ErrnoException).code !== 'ESRCH') {
                  throw error;
                }
                childAlive = false;
              }
              if (childAlive) {
                // oxlint-disable-next-line eslint/no-await-in-loop -- polls for the child process to leave the process table
                await delay(20,);
              }
            }
            expect(childAlive,).toBe(false,);
            const { code, signal, } = await closed;
            expect(code,).toBe(SIGNAL_STATUS_OFFSET + constants.signals.SIGTERM,);
            expect(signal,).toBeNull();
          },
        },),
      ],
    },),
  ],
},);
