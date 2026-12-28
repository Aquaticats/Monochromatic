/**
 The CPU quota guard: `--cpu-percent` is a percentage of one processor, and a value below the smallest a start can finish under is refused
 before a worktree, a run folder or a unit is made, by the worktree launcher, by a batch list's reader and by the command that writes
 a prompt and its batch entry from a frame.

 The smallest accepted value rests on the measured CPU cost of a start and the driver's 120000 ms start-up answer bound.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  MINIMUM_CPU_PERCENT_BASIS,
  MINIMUM_CPU_PERCENT_OF_A_RUN,
  batchEntriesIn,
  cpuPercentTooSmallOf,
  parseWorktreeLauncherOptions,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The worktree launcher's built entry, run as the command a coordinator runs.
 */
const LAUNCHER = new URL('../dist/final/node/start-pi-run-in-a-worktree.mjs', import.meta.url,).pathname;

/**
 The batch-list command's built entry.
 */
const BATCH_COMMAND = new URL('../dist/final/node/start-pi-runs-from-a-batch-list.mjs', import.meta.url,).pathname;

/**
 The frame command's built entry.
 */
const FRAME_COMMAND = new URL('../dist/final/node/write-a-prompt-and-its-batch-entry-from-a-frame.mjs', import.meta.url,).pathname;

/**
 A folder one test writes in, removed when the test's scope ends.

 @returns the folder, and how to remove it
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  const path = await mkdtemp(join(scratchRoot(), 'cpu-quota-guard-',),);
  await mkdir(join(path, '.chromapm',), { recursive: true, },);
  await writeFile(join(path, '.chromapm', 'environment.list',), '',);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs a command without a shell and answers its status and both streams.

 @param request - the command, its words and its working folder

 @returns the status and both streams

 @example
 ```ts
 const ran = await runCommand({ command: process.execPath, words: ['--version'], cwd: '/t', });
 ```
 */
