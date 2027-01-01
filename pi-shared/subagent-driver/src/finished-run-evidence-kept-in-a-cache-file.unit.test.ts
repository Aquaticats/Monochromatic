/**
 The finished runs' evidence remembers each run's numbers by its summary's stamp, so a new start reads only the feeds of new or
 changed runs and drops runs that are gone.

 @module
 */

import {
  mkdir,
  readFile,
  rm,
  stat,
  writeFile,
} from 'node:fs/promises';
import {
  basename,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  closedCallTimesIn,
  evidenceFromFinishedRunsKept,
  evidenceFromRunsFolder,
  evidenceKeptOfFinishedRuns,
} from '../dist/final/node/index.mjs';

/**
 One ended call a test writes into a finished run's feed.
 */
type FixtureCall = {
  /**
   When the call started, in milliseconds into the run.
   */
  readonly startedMilliseconds: number;

  /**
   When the call ended, in milliseconds into the run.
   */
  readonly endedMilliseconds: number;
};

/**
 One call that took a second.
 */
const ONE_SECOND_CALL: readonly FixtureCall[] = [{
  startedMilliseconds: 0,
  endedMilliseconds: 1_000,
},];

/**
 Writes a finished run folder holding a summary and, unless the test asks for none, a feed.

 @param runsFolder - folder holding finished runs

 @param name - the run folder's name

 @param totalMilliseconds - the run's recorded length

 @param endReason - why the run ended

 @param calls - the ended calls whose lines the feed holds

 @param withFeed - whether the feed file is written
 */
