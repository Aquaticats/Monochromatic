/**
 Destroying and listing, on the Hetzner Cloud backend: what a destroy ends at the
 provider and on this host, and what the labelling says.

 A destroy returns only once the action the provider answered the delete with has
 reported the server gone, and it then removes the folder this host kept under the
 machine's name, because a machine that is gone at the provider is what such a
 folder names. The folder goes after the wait, never before: a wait that gives up
 or fails must leave what this host kept for the machine where a person can find
 it. A sweep sends every delete before it waits on any of the actions they
 answered, sweeps the labelled snapshot images an interrupted clone could have
 left, and removes the folders under names no server carries any more.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { VM_PREFIX, } from '../../config.ts';
import { IncompleteListingError, } from '../../incomplete-listing.ts';
import type { VmInfo, } from '../../list.ts';
import { machineFolder, } from '../../vm-folder.ts';
import {
  cloudLeftoverNames,
  removeCloudMachineFolder,
  sweepCloudMachineFolders,
} from '../cloud-machine-folder.ts';
import {
  endEveryMachine,
  standingMachinesSentence,
} from '../destroy-every-machine.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import type { DestroyTarget, } from '../types.ts';
import {
  deleteImage,
  deleteServer,
  listImages,
  mvmServersNamed,
} from './api-resources.ts';
import {
  MVM_LABEL_SELECTOR,
  validateHetznerName,
} from './config.ts';
import {
  type DeletedServer,
  waitForDeleteActions,
} from './delete-wait.ts';
import { readLabelledServers, } from './labelled-server-listing.ts';
import type { HetznerServer, } from './types.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Turns one verified Hetzner server into the row a listing displays.

 @param server - server record already verified by the listing reader

 @returns the listing entry with its unprefixed name and size

 @example
 ```ts
 vmInfoOfServer(server); // { name: 'dev-01', state: 'running' }
 ```
 */
function vmInfoOfServer(server: HetznerServer,): VmInfo {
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
}

//region Destroy and list

/**
 Destroys a single mvm-managed server by name, and returns only once the action
 Hetzner answered the delete with has reported the server gone.

 The word is a name and nothing else here: this backend keeps its own numeric
 identifier for a server, but no command of this build reads one, so the identifier
 reading is refused with a sentence saying so. A name a server shares with another
 is still refused on Hetzner, by the lookup below, because no Hetzner machine has
 been tried for the reading that ends every machine of a name.

 @param by - which reading of the word the caller asked for, absent when it named
 none

 @param word - the server's name without the mvm- prefix

 @throws Error when the identifier reading was asked for, which this backend does
 not read

 @throws Error when no single mvm-managed server matches

 @throws Error when the delete's action reports `error`, does not finish within
 {@link waitForDeleteActions}'s own bound (`DELETE_TIMEOUT_MS` in
 `./delete-wait.ts`), or cannot be read

 @example
 ```ts
 await hetznerDestroy({ word: 'dev-01' });
 ```
 */
export async function hetznerDestroy({
  by,
  word,
}: DestroyTarget,): Promise<void> {
  if (by === 'id') {
    throw new Error(
      `the Hetzner backend looks no server up by its identifier: mvm ends a Hetzner server by the name this tool gave it, and only the OVHcloud backend reads an identifier, so --by id ends nothing here. Name the server instead, as mvm --backend hetzner destroy <name>, and list the names with mvm --backend hetzner list.`,
    );
  }
  if (by === 'run-name')
    refuseRunNameReading({ kind: 'hetzner', },);
  validateHetznerName(word,);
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
  const [server,] = await mvmServersNamed({ name: word, },);
  if (server === undefined) {
    rl.info(`no Hetzner server is named ${word} any more`,);
  }
  else {
    rl.info(`destroying ${word} (id ${String(server.id,)})`,);
    /**
     Action Hetzner answered this delete with, which is what reports the server
     gone.
     */
    const action = await deleteServer({ id: server.id, },);
    rl.info(
      `Hetzner accepted the delete of ${word}; waiting for its action ${String(action.id,)} to report the server gone`,
    );
    await waitForDeleteActions({
      deletes: [
        {
          actionId: action.id,
          name: word,
        },
      ],
      rl,
    },);
    rl.info(`VM ${word} destroyed: Hetzner's action ${String(action.id,)} reported success`,);
  }
  /**
   Whether a folder stood under the machine's name on this host and went.
   */
  const hadFolder = await removeCloudMachineFolder({
    kind: 'hetzner',
    name: word,
    rl,
  },);
  if ((server === undefined) && (!hadFolder)) {
    throw new Error(
      `no mvm-managed Hetzner server named ${word}, and this host keeps no folder for it either: ${machineFolder({
        name: word,
      },)} does not exist`,
    );
  }
  if (hadFolder)
    rl.info(`nothing this host kept for ${word} is left`,);
}

