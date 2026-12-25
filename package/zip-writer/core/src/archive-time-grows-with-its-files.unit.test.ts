/**
 Time to build a ZIP archive grows with what goes into it, not with its square.

 An archive of an exported design holds very many files and some large ones,
 so each timing builds one shape at two sizes in turns on this thread's
 processor time and checks the ratio of the two, never an absolute time. Work
 in proportion to the input measures near 2 and work in proportion to its
 square near 4.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import { ZipWriter, } from '../dist/final/node/index.mjs';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 80 to 93, measured
 1.96 to 2.72. The same shapes measured 3.24 and more when their code took the
 square of the input.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Modification time every entry carries, so no round reads a clock.
 */
const MODIFIED_AT = new Date('2026-01-01T00:00:00.000Z',);

//endregion Bound

/**
 Builds one archive of the named files.

 @param files - Path and content of each file

 @returns Bytes of the archive
 */
function archiveOf(files: readonly (readonly [string, Uint8Array,])[],): Uint8Array {
  /**
   Writer the files are added to.
   */
  const writer = new ZipWriter({ modifiedAt: MODIFIED_AT, },);
  for (const [path, content,] of files) writer.add(
    path,
    content,
  );
  return writer.build();
}

/**
 Times one shape at two sizes, fails when the time grows faster than the
 input, and prints what was measured.

 @param shape - What the shape is, for the printed line

 @param grow - Input at a given size

 @param run - Work under test

 @param size - Size of the smaller input
 */
function expectGrowsWithInput<const Input,>({
  shape,
  grow,
  run,
  size,
}: {
  readonly shape: string;
  readonly grow: (size: number,) => Input;
  readonly run: (input: Input,) => unknown;
  readonly size: number;
},): void {
  /**
   Inputs already made, by size: making one anew for every round leaves its
   collection to land on a timed call.
   */
  const made = new Map<number, Input>();
  /**
   Timings of the two sizes.
   */
  const {
    base,
    doubled,
    ratio,
  } = expectLinearTimeGrowth({
    grow: (wanted,) => {
      /**
       Input of this size, made on the first round that asks.
       */
      const input = made.get(wanted,) ?? grow(wanted,);
      made.set(
        wanted,
        input,
      );
      return input;
    },
    run,
    size,
    maxRatio: MAX_GROWTH_PER_DOUBLING,
  },);
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: ZipWriter.name,
  concurrency: 1,
  children: [
    it({
      name: 'archives very many files in time that grows with their number',
      fn: async () => {
        // Many small files: finding a duplicate by looking through the earlier
        // ones, or adding up their sizes again for each, would take the square
        // of the files.
        expectGrowsWithInput({
          shape: 'many files',
          grow: (files,) =>
            Array.from(
              { length: files, },
              function fileAt(_unused, index,): readonly [string, Uint8Array,] {
                return [`media/${String(index,)}.bin`, new Uint8Array(16,),];
              },
            ),
          run: archiveOf,
          size: 10_000,
        },);
      },
    },),

    it({
      name: 'archives a large file in time that grows with it',
      fn: async () => {
        // One large file: its checksum is worked out over every byte and the
        // bytes are copied into the archive, where copying what is written so
        // far for each piece would take the square of its size.
        expectGrowsWithInput({
          shape: 'large file',
          grow: (bytes,) => [['media/large.bin', new Uint8Array(bytes,).fill(7,),],] as const,
          run: archiveOf,
          size: 2_000_000,
        },);
      },
    },),
  ],
},);
