/**
 Removing the folders this host keeps under Google Cloud machine names that no
 Google Cloud listing carries any more.

 A Google Cloud machine that deletes itself at its run-time limit leaves the
 same things behind locally as one destroyed from here: a folder under the vms
 directory named for it, if anything on this host made one. A destroy removes
 that folder once the listing has let the machine go, and the next listing or
 create does the same for a machine that is already gone.

 Kept Cloud Router and Cloud NAT pairs are left where they stand, as a destroy
 leaves them: they belong to the region, are reused by later machines there, and
 are removed only by `mvm --backend gcloud remove-network`.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { machineFolderNames, } from '../../vm-folder.ts';
import {
  cloudLeftoverNames,
  sweepCloudMachineFolders,
} from '../cloud-machine-folder.ts';
import {
  listGcloudMachines,
  type GcloudLog,
} from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';

//region Helpers

/**
 The unprefixed name of one Google Cloud machine whose full name carries mvm's
 prefix.

 @param fullName - Compute Engine instance name

 @returns the name without the mvm- prefix

 @example
 ```ts
 unprefixedMachineName('mvm-dev-01'); // 'dev-01'
 ```
 */
function unprefixedMachineName(fullName: string,): string {
  return fullName.startsWith(VM_PREFIX,)
    ? fullName.slice(VM_PREFIX.length,)
    : fullName;
}

//endregion Helpers

//region Sweeping

/**
 Removes the folders under the vms directory whose names no Google Cloud machine
 in the selected zones carries and that hold no local machine's records.

 Nothing is listed at the provider when every folder under the vms directory
 holds a local machine's records, or none stands there, so a create on such a
 host costs no extra call.

 @param project - project the commands run in

 @param zones - zones the listing searches

 @param rl - logger the removal reports through

 @param machines - unprefixed names the caller's listing already read, or omitted to read the listing here

 @returns the folder names removed

 @throws Error when the listing cannot be read or a folder cannot be removed

 @example
 ```ts
 await sweepGcloudFoldersOfGoneMachines({ project, rl, zones });
 ```
 */
export async function sweepGcloudFoldersOfGoneMachines({
  machines,
  project,
  rl,
  zones,
}: {
  readonly machines?: readonly string[];
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly zones: readonly string[];
},): Promise<readonly string[]> {
  // Without the caller's listing, only a folder that holds no local machine's records can make one worth reading.
  if (((machines === undefined)
    ? await cloudLeftoverNames({ machines: [], },)
    : await machineFolderNames()).length === 0)
    return [];
  /**
   Names the selected zones list now, read here when the caller supplied none.
   */
  const listed = machines ?? (await listGcloudMachines({
    project,
    zones,
  },)).map(function nameOf(machine,) {
    return unprefixedMachineName(machine.fullName,);
  },);
  /**
   Folders no listed machine and no local machine accounts for.
   */
  const leftovers = await cloudLeftoverNames({ machines: listed, },);
  if (leftovers.length === 0)
    return [];
  return await sweepCloudMachineFolders({
    names: leftovers,
    rl,
  },);
}

//endregion Sweeping
