import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { validateName, } from './config.ts';
import { pathExists, } from './path-exists.ts';
import {
  destroyVm,
  listVms,
  undefineVm,
} from './virsh.ts';
import {
  machineFolder,
  machineFolderNames,
  namesWithNoMachine,
  removeMachineFolder,
} from './vm-folder.ts';

/**
 Logger root for mvm after removing the package log shim.
 
 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region One machine

/**
 Removes a machine's libvirt definition, if libvirt has one, and reports whether
 it had one.

 The stop and the `undefine` are the two calls this command sent before this
 round, so a machine that is defined takes no call it did not take then.
 Whether libvirt had a definition is decided by what those two answered,
 and the listing is asked only where the `undefine` failed,
 because that is the one answer a failure cannot settle:
 libvirt's own words for "no such domain" are quoted differently by each version,
 and a machine this call's `undefine` lost a race over is gone just as a machine
 libvirt never defined is.
 A machine libvirt still defines after the failed `undefine` refuses to go,
 because removing the disk its definition points at leaves a definition pointing
 at nothing.

 @param name - VM name without the mvm- prefix

 @param rl - tagged logger the steps are reported through

 @returns whether libvirt had a definition to remove

 @throws Error when libvirt still defines the machine after the undefine, so
 nothing of it may be removed from this host

 @example
 ```ts
 await undefineIfDefined({ name: 'dev-01', rl });
 ```
 */
async function undefineIfDefined({
  name,
  rl,
}: {
  readonly name: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<boolean> {
  /**
   What the two calls proved about libvirt's definition of this machine.
   */
  const found = { defined: false, };
  try {
    await destroyVm({ name, },);
    found.defined = true;
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;

    rl.debug('VM was not running, proceeding with undefine',);
  }

  try {
    await undefineVm({ name, },);
    found.defined = true;
  }
  catch (error) {
    /**
     Whether libvirt still defines the machine, which decides whether the folder
     may go: a definition pointing at a removed disk is worse than a folder left.
     */
    if ((await listVms()).includes(name,))
      throw error;

    rl.debug(`libvirt lost the definition of ${name} while it was removed`,);
  }
  if (!found.defined)
    rl.info(`libvirt defines no machine named ${name}`,);
  return found.defined;
}

/**
 Destroys a single VM by force-stopping it, removing its libvirt definition, and
 deleting everything this host kept for it.

 A machine no longer defined by libvirt is not a reason to stop: the folder it
 left is what an interrupted create, a failed clone, or an earlier `destroy` that
 could not undefine leaves behind, and a destroy is the command that ends a
 machine's remains on this host. Only a name that is neither defined nor on disk
 is refused, so a mistyped name still says so.

 @param name - VM name without the mvm- prefix

 @param rl - Tagged logger for status messages

 @throws Error when the name is neither defined by libvirt nor present on disk,
 or when libvirt still defines the machine after the undefine

 @example
 ```ts
 await destroyOne({ name: 'dev-01', rl: logger });
 ```
 */
async function destroyOne(
  {
    name,
    rl,
  }: {
    readonly name: string;
    readonly rl: {
      readonly debug: (msg: string,) => void;
      readonly info: (msg: string,) => void;
    };
  },
): Promise<void> {
  rl.info(`destroying VM ${name}`,);

  /**
   Whether anything this host kept for the machine is on disk.
   */
  const folder = machineFolder({ name, },);
  /**
   Whether the folder stands, which a destroy of a defined machine settles below.
   */
  const heldOnDisk = await pathExists(folder,);

  /**
   Whether libvirt had a definition to remove.
   */
  const wasDefined = await undefineIfDefined({
    name,
    rl,
  },);

  if ((!wasDefined) && (!heldOnDisk)) {
    throw new Error(
      `no VM named ${name}: libvirt defines none, and ${folder} does not exist`,
    );
  }

  await removeMachineFolder({
    name,
    rl,
  },);

  rl.info(`VM ${name} destroyed`,);
}

//endregion One machine

//region Every machine

/**
 Destroys a VM by force-stopping it, removing its libvirt definition,
 and deleting all associated storage and metadata.
 
 @param name - VM name without the mvm- prefix
 
 @throws Error when the VM cannot be undefined (e.g. does not exist)
 
 @example
 ```ts
 await destroy({ name: 'dev-01' });
 ```
 */
export async function destroy({ name, }: { readonly name: string; },): Promise<void> {
  validateName(name,);
  /**
   Tagged logger so destroy entries are scoped to {@link destroy} in the output.
   */
  const rl = tagged({
    tag: destroy.name,
    l,
  },);
  await destroyOne({
    name,
    rl,
  },);
}

/**
 Destroys all managed VMs.
 
 The listing decides what is destroyed, so a folder whose machine libvirt no
 longer defines is not touched here: it names no machine this backend knows, and
 `mvm --backend libvirt leftovers` is the command that names those for a person to
 read.

 @throws Error when any VM cannot be destroyed
 
 @example
 ```ts
 await destroyAll();
 ```
 */
export async function destroyAll(): Promise<void> {
  /**
   Tagged logger so bulk-destroy entries are scoped to {@link destroyAll} in the output.
   */
  const rl = tagged({
    tag: destroyAll.name,
    l,
  },);
  /**
   Current set of managed VM names enumerated before any destruction runs.
   */
  const vms = await listVms();

  if (vms.length
    === 0) {
    rl.info('no VMs to destroy',);
    return;
  }

  rl.info(`destroying all ${String(vms.length,)} VMs`,);
  // Destroy sequentially to avoid overwhelming libvirt with concurrent operations
  for (const name of vms) {
    // oxlint-disable-next-line no-await-in-loop -- intentionally sequential to avoid libvirt contention
    await destroyOne({
      name,
      rl,
    },);
  }
}

//region Folders with no machine

/**
 Names the folders under the account's `vms` directory that no libvirt domain is
 behind.

 A folder no domain accounts for names a machine that was destroyed after its
 domain was lost, one whose create never finished, or one another backend or
 another program keeps. Nothing is removed, so a person reads it first and decides
 with `mvm destroy <name>`, which removes one machine's remains.

 @returns the folder names, in the order the directory holds them

 @example
 ```ts
 const leftovers = await leftovers();
 ```
 */
export async function leftovers(): Promise<readonly string[]> {
  return namesWithNoMachine({
    folders: await machineFolderNames(),
    machines: await listVms(),
  },);
}

//endregion Folders with no machine
