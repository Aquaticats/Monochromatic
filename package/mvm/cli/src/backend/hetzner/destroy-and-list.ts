/**
 Destroying and listing, on the Hetzner Cloud backend: what a destroy ends at the
 provider and on this host, and what the labelling says.

 A destroy removes the folder this host kept under the machine's name, because a
 machine that is gone at the provider is what such a folder names. A sweep
 deletes every mvm-labelled server, sweeps the labelled snapshot images an
 interrupted clone could have left, and removes the folders under names no server
 carries any more.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import type { VmInfo, } from '../../list.ts';
import {
  cloudLeftoverNames,
  removeCloudMachineFolder,
  sweepCloudMachineFolders,
} from '../cloud-machine-folder.ts';
import {
  deleteImage,
  deleteServer,
  listImages,
  listMvmServers,
  mvmServersNamed,
} from './api-resources.ts';
import {
  MVM_LABEL_SELECTOR,
  validateHetznerName,
} from './config.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Destroy and list

/**
 Destroys a single mvm-managed server by name.
 
 @param name - VM name without the mvm- prefix
 
 @throws Error when no single mvm-managed server matches
 
 @example
 ```ts
 await hetznerDestroy({ name: 'dev-01' });
 ```
 */
export async function hetznerDestroy({ name, }: { readonly name: string; },): Promise<void> {
  validateHetznerName(name,);
  /**
   Logger scoped to this destroy so steps are namespaced.
   */
  const rl = tagged({
    tag: hetznerDestroy.name,
    l,
  },);
  /**
   Target server, resolved label-scoped and exact so unrelated servers are safe, or
   none when the project no longer holds one of that name.
   */
  const [server,] = await mvmServersNamed({ name, },);
  if (server === undefined) {
    rl.info(`no Hetzner server is named ${name} any more`,);
  }
  else {
    rl.info(`destroying ${name} (id ${String(server.id,)})`,);
    await deleteServer({ id: server.id, },);
    rl.info(`VM ${name} destroyed`,);
  }
  /**
   Whether a folder stood under the machine's name on this host and went.
   */
  const hadFolder = await removeCloudMachineFolder({
    kind: 'hetzner',
    name,
    rl,
  },);
  if ((server === undefined) && (!hadFolder)) {
    throw new Error(
      `no mvm-managed Hetzner server named ${name}, and this host keeps no folder for it either`,
    );
  }
  if (hadFolder)
    rl.info(`nothing this host kept for ${name} is left`,);
}

/**
 Destroys every mvm-managed server, then sweeps mvm-managed snapshot images as
 a backstop against leaked clone snapshots. Both are scoped by the ownership
 label selector, never by name prefix.
 
 @throws Error when a delete fails
 
 @example
 ```ts
 await hetznerDestroyAll();
 ```
 */
export async function hetznerDestroyAll(): Promise<void> {
  /**
   Logger scoped to this bulk destroy so steps are namespaced.
   */
  const rl = tagged({
    tag: hetznerDestroyAll.name,
    l,
  },);
  /**
   Every mvm-labelled server, the only deletion scope.
   */
  const servers = await listMvmServers();
  if (servers.length === 0) {
    rl.info('no VMs to destroy',);
  }
  else {
    rl.info(`destroying all ${String(servers.length,)} VMs`,);
    for (const server of servers) {
      // oxlint-disable-next-line no-await-in-loop -- sequential to avoid hammering the API
      await deleteServer({ id: server.id, },);
    }
  }

  /**
   mvm-labelled snapshot images; swept so an interrupted clone cannot leak one.
   */
  const images = await listImages({
    labelSelector: MVM_LABEL_SELECTOR,
    type: 'snapshot',
  },);
  for (const image of images) {
    // oxlint-disable-next-line no-await-in-loop -- sequential to avoid hammering the API
    await deleteImage({ id: image.id, },);
  }

  /**
   The listing this sweep read, which decides which folders it may remove: the
   servers it deleted, and the names no server carried before the deletes.
   */
  const machines = servers.map(function unprefixed(server,) {
    return server.name
      .startsWith(VM_PREFIX,)
      ? server.name
        .slice(VM_PREFIX.length,)
      : server.name;
  },);
  /**
   Folders this host kept under names no server carries.
   */
  const leftovers = await cloudLeftoverNames({ machines, },);
  await sweepCloudMachineFolders({
    names: [
      ...machines,
      ...leftovers,
    ],
    rl,
  },);
  if (leftovers.length === 0) {
    rl.info('this host keeps no folder for a machine the project no longer holds',);
  }
}

/**
 Lists mvm-managed servers (by ownership label) with their state.
 
 @returns VM entries with the unprefixed name and Hetzner status
 
 @example
 ```ts
 const vms = await hetznerList();
 ```
 */
export async function hetznerList(): Promise<readonly VmInfo[]> {
  return (await listMvmServers()).map(function toVmInfo(server,) {
    return {
      name: server.name
        .startsWith(VM_PREFIX,)
        ? server.name
          .slice(VM_PREFIX.length,)
        : server.name,
      state: server.status,
      /**
       Size the server was made with, when the response embeds it; a response
       that does not is one mvm cannot tell the size from, so it says nothing.
       */
      ...((server.server_type
        .memory
        === undefined) ? {} : { memoryGiB: server.server_type
          .memory, }),
      ...((server.server_type
        .cores
        === undefined) ? {} : { vcpus: server.server_type
          .cores, }),
    };
  },);
}

//endregion Destroy and list