/**
 Destroys every mvm-managed server, then sweeps mvm-managed snapshot images as
 a backstop against leaked clone snapshots. Both are scoped by the ownership
 label selector, never by name prefix.

 Every delete is sent before any of the actions it answered is read, so the
 servers delete in parallel and the wait spends one bound on all of them rather
 than one bound on each.
 
 @throws Error when a delete fails, when an action reports `error`, or when an
 action is not finished after {@link waitForDeleteActions}'s own bound
 (`DELETE_TIMEOUT_MS` in `./delete-wait.ts`)
 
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
   Every mvm-labelled server, the only deletion scope, read with the identifier
   check a delete needs; a partial listing ends the sweep before any delete.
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
      machines: servers.map(vmInfoOfServer,),
      unavailable,
    },);
  }
  /**
   One entry per server whose delete Hetzner accepted, in the order the deletes
   were sent, which is what the wait that follows reads.
   */
  const deleted: DeletedServer[] = [];
  /**
   VM names without the mvm- prefix, in listing order.
   */
  const listedNames = servers.map(function named(server,) {
    return server.name
      .startsWith(VM_PREFIX,)
      ? server.name
        .slice(VM_PREFIX.length,)
      : server.name;
  },);
  /**
   Why a server's delete did not get sent.
   */
  const deleteFailures: string[] = [];
  /**
   Why the wait did not confirm the accepted deletes, when it failed.
   */
  let waitFailure: unknown;
  if (servers.length === 0) {
    rl.info('no VMs to destroy',);
  }
  else {
    rl.info(`destroying all ${String(servers.length,)} VMs`,);
    deleteFailures.push(...await endEveryMachine({
      end: async function deleteOne(server) {
        /**
         Action this delete answered with, which reports the server gone.
         */
        const action = await deleteServer({ id: server.id, },);
        /**
         VM name without the mvm- prefix, which is what the log lines name.
         */
        const serverName = server.name
          .startsWith(VM_PREFIX,)
          ? server.name
            .slice(VM_PREFIX.length,)
          : server.name;
        deleted.push({
          actionId: action.id,
          name: serverName,
        },);
      },
      machines: servers,
      nameOf: function nameOf(server,) {
        return server.name
          .startsWith(VM_PREFIX,)
          ? server.name
            .slice(VM_PREFIX.length,)
          : server.name;
      },
    },),);
    if (deleted.length > 0) {
      if (deleteFailures.length === 0) {
        rl.info('Hetzner accepted every delete; waiting for every action to report its server gone',);
      }
      try {
        await waitForDeleteActions({
          deletes: deleted,
          rl,
        },);
      }
      catch (error: unknown) {
        waitFailure = error;
      }
    }
  }

  /**
   mvm-labelled snapshot images; swept so an interrupted clone cannot leak one.
   */
  const images = await listImages({
    labelSelector: MVM_LABEL_SELECTOR,
    type: 'snapshot',
  },);
  const imageFailures = await endEveryMachine({
    end: async function deleteOne(image) {
      await deleteImage({ id: image.id, },);
    },
    machines: images,
    nameOf: function nameOf(image,) {
      return String(image.id,);
    },
  },);

  /**
   The servers whose delete this sweep confirmed gone.
   */
  const confirmed = (waitFailure === undefined)
    ? deleted.map(function named(entry,) {
      return entry.name;
    },)
    : [];
  /**
   Folders this host kept under names no server carried before the deletes.
   */
  const leftovers = await cloudLeftoverNames({ machines: listedNames, },);
  await sweepCloudMachineFolders({
    names: [
      ...confirmed,
      ...leftovers,
    ],
    rl,
  },);
  if (leftovers.length === 0) {
    rl.info('this host keeps no folder for a machine the project no longer holds',);
  }
  const machineFailures = [...deleteFailures, ...imageFailures,];
  if ((machineFailures.length > 0) || (waitFailure !== undefined)) {
    throw new Error([
      ...((machineFailures.length === 0) ? [] : [standingMachinesSentence(machineFailures,),]),
      ...((waitFailure === undefined) ? [] : [caughtValueText(waitFailure,),]),
    ].join('. ',),);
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
  /**
   Every readable labelled server, and whether anything kept it from being
   complete.
   */
  const listing = await readLabelledServers({ use: 'display', },);
  /**
   Verified servers and the reason the listing was incomplete, when it was.
   */
  const {
    incomplete,
    servers,
    unavailable,
  } = listing;
  /**
   Verified rows a display caller may show even when another record failed.
   */
  const rows = servers.map(vmInfoOfServer,);
  if (incomplete) {
    throw new IncompleteListingError({
      machines: rows,
      unavailable,
    },);
  }
  return rows;
}

//endregion Destroy and list
