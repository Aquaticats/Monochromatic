/**
 The old names `--cpu` and `cpu` are refused with a sentence naming the new names and the unit, and a launcher started before the
 rename still wakes or resumes its run because the run's own record names the session it continues.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  mkdir,
  mkdtemp,
  readdir,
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
  TASK_TIME_LIMIT_SECONDS,
  MINIMUM_CPU_PERCENT_OF_A_RUN,
  batchEntriesIn,
  carriedOverOldCpuOptionIn,
  oldCpuFieldRefusalOf,
  oldCpuOptionRefusalOf,
  parseWorktreeLauncherOptions,
  wakeResumeWordsOf,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 The worktree launcher's built entry.
 */
const LAUNCHER = new URL('../dist/final/node/start-pi-run-in-a-worktree.mjs', import.meta.url,).pathname;

/**
 The batch-list command's built entry.
 */
const BATCH_COMMAND = new URL('../dist/final/node/start-pi-runs-from-a-batch-list.mjs', import.meta.url,).pathname;

/**
 The frame writer's built entry.
 */
const FRAME_COMMAND = new URL('../dist/final/node/write-a-prompt-and-its-batch-entry-from-a-frame.mjs', import.meta.url,).pathname;

/**
 The session file the old run recorded.
 */
const RECORDED_SESSION = '/sessions/a-recorded.jsonl';

/**
 Makes a throwaway folder removed when the test ends.

 @returns the folder and its disposer
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
}> {
  const path = await mkdtemp(join(scratchRoot(), 'old-cpu-names-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs one built command without a shell.

 @param words - the command's words
 @param cwd - the folder it runs in

 @returns its status and both streams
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
 The words a launcher needs around the option under test.

 @param folder - the fixture folder
 @param cpuWords - the CPU option words the case writes

 @returns the launcher's words
 */
function launcherWords({
  folder,
  cpuWords,
}: {
  readonly folder: string;
  readonly cpuWords: readonly string[];
}): readonly string[] {
  return [
    '--name=a-round',
    '--branch=feat/a-round',
    '--prompt=/runs/a-prompt.md',
    ...cpuWords,
    '--memory=1G',
    '--tasks=10',
    '--wall=60',
    `--runs-folder=${join(folder, 'runs',)}`,
    `--checkout-folder=${folder}`,
  ];
}