async function runCommand({
  command,
  words,
  cwd,
}: {
  readonly command: string;
  readonly words: readonly string[];
  readonly cwd: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    const done = await execFileAsync(command, [
      ...words,
    ], {
      cwd,
      encoding: 'utf8',
      timeout: 60_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

/**
 The words a worktree launcher command line needs to reach its option checks.

 @param folder - the fixture folder and its runs folder

 @param cpu - the CPU value the command line names

 @returns the command's words

 @example
 ```ts
 const words = launcherWords({ folder: { path: '/t', runs: '/t/runs' }, cpu: 2, });
 ```
 */
function launcherWords({
  folder,
  cpu,
}: {
  readonly folder: { readonly path: string; readonly runs: string };
  readonly cpu: number;
}): readonly string[] {
  return [
    '--name=a-cpu-quota-guard-round',
    '--branch=feat/a-cpu-quota-guard-round',
    '--prompt=/runs/a-prompt.md',
    `--cpu-percent=${String(cpu,)}`,
    '--memory=1G',
    '--tasks=10',
    '--wall=60',
    `--runs-folder=${folder.runs}`,
    `--checkout-folder=${folder.path}`,
  ];
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the CPU quota refusal',
      children: [
        it({
          name: 'names --cpu-percent, its unit, the value, the smallest accepted value, and the measurement that value rests on',
          fn: async () => {
            const refusal = cpuPercentTooSmallOf({ value: 2, },);
            expect(refusal,).toContain('--cpu-percent=2',);
            expect(refusal,).toContain('percentage of one processor, so 200 is two processors',);
            expect(refusal,).toContain(`smallest value this command accepts is ${String(MINIMUM_CPU_PERCENT_OF_A_RUN,)}`,);
            expect(refusal,).toContain('7223230 microseconds',);
            expect(refusal,).toContain('120000 ms',);
            expect(refusal,).toContain('24.08%',);
            expect(refusal,).toContain('doc/troubleshooting/pi-run-starts-that-ended-without-a-run.md',);
            expect(MINIMUM_CPU_PERCENT_BASIS,).toContain('7223230',);
          },
        },),
      ],
    },),
    describe({
      name: 'start-pi-run-in-a-worktree',
      children: [
        it({
          name: 'accepts the smallest value and refuses a smaller one before anything is made',
          fn: async () => {
            await using folder = await makeFolder();
            const runs = join(folder.path, 'runs',);
            await mkdir(runs, { recursive: true, },);
            await mkdir(join(folder.path, '.git',), { recursive: true, },);
            const accepted = parseWorktreeLauncherOptions({
              commandLine: launcherWords({
                folder: { path: folder.path, runs, },
                cpu: MINIMUM_CPU_PERCENT_OF_A_RUN,
              },),
              checkoutFolder: folder.path,
            },);
            expect(accepted.cpuPercent,).toBe(MINIMUM_CPU_PERCENT_OF_A_RUN,);
            expect(() => parseWorktreeLauncherOptions({
              commandLine: launcherWords({
                folder: { path: folder.path, runs, },
                cpu: MINIMUM_CPU_PERCENT_OF_A_RUN - 1,
              },),
              checkoutFolder: folder.path,
            },),).toThrow(`--cpu-percent=${String(MINIMUM_CPU_PERCENT_OF_A_RUN - 1,)} is too small`,);
            const ran = await runCommand({
              command: process.execPath,
              words: [
                LAUNCHER,
                ...launcherWords({
                  folder: { path: folder.path, runs, },
                  cpu: 2,
                },),
              ],
              cwd: folder.path,
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('--cpu-percent=2 is too small to start a Pi run',);
            expect(ran.stderr,).toContain('smallest value this command accepts is',);
            expect(ran.stderr,).toContain('7223230 microseconds',);
            // Nothing was made: no run folder, no worktree and no unit.
            expect(await readdir(runs,),).toEqual([],);
            expect(await readdir(folder.path,),).not.toContain('.claude',);
          },
        },),
      ],
    },),
    describe({
      name: 'start-pi-runs-from-a-batch-list',
      children: [
        it({
          name: 'reads an entry at the smallest value and refuses a batch entry below it before starting any entry',
          fn: async () => {
            await using folder = await makeFolder();
            const runs = join(folder.path, 'runs',);
            await mkdir(runs, { recursive: true, },);
            const accepted = batchEntriesIn({
              shown: JSON.stringify([{ name: 'a', branch: 'feat/a', cpuPercent: MINIMUM_CPU_PERCENT_OF_A_RUN, },],),
              listFile: join(runs, 'batch.json',),
            },);
            expect(accepted[0]?.cpuPercent,).toBe(MINIMUM_CPU_PERCENT_OF_A_RUN,);
            const listFile = join(folder.path, 'batch.json',);
            await writeFile(
              listFile,
              JSON.stringify([{ name: 'a', branch: 'feat/a', cpuPercent: 2, },],),
              'utf8',
            );
            const ran = await runCommand({
              command: process.execPath,
              words: [
                BATCH_COMMAND,
                `--batch-file=${listFile}`,
                `--runs-folder=${runs}`,
              ],
              cwd: folder.path,
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('--cpu-percent=2 is too small to start a Pi run',);
            expect(ran.stderr,).toContain('smallest value this command accepts is',);
            expect(ran.stderr,).toContain('7223230 microseconds',);
            expect(ran.stderr,).toContain('120000 ms',);
            expect(await readdir(runs,),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: 'write-a-prompt-and-its-batch-entry-from-a-frame',
      children: [
        it({
          name: 'refuses a too-small --cpu-percent and writes no prompt and no batch list, and writes a batch list at the smallest accepted value',
          fn: async () => {
            await using folder = await makeFolder();
            const runs = join(folder.path, 'runs',);
            await mkdir(runs, { recursive: true, },);
            await mkdir(join(folder.path, '.git',), { recursive: true, },);
            const body = join(folder.path, 'body.md',);
            const report = join(folder.path, 'report.md',);
            await writeFile(body, '## What this is\n\nA round.\n',);
            await writeFile(report, 'what was done.\n',);
            /**
             The words a frame command needs.

             @param cpu - the CPU value the command line names

             @returns the command's words
             */
            function wordsForCpu(cpu: number,): readonly string[] {
              return [
                '--frame=read-only-round',
                '--title=A round',
                '--name=a-cpu-quota-guard-round',
                '--branch=docs/a-cpu-quota-guard-round',
                `--body=${body}`,
                `--report=${report}`,
                `--runs-folder=${runs}`,
                `--cpu-percent=${String(cpu,)}`,
              ];
            }
            const refused = await runCommand({
              command: process.execPath,
              words: [
                FRAME_COMMAND,
                ...wordsForCpu(2),
              ],
              cwd: folder.path,
            },);
            expect(refused.status,).not.toBe(0,);
            expect(refused.stderr,).toContain('--cpu-percent=2 is too small to start a Pi run',);
            expect(refused.stderr,).toContain('percentage of one processor, so 200 is two processors',);
            expect(refused.stderr,).toContain(`smallest value this command accepts is ${String(MINIMUM_CPU_PERCENT_OF_A_RUN,)}`,);
            expect(refused.stderr,).toContain('7223230 microseconds',);
            // Neither the prompt nor the batch list was left in the runs folder.
            expect(await readdir(runs,),).toEqual([],);
            const accepted = await runCommand({
              command: process.execPath,
              words: [
                FRAME_COMMAND,
                ...wordsForCpu(MINIMUM_CPU_PERCENT_OF_A_RUN),
              ],
              cwd: folder.path,
            },);
            if (accepted.status !== 0) {
              throw new Error(`the accepted frame command failed with status ${String(accepted.status,)}: ${accepted.stderr}`,);
            }
            expect(accepted.status,).toBe(0,);
            const listed = (await readdir(runs,)).filter(function isABatch(entry,) {
              return entry.startsWith('batch-of-',);
            },);
            expect(listed,).toHaveLength(1,);
            const batch = JSON.parse(await readFile(
              join(runs, listed[0] ?? '',),
              'utf8',
            ),) as readonly { readonly cpuPercent?: number }[];
            expect(batch[0]?.cpuPercent,).toBe(MINIMUM_CPU_PERCENT_OF_A_RUN,);
          },
        },),
      ],
    },),
  ],
},);
