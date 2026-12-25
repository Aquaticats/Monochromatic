/**
 The detached worker that ends machines runs left behind, one worker per
 provider at a time, and leaves its lines for a later command to read.

 @module
 */

import { join, } from 'node:path';

import {
  acquireRunCommitLock,
  RunCommitMachineBusyError,
  type RunCommitMachineLock,
} from './run-commit/run-commit-lock.ts';
import {
  createProviderRecordStore,
} from './provider-records.ts';
import {
  resolveBackendKind,
  selectBackendWithStoredCredentials,
} from './registry.ts';
import {
  RUN_SWEEP_LOCK_DIRECTORY_NAME,
  runSweepLockName,
  workOnEndedRunMachines,
} from './run-owned-machines.ts';

/**
 Runs one provider's sweep in this detached process, doing nothing when another
 worker of the same provider is already working.

 @param kindWord - backend kind the command line named

 @example
 ```ts
 await runOwnedMachineSweepWorker({ kindWord: 'beam' });
 ```
 */
export async function runOwnedMachineSweepWorker({
  kindWord,
}: {
  readonly kindWord: string;
},): Promise<void> {
  /**
   Backend kind this worker sweeps.
   */
  const kind = resolveBackendKind(kindWord,);
  /**
   Record store of this account.
   */
  const records = createProviderRecordStore();
  /**
   Folder holding per-provider worker locks.
   */
  const lockDirectory = join(
    records.dir,
    RUN_SWEEP_LOCK_DIRECTORY_NAME,
  );
  /**
   The provider's sweep lock, held for the whole of this worker's work, absent
   when another worker of the same provider already holds it.
   */
  const acquired = await (async function acquiredLock(): Promise<
    | {
      readonly held: false;
    }
      | {
        readonly held: true;
        readonly lock: RunCommitMachineLock;
      }
    > {
    try {
      return {
        held: true,
        lock: await acquireRunCommitLock({
          lockDirectory,
          name: runSweepLockName(kind,),
        },),
      };
    }
    catch (error: unknown) {
      if (error instanceof RunCommitMachineBusyError)
        return { held: false, };
      throw error;
    }
  })();
  if (!acquired.held)
    return;
  /**
   The held lock, disposed when this worker finishes.
   */
  await using _held = acquired.lock;
  /**
   Backend of this provider, loaded with the stored credentials of this home.
   */
  const backend = await selectBackendWithStoredCredentials(kind,);
  await workOnEndedRunMachines({
    backend,
    kind,
    records,
  },);
}