await describe({
  name: '',
  children: [
    describe({
      name: oldCpuOptionRefusalOf.name,
      children: [
        it({
          name: 'names the new option and field, the unit and the value the caller gave',
          fn: async () => {
            const refusal = oldCpuOptionRefusalOf({ value: '200', },);
            expect(refusal,).toContain('--cpu-percent',);
            expect(refusal,).toContain('cpuPercent',);
            expect(refusal,).toContain('percentage of one processor, so 200 is two processors',);
            expect(refusal,).toContain('--cpu=200',);
            expect(refusal,).toContain('--cpu-percent=200',);
          },
        },),
      ],
    },),
    describe({
      name: oldCpuFieldRefusalOf.name,
      children: [
        it({
          name: 'names the new field and option, the unit and the value the caller gave',
          fn: async () => {
            const refusal = oldCpuFieldRefusalOf({ value: 200, },);
            expect(refusal,).toContain('cpuPercent',);
            expect(refusal,).toContain('--cpu-percent',);
            expect(refusal,).toContain('percentage of one processor, so 200 is two processors',);
            expect(refusal,).toContain('"cpu": 200',);
            expect(refusal,).toContain('"cpuPercent": 200',);
          },
        },),
      ],
    },),
    describe({
      name: 'start-pi-run-in-a-worktree',
      children: [
        it({
          name: 'refuses --cpu=200 before a worktree, a run folder or a unit, and names the new option and the value',
          fn: async () => {
            await using folder = await makeFolder();
            const runs = join(folder.path, 'runs',);
            await mkdir(runs, { recursive: true, },);
            await mkdir(join(folder.path, '.git',), { recursive: true, },);
            const ran = await runCommand({
              command: process.execPath,
              words: [
                LAUNCHER,
                ...launcherWords({
                  folder: folder.path,
                  cpuWords: ['--cpu=200',],
                },),
              ],
              cwd: folder.path,
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain(oldCpuOptionRefusalOf({ value: '200', },),);
            expect(await readdir(runs,),).toEqual([],);
            expect(await readdir(folder.path,),).not.toContain('.claude',);
          },
        },),
        it({
          name: 'carries old code\'s --cpu=400 over for a run whose own session record names the session file, then reads the new option',
          fn: async () => {
            await using folder = await makeFolder();
            const runs = join(folder.path, 'runs',);
            const runFolder = join(runs, 'a-round-1',);
            await mkdir(runFolder, { recursive: true, },);
            await writeFile(join(runFolder, 'session.json',), JSON.stringify({ sessionFile: RECORDED_SESSION, },),);
            const oldWords = [
              '--name=a-round',
              '--branch=feat/a-round',
              '--prompt=/runs/a-round-1/wake-prompt.md',
              '--cpu=400',
              '--memory=6G',
              '--tasks=2048',
              `--wall=${String(TASK_TIME_LIMIT_SECONDS,)}`,
              `--session=${RECORDED_SESSION}`,
              `--runs-folder=${runs}`,
            ];
            const carried = await carriedOverOldCpuOptionIn({ commandLine: oldWords, },);
            expect(carried,).toContain('--cpu-percent=400',);
            expect(carried,).not.toContain('--cpu=400',);
            const parsed = parseWorktreeLauncherOptions({
              commandLine: carried,
              checkoutFolder: folder.path,
            },);
            expect(parsed.cpuPercent,).toBe(400,);
            expect(parsed.session,).toBe(RECORDED_SESSION,);
          },
        },),
        it({
          name: 'carries old code\'s --cpu=400 over for a resume whose finished run summary names the session file',
          fn: async () => {
            await using folder = await makeFolder();
            const runs = join(folder.path, 'runs',);
            const runFolder = join(runs, 'a-round-1',);
            await mkdir(runFolder, { recursive: true, },);
            await writeFile(join(runFolder, 'summary.json',), JSON.stringify({
              endReason: 'idle',
              sessionStats: { sessionFile: RECORDED_SESSION, },
            },),);
            const oldWords = [
              '--name=a-round',
              '--branch=feat/a-round',
              '--prompt=/runs/a-round-prompt.md',
              '--cpu=400',
              '--memory=6G',
              '--tasks=2048',
              `--wall=${String(TASK_TIME_LIMIT_SECONDS,)}`,
              `--session=${RECORDED_SESSION}`,
              `--runs-folder=${runs}`,
              '--run=2',
            ];
            const carried = await carriedOverOldCpuOptionIn({ commandLine: oldWords, },);
            expect(carried,).toContain('--cpu-percent=400',);
          },
        },),
        it({
          name: 'refuses old code\'s --cpu=400 when no run record names the session, and refuses it with no session at all',
          fn: async () => {
            await using folder = await makeFolder();
            const runs = join(folder.path, 'runs',);
            await mkdir(join(runs, 'a-round-1',), { recursive: true, },);
            await mkdir(join(folder.path, '.git',), { recursive: true, },);
            const withoutRecord = await runCommand({
              command: process.execPath,
              words: [
                LAUNCHER,
                ...launcherWords({
                  folder: folder.path,
                  cpuWords: ['--cpu=400',],
                },),
              ],
              cwd: folder.path,
            },);
            expect(withoutRecord.status,).not.toBe(0,);
            expect(withoutRecord.stderr,).toContain(oldCpuOptionRefusalOf({ value: '400', },),);
            let otherSession: unknown;
            try {
              await carriedOverOldCpuOptionIn({
                commandLine: ['--name=a-round', '--cpu=400', '--session=/sessions/other.jsonl', `--runs-folder=${runs}`,],
              },);
            }
            catch (error) {
              otherSession = error;
            }
            expect(otherSession,).toBeInstanceOf(Error,);
            expect((otherSession as Error).message,).toContain('--cpu=400',);
            let noSession: unknown;
            try {
              await carriedOverOldCpuOptionIn({
                commandLine: ['--name=a-round', '--cpu=400', `--runs-folder=${runs}`,],
              },);
            }
            catch (error) {
              noSession = error;
            }
            expect(noSession,).toBeInstanceOf(Error,);
            expect((noSession as Error).message,).toContain('--cpu=400',);
          },
        },),
        it({
          name: 'has the new wake words carry --cpu-percent rather than the old name',
          fn: async () => {
            const words = wakeResumeWordsOf({
              commandLine: ['--name=a-round', '--cpu-percent=400', '--prompt=/runs/a.md',],
              wakePrompt: '/runs/a-1/wake-prompt.md',
              sessionFile: RECORDED_SESSION,
            },);
            expect(words,).toContain('--cpu-percent=400',);
            expect(words,).not.toContain('--cpu=400',);
          },
        },),
      ],
    },),
    describe({
      name: 'start-pi-runs-from-a-batch-list',
      children: [
        it({
          name: 'refuses a batch list with "cpu": 200 before making a run folder, naming the new field and the value',
          fn: async () => {
            await using folder = await makeFolder();
            const runs = join(folder.path, 'runs',);
            await mkdir(runs, { recursive: true, },);
            const listFile = join(folder.path, 'batch.json',);
            await writeFile(listFile, JSON.stringify([
              { name: 'a', branch: 'feat/a', cpu: 200, },
            ],), 'utf8',);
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
            expect(ran.stderr,).toContain('cpu is no longer read: use cpuPercent',);
            expect(ran.stderr,).toContain('percentage of one processor, so 200 is two processors',);
            expect(ran.stderr,).toContain('"cpu": 200',);
            expect(ran.stderr,).toContain('"cpuPercent": 200',);
            expect(await readdir(runs,),).toEqual([],);
            expect(() => batchEntriesIn({
              shown: JSON.stringify([{ name: 'a', branch: 'feat/a', cpu: 200, },],),
              listFile: 'batch.json',
            },),).toThrow('cpu is no longer read: use cpuPercent',);
          },
        },),
        it({
          name: 'reads cpuPercent at the smallest accepted value and still refuses a smaller one',
          fn: async () => {
            const accepted = batchEntriesIn({
              shown: JSON.stringify([
                { name: 'a', branch: 'feat/a', cpuPercent: MINIMUM_CPU_PERCENT_OF_A_RUN, },
              ],),
              listFile: 'batch.json',
            },);
            expect(accepted[0]?.cpuPercent,).toBe(MINIMUM_CPU_PERCENT_OF_A_RUN,);
            expect(() => batchEntriesIn({
              shown: JSON.stringify([{ name: 'a', branch: 'feat/a', cpuPercent: 2, },],),
              listFile: 'batch.json',
            },),).toThrow('--cpu-percent=2 is too small to start a Pi run',);
          },
        },),
      ],
    },),
    describe({
      name: 'write-a-prompt-and-its-batch-entry-from-a-frame',
      children: [
        it({
          name: 'refuses --cpu=200 before writing a prompt or a batch list',
          fn: async () => {
            await using folder = await makeFolder();
            const runs = join(folder.path, 'runs',);
            await mkdir(runs, { recursive: true, },);
            await mkdir(join(folder.path, '.git',), { recursive: true, },);
            const body = join(folder.path, 'body.md',);
            const report = join(folder.path, 'report.md',);
            await writeFile(body, '## What this is\n\nA round.\n',);
            await writeFile(report, 'what was done.\n',);
            const ran = await runCommand({
              command: process.execPath,
              words: [
                FRAME_COMMAND,
                '--frame=read-only-round',
                '--title=A round',
                '--name=a-round',
                '--branch=docs/a-round',
                `--body=${body}`,
                `--report=${report}`,
                `--runs-folder=${runs}`,
                '--cpu=200',
              ],
              cwd: folder.path,
            },);
            expect(ran.status,).not.toBe(0,);
            expect(ran.stderr,).toContain('--cpu is no longer read: use --cpu-percent',);
            expect(ran.stderr,).toContain('percentage of one processor, so 200 is two processors',);
            expect(ran.stderr,).toContain('--cpu=200',);
            expect(await readdir(runs,),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
