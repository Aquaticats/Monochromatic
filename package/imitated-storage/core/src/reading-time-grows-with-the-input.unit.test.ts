/**
 Time to read a trace log, to read `ldd` output, and to take bytes from a
 socket stream grows with their input, not with its square.

 A caller supplies the trace text and the `ldd` output whose size it does not
 choose, and the block server reads a request body in socket chunks whose
 count it does not choose. Each timing runs one shape at two sizes in turns on
 this thread's processor time and checks the ratio of the two, never an
 absolute time. Work in proportion to the input measures near 2 and work in
 proportion to its square near 4.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  expectLinearTimeGrowth,
  expectLinearTimeGrowthAsync,
  type TwoSizeMeasurement,
} from '@monochromatic-dev/test-harness-core-expect/ts';

import { libraryPaths, } from './ldd-output.ts';
import { byteReader, } from './nbd-protocol.ts';
import { storageCalls, } from './trace.ts';

//region Bound

/**
 Time ratio per doubling that separates the two growths. The bound is the
 repository's usual one; Google Cloud runs on 2026-12-25 measured 1.65 and
 2.10 for a trace, 1.85 and 2.06 for `ldd` output, 4.34 to 5.11 for the
 planted growing concatenation, and 2.55 for the chunk read after its mend.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Calls the smaller timed trace holds.
 */
const TRACE_LINE_COUNT = 2_000;

/**
 Lines the smaller timed `ldd` output holds.
 */
const LDD_LINE_COUNT = 5_000;

/**
 Socket chunks the smaller timed read receives.
 */
const STREAM_CHUNK_COUNT = 400;

/**
 Bytes of one chunk. Small, so that the time is that of handling the chunks: with
 2,048 the measurement copied up to 26 MB, more than a runner's cache holds, and
 GitHub measured up to 2.80 of the 3 allowed.
 */
const STREAM_CHUNK_BYTES = 64;

/**
 Byte every socket chunk carries, so no chunk is the empty buffer.
 */
const STREAM_FILL_BYTE = 1;

/**
 Root folder the fixture trace calls touch.
 */
const TRACE_ROOT = '/mnt/d';

/**
 First part of one fixture trace line before its file number.
 */
const TRACE_LINE_PREFIX = '7<main> 10:00:00.000000 fsync(3</mnt/d/file-';

/**
 Last part of one fixture trace line after its file number.
 */
const TRACE_LINE_SUFFIX = '>) = 0 <0.001000>';

/**
 Address text `ldd` prints after each library path.
 */
const LDD_ADDRESS = '(0x00007f0000000000)';

//endregion Bound

/**
 Prints what one shape measured, so a passing run shows how far the ratio
 stands from the bound.

 @param shape - What the shape is

 @param measurement - Timings of its two sizes
 */
