/**
 Pulls one named result file out of a local `run-commit` guest: straight through
 the guest agent on a guest with no shared directory, or by copying the file into
 the guest's shared mount first on a guest whose files move through virtiofs.

 @module
 */

import { basename, } from 'node:path';

import { GUEST_MOUNT_POINT, } from '../../config.ts';
import type { FileTransferRoute, } from '../../meta.ts';
import type { Backend, } from '../types.ts';

//region Helpers

/**
 Copies one guest file into the guest's shared mount, then reads it from there.

 @param guestPath - absolute guest path to copy

 @param name - machine name without mvm's prefix

 @param operations - the local backend's exec and pull operations

 @returns the file bytes

 @throws Error when the in-guest copy exits nonzero
 */
async function pullThroughSharedMount({
  guestPath,
  name,
  operations,
}: {
  readonly guestPath: string;
  readonly name: string;
  readonly operations: Pick<Backend, 'exec' | 'pullFile'>;
},): Promise<Buffer> {
  /**
   Path of the file in the guest's shared mount.
   */
  const sharedGuestPath = `${GUEST_MOUNT_POINT}/${basename(guestPath,)}`;
  /**
   Result of copying the file into the shared mount through the guest agent.
   */
  const copy = await operations.exec({
    name,
    words: [
      'cp',
      '--',
      guestPath,
      sharedGuestPath,
    ],
  },);
  if (copy.exitCode !== 0) {
    /**
     Trimmed standard error of the failed copy.
     */
    const said = copy.stderr
      .trim();
    throw new Error(
      `could not copy ${guestPath} into the guest's ${GUEST_MOUNT_POINT} share: the guest cp exited ${String(copy.exitCode,)}${(said === '') ? '' : `: ${said}`}`,
    );
  }
  return await operations.pullFile({
    guestPath: sharedGuestPath,
    name,
  },);
}

//endregion Helpers

//region Pull

/**
 Pulls one guest file out through the route the machine's files move through.

 @param guestPath - absolute guest path to read

 @param name - machine name without mvm's prefix

 @param fileTransferRouteFor - reads the route the machine's create recorded

 @param operations - the local backend's exec and pull operations

 @returns the file bytes

 @example
 ```ts
 const bytes = await pullLocalRunCommitFile({ fileTransferRouteFor, guestPath: '/root/x', name: 'wt-e1a2b3c4', operations });
 ```
 */
export async function pullLocalRunCommitFile({
  fileTransferRouteFor,
  guestPath,
  name,
  operations,
}: {
  readonly fileTransferRouteFor: (name: string,) => Promise<FileTransferRoute>;
  readonly guestPath: string;
  readonly name: string;
  readonly operations: Pick<Backend, 'exec' | 'pullFile'>;
},): Promise<Buffer> {
  /**
   Route this machine's files move through.
   */
  const route = await fileTransferRouteFor(name,);
  if (route === 'guest-agent')
    return await operations.pullFile({
      guestPath,
      name,
    },);
  return await pullThroughSharedMount({
    guestPath,
    name,
    operations,
  },);
}

//endregion Pull
