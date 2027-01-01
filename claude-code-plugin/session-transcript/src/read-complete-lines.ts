/**
 Complete-line reading over a Claude Code session file or one tail window of it.
 
 Memory holds the longest line seen, never the file: each chunk is decoded, split
 on newlines, and yielded line by line. An unterminated last line is left for a
 later read, because a live session is still writing it.
 
 @module
 */

import {
  open,
  stat,
} from 'node:fs/promises';

/**
 Read chunk size in bytes, large enough to keep system calls few while bounding
 per-read allocation beside the longest line held.
 */
const STREAM_CHUNK_BYTES = 65_536;

/**
 Options for reading complete session lines.
 */
type ReadCompleteTranscriptLinesOptions = Readonly<{
  /**
   Path of the session JSONL file.
   */
  readonly transcriptPath: string;
  /**
   Byte count of the tail window read from the file's end; whole file when absent.
   */
  readonly tailBytes?: number;
}>;

/**
 Reads complete lines from a session file, or from a tail window of it.

 A file read from the start yields each newline-terminated line and leaves an
 unterminated last line unread. A tail read begins at the byte offset
 `size - tailBytes` and drops its first line, which the window may have cut.
 
 @param transcriptPath - path of the session JSONL file
 
 @param tailBytes - byte count of the tail window, whole file when absent
 
 @returns async generator yielding complete lines without their newline
 
 @throws RangeError when `tailBytes` is not a non-negative integer
 
 @example
 ```ts
 for await (const line of readCompleteTranscriptLines({ transcriptPath: '/session.jsonl' })) {
   parseTranscriptLine({ line });
 }
 ```
 */
async function* readCompleteTranscriptLines({
  transcriptPath,
  tailBytes,
}: ReadCompleteTranscriptLinesOptions,): AsyncGenerator<string> {
  if ((tailBytes !== undefined) && ((!Number.isInteger(tailBytes,)) || (tailBytes < 0))) {
    throw new RangeError(`tailBytes must be a non-negative integer; received ${String(tailBytes,)}`,);
  }
  /**
   First byte of the read, clamped so a short file reads whole from offset zero.
   */
  const start = (tailBytes === undefined)
    ? 0
    : Math.max(
      0,
      (await stat(transcriptPath,)).size - tailBytes,
    );
  /**
   Open session file, closed when this generator scope exits.
   */
  await using handle = await open(
    transcriptPath,
    'r',
  );
  /**
   Reusable read buffer, one chunk per call.
   */
  const buffer = Buffer.alloc(STREAM_CHUNK_BYTES,);
  /**
   Reader state; a tail window drops its first line even when it begins on a boundary.
   */
  const state = {
    skipFirstLine: start > 0,
    position: start,
  };
  /**
   Decoded pieces of the line currently being assembled.
   */
  const pieces: string[] = [];
  /**
   Streaming decoder so a multi-byte character split across chunks stays whole.
   */
  const decoder = new TextDecoder();

  for (;;) {
    /* oxlint-disable-next-line eslint/no-await-in-loop -- each read fills the next sequential chunk of the same window. */
    const read = await handle.read(
      buffer,
      0,
      buffer.length,
      state.position,
    );
    if (read.bytesRead === 0) break;
    state.position += read.bytesRead;
    /**
     Decoded text of this chunk, holding any partial multi-byte suffix for the next.
     */
    const text = decoder.decode(
      buffer.subarray(
        0,
        read.bytesRead,
      ),
      { stream: true, },
    );
    for (let cursor = 0; cursor < text.length;) {
      /**
       Offset of the next newline at or after the cursor, or -1 when none remains.
       */
      const newlineAt = text.indexOf(
        '\n',
        cursor,
      );
      if (state.skipFirstLine) {
        if (newlineAt === (-1)) break;
        state.skipFirstLine = false;
        cursor = newlineAt + 1;
        continue;
      }
      if (newlineAt === (-1)) {
        pieces.push(text.slice(cursor,),);
        cursor = text.length;
        continue;
      }
      pieces.push(text.slice(
        cursor,
        newlineAt,
      ),);
      yield pieces.join('',);
      pieces.length = 0;
      cursor = newlineAt + 1;
    }
  }
}

export type { ReadCompleteTranscriptLinesOptions, };

export {
  STREAM_CHUNK_BYTES,
  readCompleteTranscriptLines,
};
