/**
 How the local `run-commit` port stops its guest before saving the disk as the
 worktree template: the wait for the shutdown, with the short patience of a
 command a person waits for.

 @module
 */

import { MS_PER_SECOND, } from '@monochromatic-dev/const-core/ts';

import {
  GUEST_PROGRESS_BYTES,
  GUEST_STALL_MS,
} from '../../guest-disk-writes.ts';
import {
  DEFAULT_SHUTDOWN_WAIT_LIMITS,
  shutDownVm,
  type ShutdownWaitLimits,
} from '../../wait-for-a-guest-to-shut-down.ts';

/**
 Seconds a `run-commit` guest may stay quiet in its shutdown before the save is
 given up: the two minutes the whole shutdown was given before. A person waits
 for the command, and only the template's renewal is at stake.
 */
const QUIET_SECONDS = 120;

/**
 Milliseconds of {@link QUIET_SECONDS}.
 */
const QUIET_MS = QUIET_SECONDS * MS_PER_SECOND;

/**
 How `run-commit` waits for its guest to shut down: as long as the guest writes,
 at the rate a bake's guest has to write, and with no least wait.
 */
const RUN_COMMIT_SHUTDOWN_LIMITS: ShutdownWaitLimits = {
  ...DEFAULT_SHUTDOWN_WAIT_LIMITS,
  leastMs: 0,
  progressBytes: Math.round((GUEST_PROGRESS_BYTES * QUIET_MS) / GUEST_STALL_MS,),
  stallMs: QUIET_MS,
};

/**
 Stops one guest gracefully through the guest agent and waits for libvirt to
 report it shut off, so its disk is consistent before it is converted.

 @param name - machine name without mvm's prefix

 @param signal - aborted when the run is interrupted, which ends the wait

 @example
 ```ts
 await stopRunCommitMachine({ name: 'wt-e1a2b3c4' });
 ```
 */
export async function stopRunCommitMachine({
  name,
  signal,
}: {
  readonly name: string;
  readonly signal?: AbortSignal;
},): Promise<void> {
  await shutDownVm({
    limits: RUN_COMMIT_SHUTDOWN_LIMITS,
    name,
    ...((signal === undefined) ? {} : { signal, }),
  },);
}
