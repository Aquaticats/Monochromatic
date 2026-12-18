/**
 Splitting one host file into the gzip-compressed ranges a Beam push uploads.

 A range is one `beam vm exec` call whose stdin the Beam CLI uploads serially in
 four-mebibyte pieces, so splitting a large file spreads those uploads across
 processes.

 @module
 */

import { createReadStream, } from 'node:fs';
import { createGzip, } from 'node:zlib';
import type { Readable, } from 'node:stream';

//region Constants

/**
 Size of one input range sent to the guest, before compression.
 */
const PUSH_RANGE_TARGET_BYTES = 4_194_304;

/**
 Most ranges one push splits its file into, and so the most uploads that run at
 one time.
 */
const PUSH_RANGE_LIMIT = 8;

/**
 Smallest host file whose push is compressed and sent in ranges; a smaller file
 keeps the plain streamed `cat` path.
 */
export const PUSH_COMPRESSION_MIN_BYTES: number = 1_048_576;

/**
 Guest command writing raw streamed bytes to the path it is given.
 */
export const PUSH_RAW_COMMAND: string = 'cat > "$1"';

/**
 Guest command decompressing standard input into the path it is given.
 */
export const PUSH_GZIP_COMMAND: string = 'exec gzip -dc > "$1"';

/**
 Guest command joining the fully written ranges into the destination and
 removing them.
 */
export const PUSH_JOIN_COMMAND: string = 'dest=$1; shift; cat -- "$@" > "$dest" && rm --force -- "$@"';

/**
 Guest command removing range files after a failed push.
 */
export const PUSH_REMOVE_RANGES_COMMAND: string = 'rm --force -- "$@"';

//endregion Constants

//region Ranges

/**
 One host byte range and the guest range file its compressed bytes decompress
 into.
 */
export type PushRange = {
  /**
   First host byte of the range, included.
   */
  readonly start: number;
  /**
   Last host byte of the range, included.
   */
  readonly end: number;
  /**
   Path in the guest the range's decompressed bytes are written to.
   */
  readonly guestPath: string;
};

/**
 Path of one range file in the guest.

 @param guestPath - destination path the push will finally write

 @param index - zero-based range number

 @returns the range's guest path

 @example
 ```ts
 pushRangePathOf({ guestPath: '/root/a.bin', index: 0 }); // '/root/a.bin.mvm-range-0'
 ```
 */
export function pushRangePathOf({
  guestPath,
  index,
}: {
  readonly guestPath: string;
  readonly index: number;
},): string {
  return `${guestPath}.mvm-range-${String(index,)}`;
}

/**
 Splits a host file's byte count into the host ranges one push sends.

 @param size - host file size in bytes

 @param guestPath - destination path the push will finally write

 @returns the ranges in file order, each with its inclusive end byte

 @example
 ```ts
 const ranges = pushRangesOf({ size: 8, guestPath: '/root/a' });
 ```
 */
export function pushRangesOf({
  guestPath,
  size,
}: {
  readonly guestPath: string;
  readonly size: number;
},): readonly PushRange[] {
  /**
   How many ranges fit the target and the cap.
   */
  const count = Math.max(
    1,
    Math.min(
      PUSH_RANGE_LIMIT,
      Math.ceil(size / PUSH_RANGE_TARGET_BYTES),
    ),
  );
  /**
   Bytes each range holds before the last one's shorter remainder.
   */
  const bytesPerRange = Math.ceil(size / count);
  /**
   Ranges built so far, in file order.
   */
  const ranges: PushRange[] = [];
  for (let index = 0; index < count; index += 1) {
    /**
     First byte of this range.
     */
    const start = index * bytesPerRange;
    if (start >= size)
      break;
    ranges.push({
      end: Math.min(
        size,
        start + bytesPerRange,
      ) - 1,
      guestPath: pushRangePathOf({
        guestPath,
        index,
      },),
      start,
    },);
  }
  return ranges;
}

/**
 Opens one host byte range as a gzip stream that errors with its source.

 @param hostPath - file to read

 @param start - first byte of the range

 @param end - last byte of the range, included

 @returns readable compressed stream, to be destroyed when the call ends

 @example
 ```ts
 const stream = gzipStreamOf({ end: 10, hostPath: '/root/a', start: 0 });
 ```
 */
export function gzipStreamOf({
  end,
  hostPath,
  start,
}: {
  readonly end: number;
  readonly hostPath: string;
  readonly start: number;
},): Readable {
  /**
   Host bytes of the range.
   */
  const source = createReadStream(
    hostPath,
    {
      end,
      start,
    },
  );
  /**
   Compressed bytes of the range.
   */
  const gzip = createGzip();
  source.once(
    'error',
    function forwardSourceError(error: Error,): void {
      gzip.destroy(error,);
    },
  );
  gzip.once(
    'close',
    function closeSource(): void {
      source.destroy();
    },
  );
  source.pipe(gzip,);
  return gzip;
}

//endregion Ranges
