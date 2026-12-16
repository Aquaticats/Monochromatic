/**
 Reads a file out of a guest through the QEMU guest agent's file commands: one
 chunk at a time, repeating a chunk whose command got no answer, and checking the
 bytes read against the size the guest reports.

 `guest-file-transfer.ts` re-exports this with the push side and the shared limits.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  GuestAgentReplyError,
  GuestAgentUnreachableError,
} from './agent-command.ts';
import {
  answered,
  DEFAULT_GUEST_FILE_TRANSFER_LIMITS,
  GuestAgentSilentError,
  type GuestFileTransferLimits,
  type Patience,
} from './guest-file-retry.ts';
import {
  GuestFileTransferError,
  PROGRESS_EVERY_CHUNKS,
  READ_CHUNK_BYTES,
} from './guest-file-transfer-limits-and-error.ts';
import {
  type GuestFile,
  type GuestFileChunk,
  openGuestFile,
} from './guest-file.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Pull

/**
 Reads one chunk of the guest file.
 Chunks are read in order, so the file position is already right unless an
 earlier attempt went unanswered; then the position is restored first.

 @param file - Open guest file

 @param offset - Position to read at

 @param reposition - Whether to move to `offset` before reading

 @returns Bytes read and whether the file ended

 @example
 ```ts
 const chunk = await readAt({ file, offset: 0, reposition: false });
 ```
 */
async function readAt({
  file,
  offset,
  reposition,
}: {
  readonly file: GuestFile;
  readonly offset: number;
  readonly reposition: boolean;
},): Promise<GuestFileChunk> {
  if (reposition) {
    await file.seek({
      offset,
      whence: 'set',
    },);
  }
  return await file.read(READ_CHUNK_BYTES,);
}

/**
 Series of chunk reads from the start of a guest file, one at a time, without end;
 the consumer stops at the end of the file.

 @param file - Open guest file

 @param patience - Domain and time limits for a chunk whose command gets no answer

 @param position - Position of the next read; the consumer advances it after each chunk

 @returns Chunks in order

 @example
 ```ts
 for await (const chunk of chunkReads({ file, patience, position })) {
   if (chunk.eof) break;
 }
 ```
 */
async function* chunkReads({
  file,
  patience,
  position,
}: {
  readonly file: GuestFile;
  readonly patience: Patience;
  readonly position: { readonly offset: number; };
},): AsyncGenerator<GuestFileChunk> {
  /**
   Reads the chunk at the consumer's current position, repeating an unanswered read.

   @returns Chunk at the current position
   */
  function readNextChunk(): Promise<GuestFileChunk> {
    /**
     Position fixed for this chunk, so a repeated attempt reads the same bytes.
     */
    const { offset, } = position;
    return answered({
      patience,
      run: function readChunk(repeated,) {
        return readAt({
          file,
          offset,
          reposition: repeated,
        },);
      },
    },);
  }
  // The consumer leaves the loop at the end of the file, which every file has.
  for (;;) {
    yield readNextChunk();
  }
}

/**
 Reads a file from the guest through the guest agent.
 The whole file is returned in memory.

 @param domain - Prefixed libvirt domain name

 @param guestPath - Absolute path of the file in the guest

 @param limits - Time limits for a guest agent that stops answering; the defaults allow five minutes of silence

 @returns File content

 @throws {@link GuestFileTransferError} when the read does not complete or the file changes while it is read

 @example
 ```ts
 const content = await pullThroughAgent({ domain: 'mvm-dev', guestPath: '/var/log/cloud-init.log' });
 ```
 */
export async function pullThroughAgent({
  domain,
  guestPath,
  limits = DEFAULT_GUEST_FILE_TRANSFER_LIMITS,
}: {
  readonly domain: string;
  readonly guestPath: string;
  readonly limits?: GuestFileTransferLimits;
},): Promise<Buffer> {
  /**
   Domain and time limits shared by every command of this pull.
   */
  const patience = {
    domain,
    limits,
  };
  /**
   Logger scoped to this pull so progress and failures are attributable.
   */
  const rl = tagged({
    tag: pullThroughAgent.name,
    l,
  },);
  /**
   Chunks received so far, in order.
   */
  const chunks: Buffer[] = [];
  /**
   Position of the next read; equals the bytes received so far.
   */
  const position = { offset: 0, };
  rl.info(`pulling ${guestPath} from ${domain} through the guest agent`,);
  try {
    /**
     Guest file being read.
     */
    await using file = await openGuestFile({
      domain,
      mode: 'rb',
      path: guestPath,
    },);
    for await (
      const chunk of chunkReads({
        file,
        patience,
        position,
      },)
    ) {
      chunks.push(chunk.data,);
      position.offset += chunk.data
        .length;
      if (chunk.eof || (chunk.data
        .length
        === 0)) {
        break;
      }
      if ((chunks.length % PROGRESS_EVERY_CHUNKS) === 0) {
        rl.info(`pulled ${String(position.offset,)} bytes so far`,);
      }
    }
    /**
     Length of the guest file as the guest reports it after the last read.
     */
    const guestSize = await answered({
      patience,
      run: function measure() {
        return file.seek({
          offset: 0,
          whence: 'end',
        },);
      },
    },);
    await file.close();
    if (guestSize !== position.offset) {
      throw new GuestFileTransferError({
        bytesTransferred: position.offset,
        problem: `${guestPath} in ${domain} is ${String(guestSize,)} bytes long, but ${
          String(position.offset,)
        } bytes were read; the file changed while it was being pulled. Pull again once it is no longer written.`,
      },);
    }
  }
  catch (error) {
    if (error instanceof GuestFileTransferError)
      throw error;
    if (
      !((error instanceof GuestAgentReplyError) || (error instanceof GuestAgentUnreachableError)
        || (error instanceof GuestAgentSilentError))
    ) {
      throw error;
    }

    rl.debug(`pull of ${guestPath} stopped after ${String(position.offset,)} bytes`,);
    throw new GuestFileTransferError({
      bytesTransferred: position.offset,
      cause: error,
      problem: `Pulling ${guestPath} from ${domain} stopped after ${String(position.offset,)} bytes: ${error.message}`,
    },);
  }
  rl.info(`pulled ${String(position.offset,)} bytes from ${guestPath} in ${domain}`,);
  return Buffer.concat(chunks,);
}

//endregion Pull
