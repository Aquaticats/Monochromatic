/**
 Moves one file between the host and a guest through the QEMU guest agent's
 file commands, for VMs that have no shared directory and for Windows guest paths outside the share.

 The file travels in chunks, one agent command each, and the result is
 checked against the size the guest reports. A chunk whose command gets no
 answer is sent again after moving to the chunk's absolute position, so a
 chunk the guest did apply is not applied twice at the wrong place. It is
 sent again for as long as `guest-file-retry.ts` allows.

 The chunk limits and the transfer error are `guest-file-transfer-limits-and-error.ts`,
 reading a file out of the guest is `guest-file-pull.ts`, and writing one in is
 `guest-file-push.ts`; this module exports them at the path every caller knew.

 @module
 */

export {
  GuestFileTransferError,
  READ_CHUNK_BYTES,
  WRITE_CHUNK_BYTES,
} from './guest-file-transfer-limits-and-error.ts';
export { pullThroughAgent, } from './guest-file-pull.ts';
export { pushThroughAgent, } from './guest-file-push.ts';