function printMeasurement({
  shape,
  measurement: {
    base,
    doubled,
    ratio,
  },
}: {
  readonly shape: string;
  readonly measurement: TwoSizeMeasurement;
},): void {
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

/**
 Builds a trace whose every line is one finished `fsync` on the storage.

 @param lineCount - Lines to write

 @returns Trace text and its line count
 */
function traceOfLines({ lineCount, }: { readonly lineCount: number; },): {
  readonly trace: string;
  readonly lineCount: number;
} {
  /**
   One line per file, kept in order.
   */
  const lines: string[] = [];
  for (let index = 0; index < lineCount; index += 1) {
    lines.push(
      `${TRACE_LINE_PREFIX}${String(index,)}${TRACE_LINE_SUFFIX}`,
    );
  }
  return {
    trace: lines.join('\n',),
    lineCount,
  };
}

/**
 Builds `ldd` output with one shared library per line.

 @param lineCount - Lines to write

 @returns Printed output and its line count
 */
function lddOutputOf({ lineCount, }: { readonly lineCount: number; },): {
  readonly printed: string;
  readonly lineCount: number;
} {
  /**
   One line per library, kept in order.
   */
  const lines: string[] = [];
  for (let index = 0; index < lineCount; index += 1) {
    lines.push(
      `\tlib${String(index,)}.so => /usr/lib/lib${
        String(index,)
      }.so ${LDD_ADDRESS}`,
    );
  }
  return {
    printed: lines.join('\n',),
    lineCount,
  };
}

/**
 Socket chunks already filled, so their allocation lands on no timed read.

 @param chunkCount - Chunks to allocate

 @returns Filled chunks in stream order
 */
function streamChunks({ chunkCount, }: { readonly chunkCount: number; },): readonly Buffer[] {
  return Array.from(
    { length: chunkCount, },
    function chunkAt() {
      return Buffer.alloc(
        STREAM_CHUNK_BYTES,
        STREAM_FILL_BYTE,
      );
    },
  );
}

/**
 A socket stand-in that yields the given chunks in order.

 @param chunks - Chunks the connection delivers

 @returns An asynchronous iterable of those chunks
 */
function socketYieldingChunks(chunks: readonly Buffer[],): AsyncIterable<Buffer> {
  return {
    async *[Symbol.asyncIterator]() {
      for (const chunk of chunks)
        yield chunk;
    },
  };
}

await describe({
  name: 'reading imitated storage logs and streams',
  concurrency: 1,
  children: [
    it({
      name: 'reads a trace with many calls in time that grows with its lines',
      fn: async () => {
        /**
         Traces already made, by size.
         */
        const made = new Map<number, {
          readonly trace: string;
          readonly lineCount: number;
        }>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (lineCount,) => {
            /**
             Trace of this size, made on the first round that asks.
             */
            const existing = made.get(lineCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made trace for this size.
             */
            const created = traceOfLines({ lineCount, },);
            made.set(
              lineCount,
              created,
            );
            return created;
          },
          run: ({
            trace,
            lineCount,
          },) => {
            /**
             Storage calls read from the trace.
             */
            const calls = storageCalls({
              trace,
              roots: [TRACE_ROOT,],
            },);
            expect(calls.length,).toBe(lineCount,);
          },
          size: TRACE_LINE_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'trace lines',
          measurement,
        },);
      },
    },),
    it({
      name: 'reads ldd output with many libraries in time that grows with its lines',
      fn: async () => {
        /**
         Outputs already made, by size.
         */
        const made = new Map<number, {
          readonly printed: string;
          readonly lineCount: number;
        }>();
        /**
         Timings of the two sizes.
         */
        const measurement = expectLinearTimeGrowth({
          grow: (lineCount,) => {
            /**
             Output of this size, made on the first round that asks.
             */
            const existing = made.get(lineCount,);
            if (existing !== undefined)
              return existing;
            /**
             Newly made output for this size.
             */
            const created = lddOutputOf({ lineCount, },);
            made.set(
              lineCount,
              created,
            );
            return created;
          },
          run: ({
            printed,
            lineCount,
          },) => {
            /**
             Library paths read from the output.
             */
            const paths = libraryPaths(printed,);
            expect(paths.length,).toBe(lineCount,);
          },
          size: LDD_LINE_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'ldd lines',
          measurement,
        },);
      },
    },),
    it({
      name: 'reads a stream delivered in many chunks in time that grows with its bytes',
      fn: async () => {
        /**
         Chunks already made, by size.
         */
        const made = new Map<number, readonly Buffer[]>();
        /**
         Timings of the two sizes.
         */
        const measurement = await expectLinearTimeGrowthAsync({
          grow: (chunkCount,) => {
            /**
             Chunks of this size, made on the first round that asks.
             */
            const existing = made.get(chunkCount,);
            if (existing !== undefined)
              return {
                chunks: existing,
                totalBytes: chunkCount * STREAM_CHUNK_BYTES,
              };
            /**
             Newly made chunks for this size.
             */
            const created = streamChunks({ chunkCount, },);
            made.set(
              chunkCount,
              created,
            );
            return {
              chunks: created,
              totalBytes: chunkCount * STREAM_CHUNK_BYTES,
            };
          },
          run: async ({
            chunks,
            totalBytes,
          },) => {
            /**
             Exact reader over this connection's chunks.
             */
            const read = byteReader(socketYieldingChunks(chunks,),);
            /**
             Bytes read in one request.
             */
            const bytes = await read(totalBytes,);
            expect(bytes.length,).toBe(totalBytes,);
          },
          size: STREAM_CHUNK_COUNT,
          maxRatio: MAX_GROWTH_PER_DOUBLING,
        },);
        printMeasurement({
          shape: 'stream chunks',
          measurement,
        },);
      },
    },),
  ],
},);
