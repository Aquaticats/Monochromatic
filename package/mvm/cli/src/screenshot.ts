/**
 Saves a picture of a local guest's screen.

 The owner asked on 2026-12-18 to see a guest's screen, for every guest that has
 one (`doc/planning/mvm-creates-reactos-guests-from-nightly-builds.md`). libvirt's
 `virsh screenshot` takes it; it worked on a guest with no `<graphics>` element
 and wrote PNG when measured that day.

 The picture is first written into the guest's own folder, which libvirt's daemon
 can always write to, including the Flatpak libvirt whose sandbox may not reach
 the folder a caller names, and then copied to the caller's file.

 @module
 */

import { randomUUID, } from 'node:crypto';
import {
  copyFile,
  rm,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  validateName,
  VM_PREFIX,
  VMS_DIR,
} from './config.ts';
import { readVmMeta, } from './meta.ts';
import { defaultScreenOf, } from './screen-mode.ts';
import { virsh, } from './virsh.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

/**
 Saves a picture of a running guest's screen to a file.

 @param file - where the picture is saved, relative to the working folder or absolute

 @param name - VM name without the mvm- prefix

 @returns the picture's absolute path

 @throws Error when the guest was made without a screen

 @throws {@link CommandFailedError} when libvirt cannot take the picture, as for a guest that is not running

 @example
 ```ts
 const saved = await screenshot({ file: 'ros.png', name: 'ros-01' });
 ```
 */
export async function screenshot({
  file,
  name,
}: {
  readonly file: string;
  readonly name: string;
},): Promise<string> {
  validateName(name,);
  /**
   Logger scoped to this picture.
   */
  const rl = tagged({
    tag: screenshot.name,
    l,
  },);
  /**
   The guest's folder.
   */
  const vmDir = join(
    VMS_DIR,
    name,
  );
  /**
   The guest's record, which says whether it has a screen.
   */
  const meta = await readVmMeta(vmDir,);
  if ((meta.screen ?? defaultScreenOf(meta.osFamily,)) === 'off') {
    throw new Error(
      `VM ${name} was made without a screen, so there is no picture to save: a ${meta.osFamily} guest gets none unless its create asks for one with --screen on`,
    );
  }
  /**
   Where libvirt writes the picture first.
   */
  const inFolder = join(
    vmDir,
    `.screenshot-${randomUUID()}.png`,
  );
  /**
   Where the caller asked for it.
   */
  const target = resolve(file,);
  /**
   Removes the picture's first copy however the copy ends.
   */
  await using _firstCopy = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        inFolder,
        { force: true, },
      );
    },
  };
  await virsh({ args: [
    'screenshot',
    `${VM_PREFIX}${name}`,
    '--file',
    inFolder,
  ], },);
  await copyFile(
    inFolder,
    target,
  );
  rl.info(`saved the screen of ${name} to ${target}`,);
  return target;
}
