/**
 Refuses a local create or clone whose destination name a machine on this host
 already holds, before anything is written under that name.

 A local machine is taken when its folder under the account's `vms` directory is
 already there, or when libvirt defines a domain of its name. Without the refusal
 the create or clone runs `qemu-img create` or `qemu-img convert` straight onto
 the existing `disk.qcow2`, destroying the disk before `virsh define` fails for a
 duplicate name.

 @module
 */

import { VM_PREFIX, } from './config.ts';
import { pathExists, } from './path-exists.ts';
import {
  folderHoldsMachineRecords,
  machineFolder,
} from './vm-folder.ts';
import { listVms, } from './virsh.ts';

/**
 Refuses a destination name a local machine already holds.

 @param name - destination VM name without the mvm- prefix

 @throws Error naming the holder and the command that ends it, when the name is held

 @example
 ```ts
 await assertLocalNameIsFree({ name: 'dev-01' });
 ```
 */
export async function assertLocalNameIsFree({
  name,
}: {
  readonly name: string;
},): Promise<void> {
  /**
   Folder a machine of this name keeps on this host.
   */
  const folder = machineFolder({ name, },);

  if (await pathExists(folder,)) {
    /**
     Whether the folder holds files of a machine, which a create would overwrite.
     */
    const holdsMachine = await folderHoldsMachineRecords({ folder, },);
    throw new Error(
      holdsMachine
        ? `VM ${name} already exists: its folder ${folder} holds a machine, and creating another machine under that name would overwrite its disk. End that machine with \`mvm --backend libvirt destroy ${name}\` before creating another of that name.`
        : `VM ${name} already exists: its folder ${folder} is already there, and creating another machine under that name would write into it. End it with \`mvm --backend libvirt destroy ${name}\` before creating another of that name.`,
    );
  }

  if ((await listVms()).includes(name,)) {
    throw new Error(
      `VM ${name} already exists: libvirt lists the domain ${VM_PREFIX}${name}, and creating another machine under that name would fail after making a new disk. End that machine with \`mvm --backend libvirt destroy ${name}\` before creating another of that name.`,
    );
  }
}
