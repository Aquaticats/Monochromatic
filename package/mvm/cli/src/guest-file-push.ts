/**
 Writes a host file into a guest through the QEMU guest agent's file commands:
 one chunk at a time, repeating a chunk whose command got no answer after moving
 the file position back, and checking the guest file's size against the host's.

 `guest-file-transfer.ts` re-exports this with the pull side and the shared limits.

 @module
 */

import {
  open,
  stat,
} from 'node:fs/promises';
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
  WRITE_CHUNK_BYTES,
} from './guest-file-transfer-limits-and-error.ts';
import {
  type GuestFile,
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

//region Push

/**
 Writes one chunk of the guest file.
 Chunks are written in order, so the file position is already right unless an
 earlier attempt went unanswered; then the position is restored first, which
 makes the repeat safe whether or not the guest applied the earlier write.

 @param data - Bytes of the chunk

 @param file - Open guest file

 @param offset - Position of the chunk from the start of the file

 @param reposition - Whether to move to `offset` before writing

 @returns Number of bytes written, always `data.length`

 @throws {@link GuestFileTransferError} when the agent wrote fewer bytes than given

 @example
 ```ts
 await writeAt({ data: Buffer.from('abc'), file, offset: 0, reposition: false });
 ```
 */
async function writeAt({
  data,
  file,
  offset,
  reposition,
}: {
  readonly data: Buffer;
  readonly file: GuestFile;
  readonly offset: number;
  readonly reposition: boolean;
},): Promise<number> {
  if (reposition) {
    await file.seek({
      offset,
      whence: 'set',
    },);
  }
  /**
   Bytes the agent reports written.
   */
  const written = await file.write(data,);
  if (written !== data.length) {
    throw new GuestFileTransferError({
      bytesTransferred: offset + written,
      problem: `The guest wrote ${String(written,)} of ${
        String(data.length,)
      } bytes at offset ${String(offset,)}; its disk may be full.`,
    },);
  }
  return written;
}

/**
 Series of chunk writes covering a host file from start to end, one at a time.

 @param file - Open guest file

 @param hostPath - Host file to read chunks from

 @param patience - Domain and time limits for a chunk whose command gets no answer

 @param size - Size of the host file in bytes

 @returns End offset reached after each chunk

 @example
 ```ts
 for await (const reached of chunkWrites({ file, hostPath: './a.bin', patience, size: 300_000 })) console.log(reached);
 ```
 */
async function* chunkWrites({
  file,
  hostPath,
  patience,
  size,
}: {
  readonly file: GuestFile;
  readonly hostPath: string;
  readonly patience: Patience;
  readonly size: number;
},): AsyncGenerator<number> {
  /**
   Host file, read one chunk at a time so a large file is never held in memory whole.
   */
  await using source = await open(
    hostPath,
    'r',
  );
  /**
   Reads one chunk from the host file and writes it to the guest.

   @param offset - Position of the chunk

   @returns End offset of the chunk
   */
  async function transfer(offset: number,): Promise<number> {
    /**
     Chunk bytes; shorter than a full chunk only at the end of the file.
     */
    const data = Buffer.alloc(Math.min(
      WRITE_CHUNK_BYTES,
      size - offset,
    ),);
    /**
     Result of reading the chunk at its absolute position in the host file.
     */
    const { bytesRead, } = await source.read(
      data,
      0,
      data.length,
      offset,
    );
    if (bytesRead !== data.length) {
      throw new GuestFileTransferError({
        bytesTransferred: offset,
        problem: `${hostPath} changed while it was being pushed: ${String(bytesRead,)} of ${
          String(data.length,)
        } bytes could be read at offset ${String(offset,)}.`,
      },);
    }
    await answered({
      patience,
      run: function writeChunk(repeated,) {
        return writeAt({
          data,
          file,
          offset,
          reposition: repeated,
        },);
      },
    },);
    return offset + data.length;
  }
  for (let offset = 0; offset < size; offset += WRITE_CHUNK_BYTES) {
    yield transfer(offset,);
  }
}

/**
 Copies a host file to a path in the guest through the guest agent.

 @param domain - Prefixed libvirt domain name

 @param guestPath - Absolute path of the file to create or replace in the guest; its directory must exist

 @param hostPath - Host file to read

 @param limits - Time limits for a guest agent that stops answering; the defaults allow five minutes of silence

 @throws {@link GuestFileTransferError} when the copy does not complete; the message says what the guest file holds

 @example
 ```ts
 await pushThroughAgent({ domain: 'mvm-dev', guestPath: '/root/setup files/a.bin', hostPath: './a.bin' });
 ```
 */
export async function pushThroughAgent({
  domain,
  guestPath,
  hostPath,
  limits = DEFAULT_GUEST_FILE_TRANSFER_LIMITS,
}: {
  readonly domain: string;
  readonly guestPath: string;
  readonly hostPath: string;
  readonly limits?: GuestFileTransferLimits;
},): Promise<void> {
  /**
   Domain and time limits shared by every command of this push.
   */
  const patience = {
    domain,
    limits,
  };
  /**
   Logger scoped to this push so progress and failures are attributable.
   */
  const rl = tagged({
    tag: pushThroughAgent.name,
    l,
  },);
  /**
   Size of the host file; the guest file must end up this long.
   */
  const { size, } = await stat(hostPath,);
  /**
   Bytes confirmed written so far, reported when the push fails.
   */
  const progress = {
    chunks: 0,
    reached: 0,
  };
  rl.info(`pushing ${hostPath} (${String(size,)} bytes) to ${guestPath} in ${domain} through the guest agent`,);
  try {
    /**
     Guest file being written; created or emptied by opening it.
     */
    await using file = await openGuestFile({
      domain,
      mode: 'wb',
      path: guestPath,
    },);
    for await (
      const reached of chunkWrites({
        file,
        hostPath,
        patience,
        size,
      },)
    ) {
      progress.reached = reached;
      progress.chunks += 1;
      if ((progress.chunks % PROGRESS_EVERY_CHUNKS) === 0) {
        rl.info(`pushed ${String(reached,)} of ${String(size,)} bytes`,);
      }
    }
    /**
     Length of the guest file as the guest reports it.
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
    if (guestSize !== size) {
      throw new GuestFileTransferError({
        bytesTransferred: progress.reached,
        problem: `${guestPath} in ${domain} is ${String(guestSize,)} bytes long after the push, but ${hostPath} has ${
          String(size,)
        } bytes. The guest file is not a copy of the host file.`,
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

    rl.debug(`push of ${hostPath} stopped after ${String(progress.reached,)} bytes`,);
    throw new GuestFileTransferError({
      bytesTransferred: progress.reached,
      cause: error,
      problem: [
        `Pushing ${hostPath} to ${guestPath} in ${domain} stopped after ${String(progress.reached,)} of ${
          String(size,)
        } bytes: ${error.message}`,
        progress.reached === 0
          ? `If ${guestPath} could not be opened, check that its directory exists in the guest; the guest agent does not create directories.`
          : `${guestPath} is incomplete in the guest. Push again to replace it, or remove it.`,
      ].join('\n',),
    },);
  }
  rl.info(`pushed ${String(size,)} bytes to ${guestPath} in ${domain}`,);
}

//endregion Push
