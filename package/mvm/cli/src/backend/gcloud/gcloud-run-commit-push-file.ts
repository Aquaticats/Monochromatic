/**
 Pushing one host file into a Google Cloud `run-commit` machine through the
 chosen provider's own file transfer.

 @module
 */

import type { ReadonlyDeep, } from 'type-fest';

import { pushFileToGcloudMachine, } from './gcloud-guest-file-transfer.ts';
import type { GcloudRunCommitMachineState, } from './run-commit-machine-state.ts';

/**
 Pushes one host file into a Google Cloud `run-commit` machine.

 @param machines - machines this port created, by unprefixed machine name

 @param name - machine name without mvm's prefix

 @param hostPath - local source path

 @param guestPath - absolute destination path on the machine

 @returns the guest path the file was written to

 @throws Error when both ways of the push fail

 @example
 ```ts
 await pushFileToGcloudRunCommitMachine({ machines, guestPath: '/root/a', hostPath: '/tmp/a', name: 'wt-1' });
 ```
 */
export async function pushFileToGcloudRunCommitMachine({
  guestPath,
  hostPath,
  machines,
  name,
}: {
  readonly guestPath: string;
  readonly hostPath: string;
  readonly machines: ReadonlyDeep<ReadonlyMap<string, GcloudRunCommitMachineState>>;
  readonly name: string;
},): Promise<string> {
  return await pushFileToGcloudMachine({
    guestPath,
    hostPath,
    name,
    project: machines.get(name,)
      ?.project
      .id
      ?? '',
  },);
}