async function writeFinishedRun({
  runsFolder,
  name,
  totalMilliseconds,
  endReason = 'idle',
  calls = ONE_SECOND_CALL,
  withFeed = true,
}: {
  readonly runsFolder: string;
  readonly name: string;
  readonly totalMilliseconds: number;
  readonly endReason?: string;
  readonly calls?: readonly FixtureCall[];
  readonly withFeed?: boolean;
}): Promise<void> {
  /**
   The run's own folder.
   */
  const folder = join(
    runsFolder,
    name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  await writeFile(
    join(folder, 'summary.json',),
    JSON.stringify({
      endReason,
      totalMilliseconds,
    },),
    'utf8',
  );
  if (withFeed) {
    /**
     The feed lines of the calls the run ended.
     */
    const lines = calls.flatMap(function linesOf(call,) {
      return [
        JSON.stringify({
          t: call.startedMilliseconds,
          kind: 'tool_start',
          tool: 'bash',
        },),
        JSON.stringify({
          t: call.endedMilliseconds,
          kind: 'tool_end',
          tool: 'bash',
        },),
      ];
    },);
    await writeFile(
      join(folder, 'feed.jsonl',),
      `${lines.join('\n',)}\n`,
      'utf8',
    );
  }
}

await describe({
  name: evidenceFromFinishedRunsKept.name,
  children: [
    it({
      name: 'reads only the feed of one new finished run when one run finished since the memory was written',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'finished-evidence-cache-', },);
        /**
         The runs folder whose memory file the test watches.
         */
        const runsFolder = join(folder.path, 'runs',);
        await writeFinishedRun({
          runsFolder,
          name: 'first-1',
          totalMilliseconds: 60_000,
        },);
        await writeFinishedRun({
          runsFolder,
          name: 'second-1',
          totalMilliseconds: 120_000,
        },);
        /**
         The feed folders the memory read. It reads several at once, so their order says nothing.
         */
        const feedsRead: string[] = [];
        /**
         The run numbers reader, which records each feed folder it reads.
         */
        async function closedCallTimes(where: string,): Promise<readonly number[]> {
          feedsRead.push(basename(where,),);
          return await closedCallTimesIn(where,);
        }
        /**
         The first reading, which remembers both runs.
         */
        const first = await evidenceFromFinishedRunsKept({
          runsFolder,
          closedCallTimes,
        },);
        expect(feedsRead.toSorted(),).toEqual(['first-1', 'second-1',],);
        expect(first.finishedRuns,).toBe(2,);
        feedsRead.length = 0;
        await writeFinishedRun({
          runsFolder,
          name: 'third-1',
          totalMilliseconds: 180_000,
        },);
        /**
         The next reading after exactly one more finished run.
         */
        const second = await evidenceFromFinishedRunsKept({
          runsFolder,
          closedCallTimes,
        },);
        expect(feedsRead,).toEqual(['third-1',],);
        expect(second.finishedRuns,).toBe(3,);
        expect(second.toolCalls,).toBe(3,);
      },
    },),
    it({
      name: 'reads only a changed run and no run when one is removed, and drops the removed run from the memory',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'finished-evidence-cache-change-', },);
        /**
         The runs folder the test changes.
         */
        const runsFolder = join(folder.path, 'runs',);
        await writeFinishedRun({
          runsFolder,
          name: 'first-1',
          totalMilliseconds: 60_000,
        },);
        await writeFinishedRun({
          runsFolder,
          name: 'second-1',
          totalMilliseconds: 60_000,
        },);
        await writeFinishedRun({
          runsFolder,
          name: 'third-1',
          totalMilliseconds: 60_000,
        },);
        /**
         The feed folders the memory read.
         */
        const feedsRead: string[] = [];
        /**
         The run numbers reader, which records each feed folder it reads.
         */
        async function closedCallTimes(where: string,): Promise<readonly number[]> {
          feedsRead.push(basename(where,),);
          return await closedCallTimesIn(where,);
        }
        await evidenceFromFinishedRunsKept({
          runsFolder,
          closedCallTimes,
        },);
        feedsRead.length = 0;
        await writeFinishedRun({
          runsFolder,
          name: 'second-1',
          totalMilliseconds: 7_000_000,
          calls: [
            {
              startedMilliseconds: 0,
              endedMilliseconds: 1_000,
            },
            {
              startedMilliseconds: 0,
              endedMilliseconds: 2_000,
            },
          ],
        },);
        /**
         The reading after one run's summary and feed changed.
         */
        const changed = await evidenceFromFinishedRunsKept({
          runsFolder,
          closedCallTimes,
        },);
        expect(feedsRead,).toEqual(['second-1',],);
        expect(changed.toolCalls,).toBe(4,);
        feedsRead.length = 0;
        await rm(
          join(runsFolder, 'third-1',),
          { recursive: true, force: true, },
        );
        /**
         The reading after one run folder was removed.
         */
        const removed = await evidenceFromFinishedRunsKept({
          runsFolder,
          closedCallTimes,
        },);
        expect(feedsRead,).toEqual([],);
        expect(removed.finishedRuns,).toBe(2,);
        expect(removed.toolCalls,).toBe(3,);
        /**
         The memory file's text.
         */
        const memory = await readFile(
          join(folder.path, '.runs-finished-evidence.json',),
          'utf8',
        );
        expect(memory.split('\n',)[0],).toBe('{"format":1}',);
        expect(memory,).not.toContain('third-1',);
      },
    },),
    it({
      name: 'counts a damaged file and a file of another format as nothing remembered, and writes the format line back',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'finished-evidence-cache-damaged-', },);
        /**
         The runs folder whose memory file the test damages.
         */
        const runsFolder = join(folder.path, 'runs',);
        await writeFinishedRun({
          runsFolder,
          name: 'first-1',
          totalMilliseconds: 60_000,
        },);
        /**
         The memory file beside the runs folder.
         */
        const memoryFile = join(folder.path, '.runs-finished-evidence.json',);
        /**
         The feed folders the memory read.
         */
        const feedsRead: string[] = [];
        /**
         The run numbers reader, which records each feed folder it reads.
         */
        async function closedCallTimes(where: string,): Promise<readonly number[]> {
          feedsRead.push(basename(where,),);
          return await closedCallTimesIn(where,);
        }
        await writeFile(
          memoryFile,
          'not json',
          'utf8',
        );
        /**
         The evidence read after the damaged file.
         */
        const damaged = await evidenceFromFinishedRunsKept({
          runsFolder,
          closedCallTimes,
        },);
        expect(feedsRead,).toEqual(['first-1',],);
        expect(damaged,).toEqual(await evidenceFromRunsFolder({ runsFolder, },),);
        expect((await readFile(
          memoryFile,
          'utf8',
        )).split('\n',)[0],).toBe('{"format":1}',);
        feedsRead.length = 0;
        await writeFile(
          memoryFile,
          '{"format":2}\n',
          'utf8',
        );
        await evidenceFromFinishedRunsKept({
          runsFolder,
          closedCallTimes,
        },);
        expect(feedsRead,).toEqual(['first-1',],);
        feedsRead.length = 0;
        await writeFile(
          memoryFile,
          '{"format":1}\n{"folder":"first-1"}\n',
          'utf8',
        );
        await evidenceFromFinishedRunsKept({
          runsFolder,
          closedCallTimes,
        },);
        expect(feedsRead,).toEqual(['first-1',],);
      },
    },),
    it({
      name: 'gives the same evidence as the direct way over several runs with different summaries and feeds',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'finished-evidence-cache-same-', },);
        /**
         The made-up runs folder.
         */
        const runsFolder = join(folder.path, 'runs',);
        await writeFinishedRun({
          runsFolder,
          name: 'idle-1',
          totalMilliseconds: 60_000,
          calls: [
            {
              startedMilliseconds: 0,
              endedMilliseconds: 1_000,
            },
            {
              startedMilliseconds: 0,
              endedMilliseconds: 300_000,
            },
          ],
        },);
        await writeFinishedRun({
          runsFolder,
          name: 'wall-clock-1',
          totalMilliseconds: 720_000,
          endReason: 'wall-clock',
          calls: [
            {
              startedMilliseconds: 0,
              endedMilliseconds: 600_000,
            },
          ],
        },);
        await writeFinishedRun({
          runsFolder,
          name: 'model-error-1',
          totalMilliseconds: 40_000,
          endReason: 'model-error',
          calls: [{
            startedMilliseconds: 0,
            endedMilliseconds: 20_000,
          },],
        },);
        await writeFinishedRun({
          runsFolder,
          name: 'prompt-rejected-1',
          totalMilliseconds: 30_000,
          endReason: 'prompt-rejected',
          withFeed: false,
        },);
        await mkdir(
          join(runsFolder, 'still-going-1',),
          { recursive: true, },
        );
        expect(await evidenceKeptOfFinishedRuns({ runsFolder, },),).toEqual(await evidenceFromRunsFolder({ runsFolder, },),);
        await writeFinishedRun({
          runsFolder,
          name: 'idle-2',
          totalMilliseconds: 90_000,
          calls: [{
            startedMilliseconds: 0,
            endedMilliseconds: 10_000,
          },],
        },);
        expect(await evidenceKeptOfFinishedRuns({ runsFolder, },),).toEqual(await evidenceFromRunsFolder({ runsFolder, },),);
      },
    },),
    it({
      name: 'does not rewrite the memory file when nothing changed',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'finished-evidence-cache-unchanged-', },);
        /**
         The runs folder whose memory file the test watches.
         */
        const runsFolder = join(folder.path, 'runs',);
        await writeFinishedRun({
          runsFolder,
          name: 'first-1',
          totalMilliseconds: 60_000,
        },);
        await evidenceKeptOfFinishedRuns({ runsFolder, },);
        /**
         The memory file beside the runs folder.
         */
        const memoryFile = join(folder.path, '.runs-finished-evidence.json',);
        /**
         The memory file's metadata before a reading with nothing changed.
         */
        const before = await stat(
          memoryFile,
          { bigint: true, },
        );
        await evidenceKeptOfFinishedRuns({ runsFolder, },);
        /**
         The memory file's metadata after that reading.
         */
        const after = await stat(
          memoryFile,
          { bigint: true, },
        );
        expect(after.ino,).toBe(before.ino,);
        expect(after.mtimeNs,).toBe(before.mtimeNs,);
      },
    },),
  ],
},);
