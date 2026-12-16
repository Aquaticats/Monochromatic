/**
 The wait on the rounds a session acts on, at the command: its item kinds, the line it prints for each that fired, and the line
 it prints when none did.

 The control the issue names is here: a wait that names several rounds says which one fired. `git` is a stand-in on a `PATH` of the
 test's own, so no repository is read and nothing is fetched.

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
 The `modelError` of a run the writer pool cut, built the way the producer builds it: the opening `There is no eligible
 writer-pool member: ` and then one clause per member, as
 `doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md` records the first sighting of it.
 */
const CUT_BY_THE_POOL = 'There is no eligible writer-pool member: qwen is held';

/**
 One run the fixture writes.
 */
type RunToWrite = {
  /**
   The run folder's name, which is a round's name and the attempt's number.
   */
  readonly name: string;

  /**
   The summary's text exactly as the fixture leaves it: a whole summary for every run the driver wrote, a file cut in half for the
   one no write of the driver leaves, and nothing at all for a run still going.
   */
  readonly summary?: string;
};

/**
 The runs the fixture writes: a run that ended on its own terms, a run whose last answer held no words, a run the run's own wall
 clock ended, one the pool cut, one whose summary is not whole, and a round whose first run finished and whose second is going.
 */
const RUNS: readonly RunToWrite[] = [
  { name: 'ended-round-1', summary: JSON.stringify({ endReason: 'idle', },), },
  { name: 'no-words-round-1', summary: JSON.stringify({ endReason: 'empty-answer', },), },
  { name: 'deadline-round-1', summary: JSON.stringify({ endReason: 'wall-clock', },), },
  { name: 'cut-round-1', summary: JSON.stringify({ endReason: 'model-error', modelError: CUT_BY_THE_POOL, },), },
  { name: 'not-whole-round-1', summary: '{"endReason":', },
  { name: 'working-round-1', summary: JSON.stringify({ endReason: 'idle', },), },
  { name: 'working-round-2', },
];

/**
 A folder the test throws away, holding a runs folder with three rounds' prompts and the runs listed above, and a stand-in `git`.

 @param request - which branches the stand-in log says have merged, and which merge a reopened log names

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ mergedBranches: ['feat/a-round'] },);
 ```
 */
