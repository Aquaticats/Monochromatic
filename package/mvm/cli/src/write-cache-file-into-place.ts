/**
 Publishes a downloaded or baked cache file whole or not at all.

 Written under a hidden name beside its destination and renamed into place, so the
 cached name holds either nothing or a complete file. A process killed partway, a
 dropped connection and a full disk all leave the hidden path behind at most, and
 never a partial file under the name every later run checks for a complete one.

 @module
 */

import { randomUUID, } from 'node:crypto';
import {
  mkdir,
  rename,
  rm,
} from 'node:fs/promises';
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

/**
 Writes a cache file under a hidden temporary name beside its destination and
 renames it into place once the write returns, so the destination is only ever
 absent or whole.

 The temporary name starts with a dot and carries a fresh suffix, so two writers
 cannot share one file and no listing of cached images takes a part file for an
 image. The temporary file is removed when the write or the rename fails, leaving
 the destination absent and the original failure thrown.

 @param destPath - path the complete file is published under

 @param write - fills the temporary path it is given; its failure aborts the publish

 @throws The failure of {@link write} or of the rename, after the temporary file is
 removed when it can be

 @example
 ```ts
 await writeCacheFileIntoPlace({
   destPath: '/home/somebody/.cache/mvm/images/image.qcow2',
   write: async (temporary) => { await writeWithProgress({ destPath: temporary, savedPath: destPath, response, rl }); },
 });
 ```
 */
export async function writeCacheFileIntoPlace({
  destPath,
  write,
}: {
  readonly destPath: string;
  readonly write: (temporaryPath: string,) => Promise<void>;
},): Promise<void> {
  /**
   Logger scoped to this publish so a cleanup that failed names itself.
   */
  const rl = tagged({
    tag: writeCacheFileIntoPlace.name,
    l,
  },);
  /**
   Folder whose entry the rename changes; created first so the temporary file has
   somewhere to stand.
   */
  const folder = dirname(destPath,);
  /**
   Hidden name the file is written under until it is whole.
   */
  const temporaryPath = join(
    folder,
    `.${basename(destPath,)}.part-${randomUUID()}`,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  try {
    await write(temporaryPath,);
    await rename(
      temporaryPath,
      destPath,
    );
  }
  catch (error) {
    try {
      await rm(
        temporaryPath,
        { force: true, },
      );
    }
    catch (cleanupError) {
      // The write's own failure is the one to report; a part file that could not be
      // removed is named in the debug log rather than replacing it.
      rl.debug(`could not remove the incomplete file ${temporaryPath}: ${caughtValueText(cleanupError,)}`,);
    }
    throw error;
  }
}
