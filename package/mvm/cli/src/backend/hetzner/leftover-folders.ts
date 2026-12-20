/**
 Names the folders under this host's `vms` directory that no Hetzner server is
 behind.

 A cloud backend keeps no folder for its own machines, so a folder that holds a
 local machine's records belongs to the libvirt backend and is not named here;
 that backend's own list names it. Nothing is removed: a person reads the list
 first, and `mvm --backend hetzner destroy <name>` ends one name's remains.

 @module
 */

import { VM_PREFIX, } from '../../config.ts';
import { machineFolderLeftover, } from '../../leftover-removal.ts';
import { cloudLeftoverNames, } from '../cloud-machine-folder.ts';
import type { Leftover, } from '../types.ts';
import { listMvmServers, } from './api-resources.ts';

/**
 Names the folders under this host's `vms` directory that no Hetzner server is
 behind.

 @returns the folder names, in the order the directory holds them

 @example
 ```ts
 const leftovers = await hetznerLeftovers();
 ```
 */
export async function hetznerLeftovers(): Promise<readonly Leftover[]> {
  return (await cloudLeftoverNames({
    machines: (await listMvmServers()).map(function unprefixed(server,): string {
      return server.name
        .startsWith(VM_PREFIX,)
        ? server.name
          .slice(VM_PREFIX.length,)
        : server.name;
    },),
  },)).map(function folderEntry(name,) {
    return machineFolderLeftover({
      backend: 'hetzner',
      name,
    },);
  },);
}
