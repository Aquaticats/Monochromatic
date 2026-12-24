/**
 Imitated storages for tests: what a program that runs a test on one needs, on the host and in the guest.
 `README.md` of this package says what is imitated, how true to life it is and how to use it.

 @packageDocumentation
 */

export { placeInGuestFolder, } from './guest-folder.ts';
export {
  host,
  librariesOf,
  mvm,
} from './host-command.ts';
export {
  SLEEP_AFTER_MS,
} from './disk-model.ts';
export { BLOCK_COUNTS_FILE, } from './mount-block.ts';
export type { Mounted, } from './mounted.ts';
export { runHoldingEventLoop, } from './shell.ts';
export {
  type BlockStorage,
  type NetworkStorage,
  type Storage,
  STORAGES,
} from './storage-list.ts';
export {
  type GuestPrograms,
  mountStorage,
} from './storages.ts';
export {
  bytesReadTwice,
  type Call,
  type CallTotal,
  storageCalls,
  totalsByThread,
} from './trace.ts';
export {
  forcedFiles,
  opensOfFilesEndingIn,
  waitedOn,
} from './trace-summary.ts';
export { pathExists, } from './whether-path-exists.ts';
