/**
 The folder a cloud machine's name has on this host, and what a cloud destroy does
 with it.

 A cloud backend keeps nothing of its machines here: the disk and the metadata
 live at the provider, so `create` writes no folder and nothing in `ovh/` or
 `hetzner/` names the account's `vms` directory. A folder named for a cloud
 machine is therefore something else's: a push that named the local backend for a
 name only the cloud knows, or a file a person or a tool kept beside a shared
 folder. Either way it names a machine, and a destroy that ends that machine
 leaves nothing of it here.

 A folder that holds a local machine's records is not this backend's to remove: a
 libvirt machine's disk, domain XML or `meta.json` names a machine that still runs
 on this host, and deleting it would leave libvirt's definition pointing at
 nothing. A destroy that named that machine says so and names the command that
 ends it; a sweep leaves it and says it left it.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import type { BackendKind, } from './types.ts';
import { validateName, } from '../config.ts';
import { pathExists, } from '../path-exists.ts';
import {
  folderHoldsMachineRecords,
  machineFolder,
  machineFolderNames,
  namesWithNoMachine,
  removeMachineFolder,
} from '../vm-folder.ts';

/**
 The logger a removal reports through.
 */
type RemovalLogger = {
  readonly debug: (message: string,) => void;
  readonly info: (message: string,) => void;
};

/**
 What stands under one cloud machine's name on this host.
 */
type FolderState = 'absent' | 'local-machine' | 'left-over';

/**
 Reads what stands under one machine's name on this host.

 @param name - VM name without the mvm- prefix

 @returns whether nothing stands there, a local machine's records do, or a
 folder that is no local machine's

 @example
 ```ts
 const state = await folderState({ name: 'dev-01' }); // 'left-over'
 ```
 */
async function folderState({ name, }: { readonly name: string; },): Promise<FolderState> {
  /**
   Folder this host has under the machine's name.
   */
  const folder = machineFolder({ name, },);
  if (!(await pathExists(folder,)))
    return 'absent';
  return (await folderHoldsMachineRecords({ folder, },))
    ? 'local-machine'
    : 'left-over';
}

/**
 Removes the folder this host kept under one cloud machine's name, if any, for a
 destroy that named that machine.

 @param kind - backend asking, which the refusal and the log lines name

 @param name - VM name without the mvm- prefix

 @param rl - tagged logger the removal is reported through

 @returns whether a folder stood there and was removed

 @throws Error when the folder holds a local machine's records, which only the
 local backend's destroy may end

 @example
 ```ts
 await removeCloudMachineFolder({ kind: 'ovh', name: 'dev-01', rl });
 ```
 */
export async function removeCloudMachineFolder({
  kind,
  name,
  rl,
}: {
  readonly kind: BackendKind;
  readonly name: string;
  readonly rl: RemovalLogger;
},): Promise<boolean> {
  /**
   What this host keeps under the machine's name.
   */
  const state = await folderState({ name, },);
  if (state === 'absent')
    return false;
  if (state === 'local-machine') {
    throw new Error(
      `the ${kind} backend leaves ${machineFolder({ name, },)} alone: it holds a local machine's records, so the machine named ${name} belongs to the libvirt backend, and \`mvm --backend libvirt destroy ${name}\` is what removes it`,
    );
  }
  await removeMachineFolder({
    name,
    rl,
  },);
  return true;
}

/**
 Names the folders this host kept under cloud machine names that no listing
 carries and that hold no local machine's records.

 A folder holding a local machine's records belongs to a machine the libvirt
 backend ends, so a cloud backend neither names it as a leftover nor sweeps it:
 the local backend's own leftovers list is where it appears, and its destroy is
 what removes it.

 @param machines - the names this backend's listing carries

 @returns the folder names no listing carries and no local machine owns

 @example
 ```ts
 await cloudLeftoverNames({ machines: ['dev-01'] }); // ['left-over']
 ```
 */
export async function cloudLeftoverNames({
  machines,
}: {
  readonly machines: readonly string[];
},): Promise<readonly string[]> {
  /**
   Folders under the vms directory that the listing does not account for.
   */
  const unaccounted = namesWithNoMachine({
    folders: await machineFolderNames(),
    machines,
  },);
  /**
   Each unaccounted folder paired with what this host keeps under it.
   */
  const states = await Promise.all(unaccounted.map(async function stateOf(name,): Promise<{
    readonly name: string;
    readonly state: FolderState;
  }> {
    return {
      name,
      state: await folderState({ name, },),
    };
  },),);
  return states
    .filter(function noLocalMachine(entry,): boolean {
      return entry.state === 'left-over';
    },)
    .map(function named(entry,): string {
      return entry.name;
    },);
}

/**
 Removes the folders this host kept under cloud machine names that no listing
 carries, for a sweep over every machine.

 A folder that holds a local machine's records is left where it stands: it belongs
 to a machine that is not this backend's to end, and a sweep over one backend's
 machines must not delete another's.

 @param names - folder names the backend's listing does not carry

 @param rl - tagged logger the sweep is reported through

 @returns the names whose folders stood there and were removed

 @example
 ```ts
 await sweepCloudMachineFolders({ names: ['left-over'], rl });
 ```
 */
export async function sweepCloudMachineFolders({
  names,
  rl,
}: {
  readonly names: readonly string[];
  readonly rl: RemovalLogger;
},): Promise<readonly string[]> {
  /**
   Folders removed, in the order the names came.
   */
  const removed: string[] = [];
  /**
   Sentences naming each refused name and why it was left, in the order the names came.
   */
  const refused: string[] = [];
  for (const name of names) {
    try {
      validateName(name,);
    }
    catch (error) {
      /**
       The validator's own explanation of why this name is refused.
       */
      const reason = caughtValueText(error,);
      /**
       Sentence naming the path mvm would have resolved and the action a person can take.
       */
      const sentence = `leaving the folder mvm resolves for the refused name ${name} (${machineFolder({ name, },)}) alone: ${reason}; nothing was removed for it, and mvm removes no folder by a name it refuses. Inspect that path and the machine's listing by hand to end its remains.`;
      rl.info(sentence,);
      refused.push(sentence,);
      continue;
    }
    /**
     What this host keeps under the name; only a folder that is no local machine's
     is swept, so a definition on this host never loses the disk it points at.
     */
    // oxlint-disable-next-line no-await-in-loop -- one folder at a time, each named in the log
    const state = await folderState({ name, },);
    if (state !== 'left-over')
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one folder at a time, each named in the log
    await removeMachineFolder({
      name,
      rl,
    },);
    removed.push(name,);
  }
  if (refused.length
    > 0) {
    throw new Error(refused.join(' ',),);
  }
  return removed;
}
