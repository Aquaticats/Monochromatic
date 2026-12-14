/**
 Walk a JSONL transcript from its end without loading a whole session. Each read
 uses a fixed-size buffer. Keep at most one unfinished record between reads and
 decode its bytes together so a UTF-8 character can straddle the boundary.
 
 @module
 */

import {
  type FileHandle,
  open,
} from 'node:fs/promises';

//region Reads

/**
 LF is a record separator even on a host that writes CRLF.
 */
const LINE_FEED = '\n';

/**
 Losing bytes while walking a retry makes the count unreliable.
 */
class IncompleteTranscriptError extends Error {
  /**
   The name survives bundling for the diagnostic log.
   */
  override readonly name = 'IncompleteTranscriptError';
}

/**
 The offset decides whether an incomplete line can continue into the next read.
 */
type Window = {
  readonly bytes: Buffer;
  readonly offset: number;
};

/**
 A short read makes the history unreliable, even if some reminders are visible.

 @param file - open snapshot

 @param end - exclusive byte offset of the next unread region

 @param length - size of this bounded read

 @returns bytes and their offset
 */
async function readWindow({
  file,
  end,
  length,
}: {
  readonly file: FileHandle;
  readonly end: number;
  readonly length: number;
},): Promise<Window> {
  /**
   The same file descriptor and the initial size identify this snapshot.
   */
  const offset = end - length;
  /**
   Fixed-size buffer for this slice.
   */
  const bytes = Buffer.alloc(length,);
  /**
   The file can shrink while a hook is running.
   */
  const { bytesRead, } = await file.read(
    bytes,
    0,
    length,
    offset,
  );
  if (bytesRead !== length)
    throw new IncompleteTranscriptError('The transcript changed while reading the current turn.',);
  return {
    bytes,
    offset,
  };
}

/**
 Slices are requested lazily, so a turn boundary also ends I/O.

 @param file - open snapshot

 @param size - initial file length

 @param chunkBytes - maximum bytes per read

 @returns newest window first, stopping at the consumer's boundary
 */
async function* readBackwards({
  file,
  size,
  chunkBytes,
}: {
  readonly file: FileHandle;
  readonly size: number;
  readonly chunkBytes: number;
},): AsyncGenerator<Window> {
  for (let end = size; end > 0; end -= chunkBytes)
    yield readWindow({
      file,
      end,
      length: Math.min(
        end,
        chunkBytes,
      ),
    },);
}

/**
 Records in one read, newest first. The first row of a long line belongs to its oldest chunk.
 */
type RecordBatch = {
  readonly newestFirst: readonly string[];
  readonly hasEarlierBytes: boolean;
};

//endregion Reads

//region Complete lines

/**
 Read the newest records first and close the descriptor on an early return.
 
 @param path - transcript supplied by the host
 
 @param chunkBytes - maximum bytes to request at once
 
 @returns batches of complete lines
 
 @throws IncompleteTranscriptError when the file shrinks during a read
 
 @example
 ```ts
 for await (const batch of transcriptBatches({ path, chunkBytes: TAIL_BYTES })) consume(batch);
 ```
 */
export async function* transcriptBatches({
  path,
  chunkBytes,
}: {
  readonly path: string;
  readonly chunkBytes: number;
},): AsyncGenerator<RecordBatch> {
  /**
   The same descriptor names the snapshot even if its path is replaced.
   */
  await using file = await open(
    path,
    'r',
  );
  /**
   Size at the start of this invocation.
   */
  const { size, } = await file.stat();
  /**
   Parts of a line that crosses one or more reads, last part first.
   */
  const pieces: Uint8Array[] = [];
  for await (const {
    bytes,
    offset,
  } of readBackwards({
    file,
    size,
    chunkBytes,
  },)) {
    /**
     Completed records from this buffer.
     */
    const newestFirst: string[] = [];
    /**
     End of the next record, excluding its newline.
     */
    let end = bytes.byteLength;
    while (end > 0) {
      /**
       Last separator not yet consumed, or the start of a partial record.
       */
      const separator = bytes.lastIndexOf(
        LINE_FEED,
        end - 1,
      );
      /**
       Bytes up to the last separator or the end of the current buffer.
       */
      const segment = bytes.subarray(
        separator + 1,
        end,
      );
      if ((separator === (-1)) && (offset > 0)) {
        // Copy the partial row to avoid pinning an entire buffer for a short suffix.
        pieces.push(Buffer.from(segment,),);
        break;
      }
      if (pieces.length === 0)
        newestFirst.push(segment.toString('utf8',),);
      else {
        pieces.push(segment,);
        // Join once, even when a tool result spans many chunks.
        newestFirst.push(Buffer.concat(pieces.toReversed(),)
          .toString('utf8',),);
        pieces.length = 0;
      }
      end = separator;
    }
    yield {
      newestFirst,
      hasEarlierBytes: offset > 0,
    };
  }
}

//endregion Complete lines
