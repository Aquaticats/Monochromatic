/**
 Bounded tail reads that honour each read's byte count.

 A read may return fewer bytes than asked, so a buffer sized from a stat can
 hold zero-filled bytes past what the file delivered. This fills across short
 reads and stops at end of file, returning only the bytes the file gave.
 .
 @module
 */

/**
 Narrow handle shape the tail reader needs, satisfied by an open file handle.
 */
type TailReadHandle = {
  /**
   Reads bytes into a buffer at one file offset.

   @param buffer - destination buffer

   @param offset - byte offset inside the buffer to write at

   @param length - most bytes this read may write

   @param position - file offset to read from

   @returns bytes the read delivered
   */
  readonly read: (
    buffer: Buffer,
    offset: number,
    length: number,
    position: number,
  ) => Promise<{ readonly bytesRead: number }>;
};

/**
 Reads a bounded tail window from an open file handle,
 returning only the bytes the file actually delivered.

 Fills across short reads and stops at end of file, so a file that shrank
 after its size was read leaves no zero-filled bytes in the result.

 @param options - handle, window start and window length

 @returns the delivered bytes, never longer than the requested length

 @example
 ```ts
 await readTailWindow({ handle, start: 0, length: 16 });
 ```
 */
async function readTailWindow(
  {
    handle,
    start,
    length,
  }: {
    readonly handle: TailReadHandle;
    readonly start: number;
    readonly length: number;
  },
): Promise<Buffer> {
  const buffer = Buffer.alloc(length,);
  let filled = 0;
  while (filled < length) {
    /* oxlint-disable eslint/no-await-in-loop -- each short read fills the next part of the same window. */
    const { bytesRead, } = await handle.read(
      buffer,
      filled,
      length - filled,
      start + filled,
    );
    /* oxlint-enable eslint/no-await-in-loop */
    if (bytesRead === 0) break;
    filled += bytesRead;
  }
  return buffer.subarray(
    0,
    filled,
  );
}

export type { TailReadHandle, };

export { readTailWindow, };
