/**
 The hold on a batch until every round it names has merged: the prompt a branch is read from, and the release itself.

 The control the issue names is here, at the command: a hold releases only when every round it names has merged, and a round that
 ended unmerged does not release it. `git` is a stand-in program on a `PATH` of the test's own, so no repository is read and nothing
 is fetched from anywhere.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readdir,
  readFile,
  rm,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 A folder the test throws away, holding a runs folder with two rounds' prompts, a waiting folder, a checkout marker and a stand-in
 `git`.

 @param request - which of the two rounds' branches the stand-in log says have merged

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ mergedBranches: ['feat/merged-round'] },);
 ```
 */
async function makeFolder({
  mergedBranches,
  promptedRounds,
}: {
  readonly mergedBranches: readonly string[];
  readonly promptedRounds?: readonly string[];
}): Promise<{
  readonly path: string;
  readonly runs: string;
  readonly waiting: string;
  readonly bins: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-batch-hold-',),);
  /**
   The runs folder, where each round's prompt lives.
   */
  const runs = join(path, 'runs',);
  /**
   The waiting folder of the starter of held batches.
   */
  const waiting = join(path, 'held',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  await Promise.all([runs, waiting, bins,].map(async function make(folder,) {
    await mkdir(folder, { recursive: true, },);
  },));
  await mkdir(join(path, '.git',), { recursive: true, },);
  /**
   The rounds whose prompts are written, which is both of the test's unless it names its own.
   */
  const rounds = promptedRounds ?? ['merged-round', 'ended-unmerged-round',];
  await Promise.all(rounds
    .map(async function writePrompt(round,) {
      await writeFile(join(runs, `${round}-prompt.md`,), `# ${round}\n\nWorktree \`/w\`, branch \`feat/${round}\`, made from \`main\`;\n`,);
    },));
  /**
   The stand-in git: a fetch that answers, and a log that names a merge only for the branches the test says have merged.
   */
  const git = join(bins, 'git',);
  await writeFile(git, [
    '#!/usr/bin/env bash',
    'if [ "$1" = "fetch" ]; then exit 0; fi',
    ...mergedBranches.map(function lineOf(branch,) {
      return `if [[ "$*" == *"${branch}"* ]]; then printf '%s\\n' 'abc1234'; exit 0; fi`;
    },),
    'exit 0',
  ].join('\n',),);
  await chmod(git, 0o700,);
  return {
    path,
    runs,
    waiting,
    bins,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the hold as a program.

 @param request - the folder it reads and writes, and how long it may wait

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheHold({ folder },);
 ```
 */
async function runTheHold({
  folder,
  rounds = ['merged-round', 'ended-unmerged-round',],
  boundSeconds = 1,
}: {
  readonly folder: {
    readonly path: string;
    readonly runs: string;
    readonly waiting: string;
    readonly bins: string;
  };
  readonly rounds?: readonly string[];
  readonly boundSeconds?: number;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the hold printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('hold-a-batch-until-every-named-round-has-merged.ts', import.meta.url,).pathname,
      '--order=98',
      '--batch=a-batch',
      ...rounds.flatMap(function wordsOf(round,) {
        return [`--round=${round}`,];
      },),
      `--waiting-folder=${folder.waiting}`,
      `--runs-folder=${folder.runs}`,
      `--bound-seconds=${String(boundSeconds,)}`,
      '--period-seconds=1',
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.path,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
      encoding: 'utf8',
      timeout: 120_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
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

await describe({
  name: 'hold-a-batch-until-every-named-round-has-merged',
  children: [
    it({
      name: 'holds the batch once every round it names has merged, under the order it is given and with the batch\'s name as its content',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: ['feat/merged-round', 'feat/ended-unmerged-round',],
        },);
        /**
         What the hold printed.
         */
        const ran = await runTheHold({
          folder,
          boundSeconds: 2,
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('the batch a-batch waits for the merges of 2 rounds',);
        expect(ran.stdout,).toContain('MERGED: merged-round as abc1234',);
        expect(ran.stdout).toContain('MERGED: ended-unmerged-round as abc1234',);
        expect(ran.stdout,).toContain('the batch a-batch is held at order 98',);
        expect(await readdir(folder.waiting,),).toEqual(['98-a-batch',],);
        expect(await readFile(join(folder.waiting, '98-a-batch',), 'utf8',),).toBe('a-batch\n',);
      },
    },),
    it({
      name: 'does not hold the batch when one round it names ended unmerged, and says which one did not merge',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: ['feat/merged-round',], },);
        /**
         What the hold printed.
         */
        const ran = await runTheHold({ folder, },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout,).toContain('MERGED: merged-round as abc1234',);
        expect(ran.stdout,).not.toContain('ended-unmerged-round as');
        expect(ran.stderr,).toContain('the batch a-batch is not held: merged:ended-unmerged-round did not merge before the bound of 1 seconds, so nothing starts for it.',);
        expect(await readdir(folder.waiting,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a round whose prompt names no branch, rather than waiting on it for ever',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: ['feat/merged-round',],
          promptedRounds: ['merged-round',],
        },);
        /**
         What the hold answered for a round no prompt names at all.
         */
        const ran = await runTheHold({
          folder,
          rounds: ['a-round-nobody-prompted',],
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stderr,).toContain('no prompt in');
        expect(ran.stderr,).toContain('names a branch for a-round-nobody-prompted');
        expect(await readdir(folder.waiting,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a line that names no round',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: [], },);
        try {
          await execFileAsync(process.execPath, [
            new URL('hold-a-batch-until-every-named-round-has-merged.ts', import.meta.url,).pathname,
            '--order=98',
            '--batch=a-batch',
            `--waiting-folder=${folder.waiting}`,
            `--runs-folder=${folder.runs}`,
          ], {
            cwd: folder.path,
            env: { PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,), HOME: folder.path, },
            encoding: 'utf8',
            timeout: 60_000,
          },);
          throw new Error('a hold with nothing to wait for was accepted',);
        }
        catch (caught) {
          /**
           What the failure carries.
           */
          const failure = caught as { readonly stderr?: unknown };
          expect(String(failure.stderr,),).toContain('--round names no round, so there is nothing to wait for.',);
        }
      },
    },),
  ],
},);
