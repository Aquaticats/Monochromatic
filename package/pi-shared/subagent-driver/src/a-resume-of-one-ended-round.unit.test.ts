/**
 A round resumed with a note: the prompt, the entry that keeps the round's own session, the newest run's number, and the state a
 resume may not read as "ended".

 The prompt's words are the session's own, taken from the helper it wrote on 2026-12-01, and the state is read from a stand-in for
 the service manager: no unit of this account is asked.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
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
import {
  NO_SYNTHETIC_HOST_LOAD,
  RoundStateUnreadableError,
  newestRunNumberOf,
  resumeBatchNameOf,
  resumeEntryOf,
  resumePromptOf,
  roundStandingNow,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 A folder the test throws away, holding a runs folder, a home of its own and a stand-in `systemctl`.

 @param request - the rounds' entries, the runs that ended, and the state the stand-in manager gives

 @returns the folder and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ entries: [{ name: 'a-round', branch: 'feat/a-round' }], endedRuns: ['a-round-1'], state: 'inactive' },);
 ```
 */
async function makeFolder({
  entries,
  endedRuns,
  state,
}: {
  readonly entries: readonly Readonly<Record<string, unknown>>[];
  readonly endedRuns: readonly string[];
  readonly state: string;
}): Promise<{
  readonly path: string;
  readonly runs: string;
  readonly bins: string;
  readonly note: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-round-resume-',),);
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
  await writeFile(join(runs, 'batch-of-2026-11-29-the-rounds.json',), JSON.stringify(entries,),);
  await Promise.all(endedRuns.map(async function makeRun(name,) {
    await mkdir(join(runs, name,), { recursive: true, },);
    await writeFile(join(runs, name, 'summary.json',), JSON.stringify({ endReason: 'idle', },),);
  },));
  /**
   The stand-in manager, which prints the state the test gives it.
   */
  const systemctl = join(bins, 'systemctl',);
  await writeFile(systemctl, `#!/usr/bin/env bash\nprintf '%s\\n' ${JSON.stringify(state,)}\nexit ${state === 'active' ? '0' : '3'}\n`,);
  await chmod(systemctl, 0o700,);
  /**
   The note's file.
   */
  const note = join(path, 'note.md',);
  await writeFile(note, 'Finish the second of the three points the issue names.\n',);
  return {
    path,
    runs,
    bins,
    note,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the resume command as a program.

 @param request - the folder it reads and writes, the round and the slug

 @returns the status and both streams

 @example
 ```ts
 const ran = await runTheCommand({ folder, round: 'a-round', slug: 'the-note' },);
 ```
 */
async function runTheCommand({
  folder,
  round,
  slug,
}: {
  readonly folder: {
    readonly path: string;
    readonly runs: string;
    readonly bins: string;
    readonly note: string;
  };
  readonly round: string;
  readonly slug: string;
}): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      new URL('resume-one-ended-round-with-a-note-from-the-session.ts', import.meta.url,).pathname,
      `--round=${round}`,
      `--note=${folder.note}`,
      `--slug=${slug}`,
      `--runs-folder=${folder.runs}`,
      `--batch-file=${join(folder.runs, `batch-of-2026-12-02-one-round-resumed-with-a-note-${slug}.json`,)}`,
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
    describe({
      name: newestRunNumberOf.name,
      children: [
        it({
          name: 'reads the highest number of a round\'s run folders, and nothing for a round with none',
          fn: async () => {
            expect(newestRunNumberOf({ folders: ['a-round-1', 'a-round-3', 'a-round-2', 'a-round-not-a-number', 'b-round-9',], name: 'a-round', },),).toEqual({ number: 3, },);
            expect(newestRunNumberOf({ folders: ['b-round-1',], name: 'a-round', },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: resumeBatchNameOf.name,
      children: [
        it({
          name: 'names the batch of one resumed round after the slug it is given',
          fn: async () => {
            expect(resumeBatchNameOf({ slug: 'the-guards-list', },),).toBe('one-round-resumed-with-a-note-the-guards-list',);
          },
        },),
      ],
    },),
    describe({
      name: resumeEntryOf.name,
      children: [
        it({
          name: 'keeps the round\'s own name, branch and limits, names the prompt, and resumes the finished run\'s session',
          fn: async () => {
            expect(resumeEntryOf({
              entry: { name: 'a-round', branch: 'feat/a-round', cpuPercent: 200, memory: '8G', },
              prompt: 'a-round-resume-2-the-guards-list-prompt.md',
              finishedRun: 'a-round-1',
            },),).toEqual({
              name: 'a-round',
              branch: 'feat/a-round',
              cpuPercent: 200,
              memory: '8G',
              prompt: 'a-round-resume-2-the-guards-list-prompt.md',
              sessionOf: 'a-round-1',
            },);
          },
        },),
      ],
    },),
    describe({
      name: resumePromptOf.name,
      children: [
        it({
          name: 'names the branch the work is on, the note, the plain-git rule, the ban on synthetic host load and the scratch root',
          fn: async () => {
            /**
             The prompt the command writes.
             */
            const prompt = resumePromptOf({ branch: 'feat/a-round', body: 'Finish the second point.\n', },);
            expect(prompt,).toContain('Your branch `feat/a-round` is held unmerged');
            expect(prompt,).toContain('Finish the second point.',);
            expect(prompt,).toContain('Fetch and merge `origin/main` with plain `git merge origin/main`');
            expect(prompt,).toContain(NO_SYNTHETIC_HOST_LOAD,);
            expect(prompt,).toContain(`write scratch under \`\${HOME}/temp/agent\` (rule \`ATH\`)`,);
          },
        },),
      ],
    },),
    describe({
      name: roundStandingNow.name,
      children: [
        it({
          name: 'reads a unit that runs as running, one that ended as ended, and a manager that did not answer as a state no resume may read',
          fn: async () => {
            /**
             A stand-in for the manager, which prints the state the test gives it.
             */
            async function stateOf(state: string) {
              return {
                status: (state === 'active') ? 0 : (state === '') ? 4 : 3,
                stdout: `${state}\n`,
                stderr: (state === '') ? 'Failed to connect to bus\n' : '',
              };
            }

            expect(await roundStandingNow({
              run: async function active() {
                return await stateOf('active',);
              },
              unitName: 'pi-a.service',
            },),).toBe('running',);
            expect(await roundStandingNow({
              run: async function inactive() {
                return await stateOf('inactive',);
              },
              unitName: 'pi-a.service',
            },),).toBe('ended',);
            expect(await roundStandingNow({
              run: async function failed() {
                return await stateOf('failed',);
              },
              unitName: 'pi-a.service',
            },),).toBe('ended',);
            try {
              await roundStandingNow({
                run: async function unreadable() {
                  return await stateOf('',);
                },
                unitName: 'pi-a.service',
              },);
              throw new Error('a manager that did not answer was read as a round that ended',);
            }
            catch (caught) {
              expect(caught,).toBeInstanceOf(RoundStateUnreadableError,);
              expect(String(caught,),).toContain('Failed to connect to bus',);
              expect(String(caught,),).toContain('is not resumed',);
            }
          },
        },),
      ],
    },),
    describe({
      name: 'resume-one-ended-round-with-a-note-from-the-session',
      children: [
        it({
          name: 'writes the resume prompt and a batch of one entry that resumes the ended run\'s own session',
          fn: async () => {
            await using folder = await makeFolder({
              entries: [{ name: 'a-round', branch: 'feat/a-round', cpuPercent: 200, memory: '8G', },],
              endedRuns: ['a-round-1',],
              state: 'inactive',
            },);
            /**
             What the command printed.
             */
            const ran = await runTheCommand({
              folder,
              round: 'a-round',
              slug: 'the-guards-list',
            },);
            expect(ran.status,).toBe(0,);
            expect(ran.stdout,).toContain('resumes: a-round | run 2 | note of 10 words',);
            expect(ran.stdout,).toContain('BATCH one-round-resumed-with-a-note-the-guards-list',);
            /**
             The batch list it wrote.
             */
            const batch: unknown = JSON.parse(await readFile(join(folder.runs, 'batch-of-2026-12-02-one-round-resumed-with-a-note-the-guards-list.json',), 'utf8',),);
            expect(batch,).toEqual([{
              name: 'a-round',
              branch: 'feat/a-round',
              cpuPercent: 200,
              memory: '8G',
              prompt: 'a-round-resume-2-the-guards-list-prompt.md',
              sessionOf: 'a-round-1',
            },],);
            expect(await readFile(join(folder.runs, 'a-round-resume-2-the-guards-list-prompt.md',), 'utf8',),).toContain('Your branch `feat/a-round` is held unmerged');
          },
        },),
        it({
          name: 'refuses a round whose newest run wrote no summary, and a round the manager says runs now',
          fn: async () => {
            await using running = await makeFolder({
              entries: [{ name: 'a-round', branch: 'feat/a-round', },],
              endedRuns: ['a-round-1',],
              state: 'active',
            },);
            /**
             What the command answered about a round that runs.
             */
            const refused = await runTheCommand({
              folder: running,
              round: 'a-round',
              slug: 'the-guards-list',
            },);
            expect(refused.status,).not.toBe(0,);
            expect(refused.stderr,).toContain('runs now, so it is not resumed: a round gets one writer at a time.',);
            await using working = await makeFolder({
              entries: [{ name: 'a-round', branch: 'feat/a-round', },],
              endedRuns: [],
              state: 'inactive',
            },);
            await mkdir(join(working.runs, 'a-round-1',), { recursive: true, },);
            /**
             What the command answered about a round whose newest run has not ended.
             */
            const open = await runTheCommand({
              folder: working,
              round: 'a-round',
              slug: 'the-guards-list',
            },);
            expect(open.status,).not.toBe(0,);
            expect(open.stderr,).toContain('holds no summary.json, so it has not ended and is not resumed',);
          },
        },),
        it({
          name: 'refuses a round no batch list names, and a start that names two rounds',
          fn: async () => {
            await using folder = await makeFolder({
              entries: [
                { name: 'a-round', branch: 'feat/a-round', },
                { name: 'a-round-two', branch: 'feat/a-round-two', },
              ],
              endedRuns: ['a-round-1',],
              state: 'inactive',
            },);
            /**
             What the command answered for a start that two entries answer to.
             */
            const refused = await runTheCommand({
              folder,
              round: 'a-round',
              slug: 'the-guards-list',
            },);
            expect(refused.status,).not.toBe(0,);
            expect(refused.stderr,).toContain('batch entries name a round that begins a-round, and this resumes one',);
          },
        },),
      ],
    },),
  ],
},);
