/**
 Complete-line reading backwards from the end of a Claude Code session file.

 Memory holds one read block plus the longest line seen, never the file. Each
 block is read from right to left; a line cut by a block boundary is assembled
 across the blocks that hold it before it is yielded. An unterminated last line
 is ignored, matching the forward reader.

 @module
 */

import { open, } from 'node:fs/promises';

/**
 Byte count of the first block read back from the file's end.

 Measured 2026-12-20 on a real machine: one session folder's largest file was
 6.7 GB with about 760,000 conversation records taking two thirds of its bytes.
 A 1 MiB first block is about one six-thousandth of that file, so a small tail
 conversation touches little of the file before it.
 */
const FIRST_END_READ_BYTES = 1_048_576;

/**
 Cap on one read block's bytes, reached by doubling the first block.

 Measured 2026-12-20 on the same machine: the conversation records of that
 6.7 GB file took about 4.5 GB, so reaching them all at this cap takes about
 280 reads after the first blocks while one temporary block stays at 16 MiB.
 */
const MAX_END_READ_BYTES = 16_777_216;

/**
 Factor by which each read block grows until the cap is reached.
 */
const END_READ_GROWTH_FACTOR = 2;

/**
 One complete line read backwards from a session file.
 */
type TranscriptLineFromEnd = Readonly<{
  /**
   Complete line text without its newline terminator.
   */
  readonly line: string;
  /**
   Byte offset where this line starts in the file.
   */
  readonly startByte: number;
  /**
   Byte offset of the newline that terminates this line.
   */
  readonly endByte: number;
}>;

/**
 Options for reading complete session lines from the file's end.
 */
type ReadCompleteTranscriptLinesFromEndOptions = Readonly<{
  /**
   Path of the session JSONL file.
   */
  readonly transcriptPath: string;
}>;

/**
 Joins line pieces collected from right to left into one line buffer.

 @param pieces - line pieces in right-to-left file order

 @returns line bytes in left-to-right file order

 @example
 ```ts
 concatReversedPieces([tailPiece, headPiece]);
 ```
 */
function concatReversedPieces(pieces: readonly Buffer[],): Buffer {
  if (pieces.length === 1) return pieces[0] ?? Buffer.alloc(0,);
  return Buffer.concat(pieces.toReversed(),);
}

/**
 Reads complete lines from the end of a session file towards its start.

 Each read block is smaller than the block before it in file offset: the first
 block takes the last {@link FIRST_END_READ_BYTES} bytes, each later block
 doubles up to {@link MAX_END_READ_BYTES}. A last line with no newline is left
 unread. Byte offsets name where each yielded line starts and where its
 terminating newline sits.

 @param transcriptPath - path of the session JSONL file

 @returns async generator yielding complete lines from the last to the first

 @example
 ```ts
 for await (const { line } of readCompleteTranscriptLinesFromEnd({ transcriptPath: '/session.jsonl' })) {
   parseTranscriptLine({ line });
 }
 ```
 */
async function* readCompleteTranscriptLinesFromEnd({
  transcriptPath,
}: ReadCompleteTranscriptLinesFromEndOptions,): AsyncGenerator<TranscriptLineFromEnd> {
  /**
   Open session file, closed when this generator scope exits.
   */
  await using handle = await open(
    transcriptPath,
    'r',
  );
  /**
   File size in bytes, the end of the first block read.
   */
  const fileSize = (await handle.stat()).size;
  /**
   Reader state carried across read blocks.
   */
  const state = {
    blockEnd: fileSize,
    blockBytes: FIRST_END_READ_BYTES,
    seenNewline: false,
    terminatorByte: -1,
    linePieces: [] as Buffer[],
  };
  /**
   Streaming decoder for line text.
   */
  const decoder = new TextDecoder();

  while (state.blockEnd > 0) {
    /**
     Byte count this block reads, shrunk at the file's start.
     */
    const length = Math.min(
      state.blockBytes,
      state.blockEnd,
    );
    /**
     Byte offset where this block starts.
     */
    const blockStart = state.blockEnd - length;
    /**
     Block buffer holding this step's bytes.
     */
    const buffer = Buffer.allocUnsafe(length,);
    /**
     Bytes filled into this block so far.
     */
    const filled = { count: 0, };
    while (filled.count < length) {
      /* oxlint-disable eslint/no-await-in-loop -- each read fills the next sequential piece of the same block. */
      /**
       Answer of this sequential read of the block.
       */
      const read = await handle.read(
        buffer,
        filled.count,
        length - filled.count,
        blockStart + filled.count,
      );
      /* oxlint-enable eslint/no-await-in-loop */
      if (read.bytesRead === 0) break;
      filled.count += read.bytesRead;
    }
    /**
     Read bytes of this block, sliced away from the reusable allocation's spare tail.
     */
    const view = buffer.subarray(
      0,
      filled.count,
    );
    /**
     Cursor of the next byte to scan from the block's right side.
     */
    let cursor = view.length;
    while (cursor > 0) {
      /**
       Offset of the nearest newline at or before the cursor, or -1 when none remains.
       */
      const newlineAt = view.lastIndexOf(
        0x0A,
        cursor - 1,
      );
      if (newlineAt === (-1)) {
        if (state.seenNewline) {
          state.linePieces
            .push(
            view.subarray(
              0,
              cursor,
            ),
            );
        }
        cursor = 0;
        break;
      }
      if (!state.seenNewline) {
        state.seenNewline = true;
        state.terminatorByte = blockStart + newlineAt;
        cursor = newlineAt;
        continue;
      }
      if ((newlineAt + 1) < cursor) {
        state.linePieces
          .push(
          view.subarray(
            newlineAt + 1,
            cursor,
          ),
          );
      }
      /**
       Bytes of the line terminated by the previously found newline.
       */
      const lineBytes = concatReversedPieces(state.linePieces,);
      yield {
        line: decoder.decode(lineBytes,),
        startByte: state.terminatorByte - lineBytes.length,
        endByte: state.terminatorByte,
      };
      state.linePieces = [];
      state.terminatorByte = blockStart + newlineAt;
      cursor = newlineAt;
    }
    state.blockEnd = blockStart;
    state.blockBytes = Math.min(
      MAX_END_READ_BYTES,
      state.blockBytes * END_READ_GROWTH_FACTOR,
    );
  }

  if (state.seenNewline) {
    /**
     Bytes of the file's first complete line.
     */
    const lineBytes = concatReversedPieces(state.linePieces,);
    yield {
      line: decoder.decode(lineBytes,),
      startByte: state.terminatorByte - lineBytes.length,
      endByte: state.terminatorByte,
    };
  }
}

export type {
  ReadCompleteTranscriptLinesFromEndOptions,
  TranscriptLineFromEnd,
};

export {
  FIRST_END_READ_BYTES,
  MAX_END_READ_BYTES,
  readCompleteTranscriptLinesFromEnd,
};