async function makeFolder({
  mergedBranches,
  mergesAfter,
}: {
  readonly mergedBranches: readonly string[];
  readonly mergesAfter?: Readonly<Record<string, string>>;
}): Promise<{
  readonly path: string;
  readonly runs: string;
  readonly bins: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-round-wait-',),);
  /**
   The runs folder.
   */
  const runs = join(path, 'runs',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  await mkdir(runs, { recursive: true, },);
  await mkdir(bins, { recursive: true, },);
  await mkdir(join(path, '.git',), { recursive: true, },);
  await Promise.all(['a-round', 'b-round', 'ended-round',].map(async function writePrompt(round,) {
    await writeFile(join(runs, `${round}-prompt.md`,), `# ${round}\n\nWorktree \`/w\`, branch \`feat/${round}\`, made from \`main\`;\n`,);
  },));
  await Promise.all(RUNS.map(async function writeRun(run,) {
    await mkdir(join(runs, run.name,), { recursive: true, },);
    if (run.summary !== undefined) {
      await writeFile(join(runs, run.name, 'summary.json',), run.summary,);
    }
  },));
  /**
   The stand-in git: a fetch that answers, a log that names a merge for the branches the test says have merged, and one that names a
   merge after a commit for the branches it says reopened.
   */
  const git = join(bins, 'git',);
  await writeFile(git, [
    '#!/usr/bin/env bash',
    'if [ "$1" = "fetch" ]; then exit 0; fi',
    ...mergedBranches.map(function lineOf(branch,) {
      return `if [[ "$*" == *"${branch}"* ]] && [[ "$*" != *"..origin/main"* ]]; then printf '%s\\n' 'abc1234 2026-12-01T07:00:00-05:00'; exit 0; fi`;
    },),
    ...Object.entries(mergesAfter ?? {},)
      .map(function lineOf([branch, merge,],) {
        return `if [[ "$*" == *"${branch}"* ]] && [[ "$*" == *"..origin/main"* ]]; then printf '%s\\n' '${merge} 2026-12-02T07:00:00-05:00'; exit 0; fi`;
      },),
    'exit 0',
  ].join('\n',),);
  await chmod(git, 0o700,);
  return {
    path,
    runs,
    bins,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the wait as a program.

 @param request - the folder it reads, the items it waits on, and how long it may wait

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheWait({ folder, items: ['merged:a-round'] },);
 ```
 */
async function runTheWait({
  folder,
  items,
  boundSeconds = 2,
}: {
  readonly folder: {
    readonly path: string;
    readonly runs: string;
    readonly bins: string;
  };
  readonly items: readonly string[];
  readonly boundSeconds?: number;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the wait printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('wait-for-the-rounds-a-session-acts-on.ts', import.meta.url,).pathname,
      `--bound-seconds=${String(boundSeconds,)}`,
      ...items.flatMap(function wordsOf(item,) {
        return [`--item=${item}`,];
      },),
      `--runs-folder=${folder.runs}`,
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
  name: 'wait-for-the-rounds-a-session-acts-on',
  children: [
    it({
      name: 'a wait that names several rounds says which one fired, by the round\'s own name',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: ['feat/a-round',], },);
        /**
         What the wait printed.
         */
        const ran = await runTheWait({
          folder,
          items: ['merged:a-round', 'merged:b-round',],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout.trim(),).toBe('MERGED: a-round as abc1234 2026-12-01T07:00:00-05:00',);
        expect(ran.stdout,).not.toContain('b-round',);
      },
    },),
    it({
      name: 'names each of two rounds that came true in one pass, one line each',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: ['feat/a-round', 'feat/b-round',],
        },);
        /**
         What the wait printed.
         */
        const ran = await runTheWait({
          folder,
          items: ['merged:a-round', 'merged:b-round',],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout.split('\n',)
          .filter(function saysSomething(line,) {
            return line !== '';
          },),).toEqual([
            'MERGED: a-round as abc1234 2026-12-01T07:00:00-05:00',
            'MERGED: b-round as abc1234 2026-12-01T07:00:00-05:00',
          ],);
      },
    },),
    it({
      name: 'reads a round that ended by its summary, and says how many of its runs hold one',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: [], },);
        /**
         What the wait printed.
         */
        const ran = await runTheWait({
          folder,
          items: ['ended:ended-round',],
        },);
        expect(ran.stdout.trim(),).toBe('ENDED: ended-round (1 run(s) with a summary)',);
      },
    },),
    it({
      name: 'reads a round merged again after a named merge, and names the merge it found',
      fn: async () => {
        await using folder = await makeFolder({
          mergedBranches: [],
          mergesAfter: { 'feat/a-round': 'def5678', },
        },);
        /**
         What the wait printed.
         */
        const ran = await runTheWait({
          folder,
          items: ['merged-after:abc1234:a-round',],
        },);
        expect(ran.stdout.trim(),).toBe('MERGED AGAIN: a-round as def5678 2026-12-02T07:00:00-05:00',);
      },
    },),
    it({
      name: 'says none of its items came true before its bound, and exits non-zero so a session reads it as a wait that gave up',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: [], },);
        /**
         What the wait printed.
         */
        const ran = await runTheWait({
          folder,
          items: ['merged:a-round', 'ended:b-round',],
          boundSeconds: 1,
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout.trim(),).toBe('none of 2 items came true before the bound of 1 seconds',);
      },
    },),
    it({
      name: 'refuses an item kind this package does not read, rather than reading every unknown kind as a merge',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: ['feat/a-round',], },);
        /**
         What the wait answered.
         */
        const ran = await runTheWait({
          folder,
          items: ['a-merge-that-nobody-reads:a-round',],
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stderr,).toContain('a waited item names no kind this command reads: it reads merged, ended, ended-count, end-reason, merged-after',);
      },
    },),

    //region A round's ending, told apart from a cut

    it({
      name: 'does not announce a round the pool cut as one that ended, and says nothing of it until its bound',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: [], },);
        /**
         What the wait printed.
         */
        const ran = await runTheWait({
          folder,
          items: ['end-reason:cut-round',],
          boundSeconds: 1,
        },);
        // A cut round belongs to the loop that starts cut rounds again, so this wait neither names it nor speaks for it: it stays
        // silent for its whole bound and gives up the way a wait that saw nothing gives up.
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout.trim(),).toBe('none of 1 items came true before the bound of 1 seconds',);
        expect(ran.stdout,).not.toContain('cut-round',);
        expect(ran.stdout,).not.toContain('ENDED',);
      },
    },),
    it({
      name: 'names a round that ended without finishing with its reason, and says of `empty-answer` that it is resumed with a note',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: [], },);
        /**
         What the wait printed.
         */
        const ran = await runTheWait({
          folder,
          items: ['end-reason:no-words-round', 'end-reason:deadline-round',],
        },);
        /**
         The words the record gives for `empty-answer`, which its line carries and no other line does. It is copied from the record
         the handover held at `89b46b08d5^` in `doc/handover/cli-git-rust-implementation.md`, whose state entries are rewritten.
         */
        const resumedWithANote =
          'such a run is not finished, no loop resumes it, and the session\'s wait names it so that it is resumed with a note.';
        expect(ran.status,).toBe(0,);
        expect(ran.stdout.split('\n',)
          .filter(function saysSomething(line,) {
            return line !== '';
          },),).toEqual([
            `DID NOT FINISH: no-words-round (its newest run ended empty-answer: ${resumedWithANote})`,
            'DID NOT FINISH: deadline-round (its newest run ended wall-clock)',
          ],);
      },
    },),
    it({
      name: 'announces a round that ended on its own terms as finished',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: [], },);
        /**
         What the wait printed.
         */
        const ran = await runTheWait({
          folder,
          items: ['end-reason:ended-round',],
        },);
        expect(ran.status,).toBe(0,);
        expect(ran.stdout.trim(),).toBe('FINISHED: ended-round (its newest run ended idle)',);
      },
    },),
    it({
      name: 'names no round whose newest run has not ended, though an earlier run of it finished',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: [], },);
        /**
         What the wait printed.
         */
        const ran = await runTheWait({
          folder,
          items: ['end-reason:working-round',],
          boundSeconds: 1,
        },);
        // The round went on to a second run, and the summary of its first says where the round stood then: a line here would name
        // a run that finished while the round works, which is the wrong state to bring a session back on.
        expect(ran.status,).not.toBe(0,);
        expect(ran.stdout.trim(),).toBe('none of 1 items came true before the bound of 1 seconds',);
        expect(ran.stdout,).not.toContain('working-round',);
      },
    },),
    it({
      name: 'names a summary whose reason cannot be read, instead of announcing it or staying silent',
      fn: async () => {
        await using folder = await makeFolder({ mergedBranches: [], },);
        /**
         What the wait answered.
         */
        const ran = await runTheWait({
          folder,
          items: ['end-reason:not-whole-round',],
        },);
        expect(ran.status,).not.toBe(0,);
        // The folder is named, so a session reads which run folder holds the file it cannot act on, and it is not announced as a
        // round that finished, not announced as one that did not, and not passed over in silence as a cut round is.
        expect(ran.stderr,).toContain(join(folder.runs, 'not-whole-round-1', 'summary.json',),);
        expect(ran.stderr,).toContain('holds a summary whose end reason could not be read',);
        expect(ran.stdout,).toBe('',);
      },
    },),

    //endregion A round's ending, told apart from a cut
  ],
},);
