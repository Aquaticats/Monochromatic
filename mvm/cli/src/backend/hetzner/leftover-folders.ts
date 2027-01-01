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
import { IncompleteListingError, } from '../../incomplete-listing.ts';
import { machineFolderLeftover, } from '../../leftover-removal.ts';
import { cloudLeftoverNames, } from '../cloud-machine-folder.ts';
import type { Leftover, } from '../types.ts';
import { readLabelledServers, } from './labelled-server-listing.ts';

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
  /**
   Listing every server, read with the same verification a sweep uses; a
   partial listing could call a live machine's folder a leftover, so it refuses
   before any folder is named.
   */
  const listing = await readLabelledServers({ use: 'lifecycle', },);
  /**
   Verified servers and the reason the listing was incomplete, when it was.
   */
  const {
    incomplete,
    servers,
    unavailable,
  } = listing;
  if (incomplete) {
    throw new IncompleteListingError({
      machines: [],
      unavailable,
    },);
  }
  return (await cloudLeftoverNames({
    machines: servers.map(function unprefixed(server,): string {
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
