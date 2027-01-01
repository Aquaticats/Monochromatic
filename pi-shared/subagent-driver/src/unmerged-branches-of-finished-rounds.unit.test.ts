/**
 The branches of finished rounds an integration lacks: one line per round whose branch no merge on `origin/main` names, and a round
 still going or a round no prompt names a branch for left as the command's own rules say.

 The control the issue names is here, at the command: a round that ended and whose branch no merge names is printed, and a round the
 integration merged is not. `git` is a stand-in program on a `PATH` of the test's own, so no repository is read and nothing is
 fetched from anywhere.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  rm,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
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
 The merge a stand-in `git log` prints for a branch the integration holds, in the form the command reads.
 */
const A_MERGE = 'abc1234';

/**
 A throwaway runs folder holding the rounds' prompts and their run folders, and a stand-in `git`.

 @param request - which of the rounds' branches the stand-in log says have merged, and which rounds wrote a summary

 @returns the folder, the runs folder and the stand-in folder, with how to remove them

 @example
 ```ts
 await using folder = await makeFolder({ mergedBranches: ['feat/merged-round'], finished: ['merged-round'] },);
 ```
 */
async function makeFolder({
  mergedBranches,
  finished,
  promptedRounds = ['merged-round', 'ended-unmerged-round', 'working-round', 'no-branch-round',],
}: {
  readonly mergedBranches: readonly string[];
  readonly finished: readonly string[];
  readonly promptedRounds?: readonly string[];
}): Promise<{
  readonly path: string;
  readonly runs: string;
  readonly bins: string;
  readonly checkout: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-unmerged-branches-',),);
  /**
   The runs folder, where each round's prompt and run folders live.
   */
  const runs = join(path, 'runs',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  /**
   The checkout every git call is made in, which the stand-in ignores.
   */
  const checkout = join(path, 'checkout',);
  await Promise.all([
    mkdir(runs, { recursive: true, },),
    mkdir(bins, { recursive: true, },),
    mkdir(checkout, { recursive: true, },),
  ],);
  await Promise.all(promptedRounds.map(async function writePrompt(round,) {
    // The prompt of the round that names no branch writes no branch, which is the state the command names rather than lists.
    /**
     The line the prompt writes, which names the branch of every round but the one that names none.
     */
    const branchLine = (round === 'no-branch-round')
      ? 'made from `main`;'
      : `branch \`feat/${round}\`, made from \`main\`;`;
    await writeFile(join(runs, `${round}-prompt.md`,), `# ${round}\n\nWorktree \`/w\`, ${branchLine}\n`,);
  },));
  await Promise.all(finished.map(async function makeRun(round,) {
    /**
     The round's run folder, whose summary is what makes it finished.
     */
    const runFolder = join(runs, `${round}-1`,);
    await mkdir(runFolder, { recursive: true, },);
    await writeFile(join(runFolder, 'summary.json',), JSON.stringify({ endReason: 'idle', turns: 3, },),);
  },));
  /**
   The stand-in git: a fetch that answers, and a log that names a merge only for the branches the test says have merged.
   */
  const git = join(bins, 'git',);
  await writeFile(git, [
    '#!/usr/bin/env bash',
    'if [ "$1" = "fetch" ]; then exit 0; fi',
    ...mergedBranches.map(function lineOf(branch,) {
      return `if [[ "$*" == *"${branch}"* ]]; then printf '%s\\n' '${A_MERGE}'; exit 0; fi`;
    },),
    'exit 0',
  ].join('\n',),);
  await chmod(git, 0o700,);
  return {
    path,
    runs,
    bins,
    checkout,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the listing as a program.

 @param request - folder the rounds stand in, and the command line it is given

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheListing({ folder },);
 ```
 */
async function runTheListing({
  folder,
}: {
  readonly folder: {
    readonly path: string;
    readonly runs: string;
    readonly bins: string;
    readonly checkout: string;
  };
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the listing printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('list-unmerged-branches-of-finished-rounds.ts', import.meta.url,).pathname,
      `--runs-folder=${folder.runs}`,
      `--checkout-folder=${folder.checkout}`,
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.path,
        DBUS_SESSION_BUS_ADDRESS: '',
      },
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
  name: '',
  children: [
    it({
      name: 'prints the finished round whose branch no merge names, and not the round the integration merged',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: ['feat/merged-round',],
          finished: ['merged-round', 'ended-unmerged-round',],
        },);
        /**
         What the listing printed.
         */
        const ran = await runTheListing({ folder, },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('UNMERGED: ended-unmerged-round (feat/ended-unmerged-round, 1 run ended)',);
        expect(ran.stdout,).not.toContain('UNMERGED: merged-round',);
        expect(ran.stdout,).toContain('1 of 2 finished rounds have a branch no merge on origin/main names',);
        expect(ran.stderr,).toBe('',);
      },
    },),
    it({
      name: 'leaves out a round still going, whose run folders hold no summary, and a round no prompt names a branch for',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: [],
          finished: ['ended-unmerged-round',],
        },);
        /**
         What the listing printed.
         */
        const ran = await runTheListing({ folder, },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).not.toContain('working-round',);
        expect(ran.stdout,).toContain('1 of 1 finished rounds',);
        expect(ran.stdout,).not.toContain('no-branch-round',);
      },
    },),
    it({
      name: 'says which finished round no prompt names a branch for, and ends non-zero, because its merge cannot be read',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: [],
          finished: ['no-branch-round',],
        },);
        /**
         What the listing printed.
         */
        const ran = await runTheListing({ folder, },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toContain('no-branch-round: no prompt of it names a branch',);
        expect(ran.stdout,).toContain('0 of 1 finished rounds',);
      },
    },),
    it({
      name: 'reads a resumed round once, under the name its first prompt gives it',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: [],
          finished: ['ended-unmerged-round',],
        },);
        /**
         The resume's prompt, which names the same branch as the prompt it resumes.
         */
        await writeFile(join(folder.runs, 'ended-unmerged-round-resume-2-a-note-prompt.md',), [
          '# the resume',
          '',
          'Worktree `/w`, branch `feat/ended-unmerged-round`, made from `main`;',
          '',
        ].join('\n',),);
        /**
         What the listing printed.
         */
        const ran = await runTheListing({ folder, },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout,).toContain('UNMERGED: ended-unmerged-round',);
        expect(ran.stdout.split('UNMERGED: ended-unmerged-round',),).toHaveLength(2,);
        expect(ran.stdout,).toContain('1 of 1 finished rounds',);
      },
    },),
    it({
      name: 'says so when the fetch answered nothing, and still reads the merges the last fetch left',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: ['feat/merged-round',],
          finished: ['merged-round',],
        },);
        /**
         The stand-in git, rewritten to refuse the fetch.
         */
        await writeFile(join(folder.bins, 'git',), [
          '#!/usr/bin/env bash',
          String.raw`if [ "$1" = "fetch" ]; then printf '%s\n' "no such remote" >&2; exit 2; fi`,
          `if [[ "$*" == *"feat/merged-round"* ]]; then printf '%s\\n' '${A_MERGE}'; exit 0; fi`,
          'exit 0',
        ].join('\n',),);
        await chmod(join(folder.bins, 'git',), 0o700,);
        /**
         What the listing printed.
         */
        const ran = await runTheListing({ folder, },);
        expect(ran.status,).toBe(0,);
        expect(ran.stderr,).toContain('git fetch origin answered 2: no such remote, so origin/main is read as the last fetch left it',);
        expect(ran.stdout,).toContain('0 of 1 finished rounds',);
      },
    },),
    it({
      name: 'refuses an option it does not read, rather than reading it as a folder',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: [],
          finished: [],
        },);
        try {
          await execFileAsync(process.execPath, [
            new URL('list-unmerged-branches-of-finished-rounds.ts', import.meta.url,).pathname,
            `--runs-folder=${folder.runs}`,
            '--since=yesterday',
          ], {
            cwd: folder.path,
            env: {
              PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
              HOME: folder.path,
              DBUS_SESSION_BUS_ADDRESS: '',
            },
            encoding: 'utf8',
            timeout: 60_000,
          },);
          throw new Error('an option the command does not read was accepted',);
        }
        catch (caught) {
          /**
           What the failure carries.
           */
          const failure = caught as { readonly stderr?: unknown };
          expect(String(failure.stderr,),).toContain('reads --runs-folder and --checkout-folder and nothing else, and it was given --since=yesterday',);
        }
      },
    },),
  ],
},);
