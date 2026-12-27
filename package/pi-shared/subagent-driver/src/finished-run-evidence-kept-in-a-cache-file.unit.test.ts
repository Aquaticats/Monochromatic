/**
 The finished runs' evidence is read once from the runs folder and kept in a cache file until a finished run's summary changes.

 @module
 */

import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { usingTempDirectory, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  type FinishedRunEvidence,
  evidenceFromFinishedRunsKept,
} from '../dist/final/node/index.mjs';

/**
 Writes a finished run folder holding a summary and a feed.

 @param runsFolder - folder holding finished runs

 @param name - the run folder's name

 @param totalMilliseconds - the run's recorded length
 */
async function writeFinishedRun({
  runsFolder,
  name,
  totalMilliseconds,
}: {
  readonly runsFolder: string;
  readonly name: string;
  readonly totalMilliseconds: number;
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
      endReason: 'idle',
      totalMilliseconds,
    },),
    'utf8',
  );
  await writeFile(
    join(folder, 'feed.jsonl',),
    `${JSON.stringify({ t: 0, kind: 'tool_start', tool: 'bash', },)}\n${JSON.stringify({ t: 1_000, kind: 'tool_end', tool: 'bash', },)}\n`,
    'utf8',
  );
}

await describe({
  name: evidenceFromFinishedRunsKept.name,
  children: [
    it({
      name: 'reads the finished runs once while no summary changed, and again after a run finishes',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'finished-evidence-cache-', },);
        /**
         The runs folder the cache sits beside.
         */
        const runsFolder = join(folder.path, 'runs',);
        await writeFinishedRun({
          runsFolder,
          name: 'first-1',
          totalMilliseconds: 60_000,
        },);
        /**
         How many times the evidence was computed from the finished runs' feeds.
         */
        let computations = 0;
        /**
         A stand-in for the read of every finished run's feed.
         */
        async function compute({ runsFolder: folderToRead }: { readonly runsFolder: string }): Promise<FinishedRunEvidence> {
          computations += 1;
          void folderToRead;
          return {
            finishedRuns: 1,
            toolCalls: 1,
          };
        }
        /**
         The first evidence read, which pays the computation.
         */
        const first = await evidenceFromFinishedRunsKept({
          runsFolder,
          compute,
        },);
        /**
         The second read while nothing changed, which answers from the cache file.
         */
        const second = await evidenceFromFinishedRunsKept({
          runsFolder,
          compute,
        },);
        expect(computations,).toBe(1,);
        expect(second,).toEqual(first,);
        await writeFinishedRun({
          runsFolder,
          name: 'second-1',
          totalMilliseconds: 120_000,
        },);
        await evidenceFromFinishedRunsKept({
          runsFolder,
          compute,
        },);
        expect(computations,).toBe(2,);
      },
    },),
    it({
      name: 'computes the evidence when the cache file is damaged, rather than failing',
      fn: async () => {
        await using folder = await usingTempDirectory({ prefix: 'finished-evidence-cache-damaged-', },);
        /**
         The runs folder whose cache file the test damages.
         */
        const runsFolder = join(folder.path, 'runs',);
        await mkdir(
          runsFolder,
          { recursive: true, },
        );
        await writeFile(
          join(folder.path, '.runs-finished-evidence.json',),
          'not json',
          'utf8',
        );
        /**
         The evidence the damaged cache makes the reader compute.
         */
        const evidence = await evidenceFromFinishedRunsKept({
          runsFolder,
          compute: async function compute(): Promise<FinishedRunEvidence> {
            return {
              finishedRuns: 0,
              toolCalls: 0,
            };
          },
        },);
        expect(evidence,).toEqual({
          finishedRuns: 0,
          toolCalls: 0,
        },);
      },
    },),
  ],
},);
