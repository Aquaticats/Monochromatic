/**
 Time to find the newest session grows with the number of session files, not
 with its square.

 A harness keeps one mapping file for each process it was started from and
 nothing has to remove them, so the fallback that reads them all runs over a
 folder that only gets larger. The timing runs one folder at two sizes in
 turns on this thread's processor time and checks the ratio of the two, never
 an absolute time. Work in proportion to the files measures near 2 and work in
 proportion to their square near 4. The files are held in memory, so what is
 compared is the work done on them.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowthAsync, } from '@monochromatic-dev/test-harness-core-expect/ts';

import { findByMostRecent, } from '../dist/final/node/index.mjs';
import { BY_PID_DIR, } from './test-support.ts';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 61 to 74, measured
 2.03 to 2.19. Keeping a copy of the names read so far for each file measured
 6.20.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

//endregion Bound

/**
 A folder of mapping files in memory, each newer than the one before it.

 @param count - Mapping files in the folder

 @returns Reader of the folder and the name of its newest file
 */
function folderOfMappings(count: number,): {
  readonly io: Parameters<typeof findByMostRecent<string>>[0]['io'];
  readonly newest: string;
} {
  /**
   File names, in the order they were written.
   */
  const names = Array.from(
    { length: count, },
    function nameAt(_unused, index,) {
      return String(index + 1,);
    },
  );
  return {
    io: {
      readDir: async function readDir(): Promise<readonly string[]> {
        return names;
      },
      readFile: async function readFile(path: string,): Promise<string> {
        return path;
      },
      statFile: async function statFile(path: string,): Promise<{ readonly mtimeMs: number; }> {
        return { mtimeMs: Number(path.slice(BY_PID_DIR.length + 1,),), };
      },
    },
    newest: `${BY_PID_DIR}/${String(count,)}`,
  };
}

await describe({
  name: findByMostRecent.name,
  concurrency: 1,
  children: [
    it({
      name: 'finds the newest mapping in time that grows with the number of files',
      fn: async () => {
        // Every file is read and compared with the newest so far: keeping a
        // growing list of them, or looking through the ones already read for
        // each new one, would take the square of the files.
        const {
          base,
          doubled,
          ratio,
        } = await expectLinearTimeGrowthAsync({
          grow: folderOfMappings,
          run: async ({
            io,
            newest,
          },) => {
            /**
             Content of the newest file, which the search must answer.
             */
            const mapping = await findByMostRecent({
              byPidDir: BY_PID_DIR,
              parseMapping: (raw,) => raw,
              ...(io === undefined ? {} : { io, }),
            },);
            expect(mapping,).toBe(newest,);
          },
          size: 10_000,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        console.log(
          `newest mapping: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
            String(doubled.size,)
          } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
        );
      },
    },),
  ],
},);
