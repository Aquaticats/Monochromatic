/**
 One image crossing from the data folder into the cache folder: copied under a
 temporary name inside the cache folder, flushed, published with one rename, and
 for a baked template whose old name must stay, a link to the copy replaces the
 old file in one rename.

 `move-images-into-the-cache-folder.ts` runs these for each file it moves.

 @module
 */

import {
  copyFile,
  mkdir,
  open,
  rename,
  rm,
  symlink,
} from 'node:fs/promises';
import { randomUUID, } from 'node:crypto';
import {
  basename,
  dirname,
  join,
} from 'node:path';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, },);
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region One file crossing over

/**
 Copies one file into the cache folder and publishes it under its own name.

 The copy is written under a temporary name in the same folder and then renamed
 into place, so the name `mvm` reads holds either nothing or a whole file. The
 temporary name is removed when anything fails, which leaves the old copy as the
 only copy.

 @param from - path of the file in the data folder

 @param to - path the copy takes in the cache folder

 @throws Error naming both paths and what to do when the copy fails, such as a
 full disk; the file at `from` is untouched

 @example
 ```ts
 await copyIntoPlace({ from: '/home/somebody/.local/share/mvm/images/template-ubuntu.qcow2', to: '/home/somebody/.cache/mvm/images/template-ubuntu.qcow2' });
 ```
 */
export async function copyIntoPlace({
  from,
  to,
}: {
  readonly from: string;
  readonly to: string;
},): Promise<void> {
  /**
   Logger scoped to the copy so a failure names this step.
   */
  const rl = tagged({
    tag: copyIntoPlace.name,
    l,
  },);
  /**
   Folder the copy is written in, and the folder whose entry the rename changes.
   */
  const folder = dirname(to,);
  /**
   Name the copy is written under until it is whole: a name beginning with a dot so
   nothing lists it as an image, and a fresh suffix so two processes copying at
   once cannot write one file.
   */
  const temporary = join(
    folder,
    `.${basename(to,)}.copying-${randomUUID()}`,
  );
  try {
    await mkdir(
      folder,
      { recursive: true, },
    );
    await copyFile(
      from,
      temporary,
    );
    await flush({
      path: temporary,
      rl,
    },);
    await rename(
      temporary,
      to,
    );
  }
  catch (error) {
    rl.debug(`could not copy ${from} to ${to}: ${caughtValueText(error,)}`,);
    await rm(
      temporary,
      { force: true, },
    );
    throw new Error(
      `mvm could not move ${from} into the cache folder at ${to}: ${caughtValueText(error,)}. `
        + `The old file is still there and whole. Free the space it needs under ${folder} `
        + `and run the command again, or delete ${from} and let mvm download it again.`,
      { cause: error, },
    );
  }
  await flush({
    path: folder,
    rl,
  },);
}

/**
 Flushes one path to the disk, or says why it could not and goes on.

 Node refuses `fsync` when its permission model is on, and this package's test
 harness runs with it on, so a copy that could not be flushed is still a copy: what
 the flush adds is surviving a power loss in the same instant.

 @param path - file or folder whose entries are to be flushed

 @param rl - logger of the copy, which records a refusal it went on without

 @example
 ```ts
 await flush({ path: '/home/somebody/.cache/mvm/images/template-ubuntu.qcow2', rl });
 ```
 */
async function flush({
  path,
  rl,
}: {
  readonly path: string;
  readonly rl: { readonly debug: (message: string,) => void; };
},): Promise<void> {
  /**
   Descriptor of the file or folder, read only because a directory refuses a
   writable one, and closed however the flush ends.
   */
  await using handle = await open(
    path,
    'r',
  );
  try {
    await handle.sync();
  }
  catch (error) {
    rl.debug(`could not flush ${path}: ${caughtValueText(error,)}`,);
  }
}

/**
 Replaces the old file with a link to the copy, in one rename.

 @param from - path of the file in the data folder, which becomes the link

 @param rl - logger of the pass, which records a flush it went on without

 @param to - path of the copy the link points at

 @throws The operating system's failure when a link cannot be made or renamed over
 the old file; nothing changes in that case, so the whole old file stays

 @example
 ```ts
 await replaceWithLinkTo({ from: '/home/somebody/.local/share/mvm/images/template-ubuntu.qcow2', rl, to: '/home/somebody/.cache/mvm/images/template-ubuntu.qcow2' });
 ```
 */
export async function replaceWithLinkTo({
  from,
  rl,
  to,
}: {
  readonly from: string;
  readonly rl: { readonly debug: (message: string,) => void; };
  readonly to: string;
},): Promise<void> {
  /**
   Folder the link is made in, whose entries the rename changes.
   */
  const folder = dirname(from,);
  /**
   Name the link is made under until it is renamed over the old file, so the old
   name never holds nothing.
   */
  const temporary = join(
    folder,
    `.${basename(from,)}.linking-${randomUUID()}`,
  );
  try {
    await symlink(
      to,
      temporary,
    );
    await rename(
      temporary,
      from,
    );
  }
  catch (error) {
    await rm(
      temporary,
      { force: true, },
    );
    throw error;
  }
  await flush({
    path: folder,
    rl,
  },);
}

//endregion One file crossing over
