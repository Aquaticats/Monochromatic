/**
 The machine one template bake runs in: a name and a folder of its own, so two
 bakes that run at the same time never remove, start, stop or read each other's
 machine.

 The name says what the machine is, which image it bakes and which process bakes
 it, such as `template-bake-windows-pid4321-1f2e3d4c`. A bake that ends removes
 its machine and folder. A killed bake cannot, so every bake that starts removes
 the machines whose baking process is gone, told apart the way the bake locks
 tell it (`dev-tools-template-bake-lock.ts`). The process number is part of the
 name, so no moment exists in which a machine or folder stands without its owner.

 @module
 */

import { randomBytes, } from 'node:crypto';
import {
  mkdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { isProcessAlive, } from './dev-tools-template-bake-lock.ts';
import { pathExists, } from './path-exists.ts';
import {
  machineFolder,
  machineFolderNames,
} from './vm-folder.ts';
import {
  destroyVm,
  listVms,
  undefineVm,
} from './virsh.ts';

//region Names

/**
 Host name and cloud-init instance ID a Linux or Windows guest has while its
 template is baked.

 It stays the same for every bake, because it stays in the finished template and
 in the digest an update compares. No two bake machines share a network, so the
 guests never meet under this name.
 */
export const TEMPLATE_GUEST_HOSTNAME = 'template-setup';

/**
 Start of every bake machine's name, without the mvm- prefix.
 */
const BAKE_NAME_PREFIX = 'template-bake-';

/**
 Start of the part of a bake machine's name that carries the baking process.
 */
const BAKE_OWNER_PREFIX = 'pid';

/**
 Random bytes that tell apart two bakes of one process.
 */
const BAKE_NAME_RANDOM_BYTES = 4;

/**
 Parts of a name that follow the image: the owner and the random part.
 */
const BAKE_NAME_TRAILING_PARTS = 2;

/**
 Returned for a name no template bake gave its machine.
 */
const NOT_A_BAKE_MACHINE: unique symbol = Symbol('name lacking the image, baking process and random suffix of a template bake',);

/**
 Process number a bake machine's name carries.

 @param name - machine or folder name without the mvm- prefix

 @returns the baking process's number, or {@link NOT_A_BAKE_MACHINE}
 */
function bakeOwnerOf(name: string,): number | typeof NOT_A_BAKE_MACHINE {
  if (!name.startsWith(BAKE_NAME_PREFIX,))
    return NOT_A_BAKE_MACHINE;
  /**
   What follows the prefix: the image, the owner and the random part.
   */
  const parts = name
    .slice(BAKE_NAME_PREFIX.length,)
    .split('-',);
  if (parts.length <= BAKE_NAME_TRAILING_PARTS)
    return NOT_A_BAKE_MACHINE;
  /**
   The owner and random parts, in that order.
   */
  const [owner = '', random = '',] = parts.slice(-BAKE_NAME_TRAILING_PARTS,);
  if (random.length !== (BAKE_NAME_RANDOM_BYTES * 2))
    return NOT_A_BAKE_MACHINE;
  if (!owner.startsWith(BAKE_OWNER_PREFIX,))
    return NOT_A_BAKE_MACHINE;
  /**
   Number after the owner's prefix.
   */
  const pid = Number(owner.slice(BAKE_OWNER_PREFIX.length,),);
  return (Number.isInteger(pid,) && (pid > 0)) ? pid : NOT_A_BAKE_MACHINE;
}

//endregion Names

//region Removal

/**
 Ends one bake machine and removes its folder. A machine that is already stopped
 or was never defined is not a failure.

 @param name - the bake machine's name without the mvm- prefix

 @param rl - logger for status messages
 */
async function removeBakeMachine({
  name,
  rl,
}: {
  readonly name: string;
  readonly rl: { readonly debug: (message: string,) => void; };
},): Promise<void> {
  rl.debug(`cleaning up template bake machine ${name}...`,);
  try {
    await destroyVm({ name, },);
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;

    rl.debug(`template bake machine ${name} could not be stopped: ${String(error,)}`,);
  }
  try {
    await undefineVm({ name, },);
  }
  catch (error) {
    if (!(Error.isError(error,)))
      throw error;

    rl.debug(`template bake machine ${name} could not be undefined: ${String(error,)}`,);
  }
  await rm(
    machineFolder({ name, },),
    {
      force: true,
      recursive: true,
    },
  );
}

/**
 Removes every bake machine and bake folder whose baking process is gone.

 A machine of a running bake stays, because its process is alive. A folder
 holding `meta.json` stays too: a create or a clone wrote it, so it is a guest a
 person made under such a name. A removal that fails is reported and leaves the
 bake that asked free to go on.

 @param rl - logger for status messages
 */
async function removeAbandonedBakeMachines({
  rl,
}: {
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<void> {
  try {
    /**
     Names libvirt holds and names a folder stands under, which differ when a
     bake died before defining its machine or after undefining it.
     */
    const [machines, folders,] = await Promise.all([
      listVms(),
      machineFolderNames(),
    ],);
    for (const name of new Set([
      ...machines,
      ...folders,
    ],)) {
      /**
       Process that baked in this machine, when a bake named it.
       */
      const owner = bakeOwnerOf(name,);
      if ((owner === NOT_A_BAKE_MACHINE) || isProcessAlive(owner,))
        continue;
      // oxlint-disable-next-line no-await-in-loop -- one leftover at a time keeps the report in order
      if (await pathExists(join(
        machineFolder({ name, },),
        'meta.json',
      ),))
        continue;
      rl.info(`removing ${name}, left by a template bake whose process ${String(owner,)} is gone`,);
      // oxlint-disable-next-line no-await-in-loop -- one leftover at a time keeps the report in order
      await removeBakeMachine({
        name,
        rl,
      },);
    }
  }
  catch (error) {
    rl.info(`what an earlier template bake left behind could not be removed: ${String(error,)}`,);
  }
}

//endregion Removal

//region One bake's machine

/**
 One bake's own machine: its name, its folder, and the removal of both when the
 enclosing `await using` block ends.
 */
export type TemplateBakeMachine = AsyncDisposable & {
  /**
   Folder holding the bake's disks, seed and definition; made already.
   */
  readonly folder: string;
  /**
   Machine name without the mvm- prefix.
   */
  readonly name: string;
};

/**
 Removes what killed bakes left, then gives this bake a machine name and folder
 of its own.

 @param image - word for the image the bake makes, such as `windows`; letters,
 digits, `-` and `_`

 @param rl - logger for status messages

 @returns the machine, disposed by stopping and undefining it and removing its folder

 @throws Error when the folder cannot be made

 @example
 ```ts
 await using machine = await templateBakeMachine({ image: 'windows', rl });
 ```
 */
export async function templateBakeMachine({
  image,
  rl,
}: {
  readonly image: string;
  readonly rl: {
    readonly debug: (message: string,) => void;
    readonly info: (message: string,) => void;
  };
},): Promise<TemplateBakeMachine> {
  await removeAbandonedBakeMachines({ rl, },);
  /**
   This bake's own machine name.
   */
  const name = `${BAKE_NAME_PREFIX}${image}-${BAKE_OWNER_PREFIX}${String(process.pid,)}-${
    randomBytes(BAKE_NAME_RANDOM_BYTES,)
      .toString('hex',)
  }`;
  /**
   This bake's own folder.
   */
  const folder = machineFolder({ name, },);
  await mkdir(
    folder,
    { recursive: true, },
  );
  rl.info(`baking the ${image} template in the machine ${name}`,);
  return {
    folder,
    name,
    async [Symbol.asyncDispose](): Promise<void> {
      await removeBakeMachine({
        name,
        rl,
      },);
    },
  };
}

/**
 Word for the image a template file name names, for a bake machine's name.

 @param templateFileName - undated template name, such as `template-ubuntu.qcow2`

 @returns the name without its `template-` start and extension, such as `ubuntu`

 @example
 ```ts
 templateBakeImageOf('template-windows-dev-tools.qcow2'); // 'windows-dev-tools'
 ```
 */
export function templateBakeImageOf(templateFileName: string,): string {
  /**
   File name without its extension.
   */
  const [stem = '',] = templateFileName.split('.',);
  return stem.startsWith('template-',) ? stem.slice('template-'.length,) : stem;
}

//endregion One bake's machine
