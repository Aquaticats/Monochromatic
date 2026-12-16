/**
 The chunk sizes a transfer through the QEMU guest agent uses, how often a long
 transfer prints progress, and the error a transfer that did not complete raises.

 `guest-file-transfer.ts` re-exports these beside the push and pull that use them.

 @module
 */

//region Limits

/**
 Bytes of file data per write command.
 The base64 text of a chunk travels as part of one command-line argument of
 virsh, and Linux limits one argument to 131072 bytes; 96000 bytes encode to
 128000 characters, leaving room for the rest of the command.
 */
export const WRITE_CHUNK_BYTES = 96_000;

/**
 Bytes of file data requested per read command.
 The guest agent protocol reference allows 48 MB per read, but the answer also
 passes through libvirt, whose limits are lower. Measured on 2026-10-05 with
 libvirt 12.4.0: reads of 1 MiB and 2 MiB were answered, reads of 3 MiB and
 4 MiB failed with `Unable to encode message payload` (the base64 answer
 exceeds the 4194304 bytes libvirt allows one string), and a read of 8 MiB
 made libvirt give up on the agent of that domain until the domain is
 restarted. One read asks for 1 MiB, well inside the limit.
 */
export const READ_CHUNK_BYTES = 1_048_576;

/**
 Chunks between progress lines of a long transfer.
 */
export const PROGRESS_EVERY_CHUNKS = 64;

//endregion Limits

//region Error

/**
 A file transfer through the guest agent did not complete.

 @example
 ```ts
 try {
   await pushThroughAgent({ domain: 'mvm-dev', guestPath: '/tmp/a.bin', hostPath: './a.bin' });
 }
 catch (error) {
   if (error instanceof GuestFileTransferError) console.error(error.bytesTransferred);
 }
 ```
 */
export class GuestFileTransferError extends Error {
  /**
   Bytes known to have been transferred before the failure.
   */
  readonly bytesTransferred: number;

  /**
   @param bytesTransferred - Bytes known to have been transferred before the failure

   @param cause - Underlying failure, kept for its details

   @param problem - What went wrong and what state it leaves, in full sentences
   */
  constructor({
    bytesTransferred,
    cause,
    problem,
  }: {
    readonly bytesTransferred: number;
    readonly cause?: unknown;
    readonly problem: string;
  },) {
    super(
      problem,
      { cause, },
    );
    this.name = 'GuestFileTransferError';
    this.bytesTransferred = bytesTransferred;
  }
}

//endregion Error
