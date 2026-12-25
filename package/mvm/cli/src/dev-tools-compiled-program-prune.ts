/**
 Removing older cache keys of one compiled program and base once a newer key
 stands and no image recipe names the older one.

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  readdir,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { CompiledProgramName, } from './dev-tools-compiled-program-key.ts';

/**
 Logger root for this module.
 */
const l = tagged({ tag: 'mvm', },);

//region Pruning

/**
 Removes older cache keys of one program and base that no image recipe names.

 @param base - target base of the program

 @param name - program name

 @param newestKey - key that just stood

 @param root - folder holding every compiled key

 @example
 ```ts
 await pruneOlderKeysOf({ base: 'ubuntu-24.04', name: 'git', newestKey, root });
 ```
 */
export async function pruneOlderKeysOf({
  base,
  name,
  newestKey,
  root,
}: {
  readonly base: string;
  readonly name: CompiledProgramName;
  readonly newestKey: string;
  readonly root: string;
},): Promise<void> {
  /**
   Prefix every key of this program and base carries.
   */
  const prefix = `${name}-${base}-`;
  /**
   Cache folders that may belong to this program and base.
   */
  const entries = await (async function readEntries(): Promise<readonly Dirent[]> {
    try {
      return await readdir(
        root,
        { withFileTypes: true, },
      );
    }
    catch (error: unknown) {
      // A cache folder that does not exist yet has no older key to prune.
      tagged({
        tag: pruneOlderKeysOf.name,
        l,
      },)
        .debug(`could not list ${root}: ${caughtValueText(error,)}`,);
      return [];
    }
  })();
  for (const entry of entries) {
    if (!entry.isDirectory())
      continue;
    if (entry.name === newestKey)
      continue;
    if (!entry.name.startsWith(prefix,))
      continue;
    /**
     Folder of one older key.
     */
    const folder = join(
      root,
      entry.name,
    );
    /**
     Markers naming image recipes that used this key, if any.
     */
    // oxlint-disable-next-line no-await-in-loop -- one older key folder is checked at a time
    const markers = (await readdir(folder,)).filter(function isMarker(file,) {
      return file.startsWith('used-by-',);
    },);
    if (markers.length > 0)
      continue;
    // oxlint-disable-next-line no-await-in-loop -- one older key folder is removed at a time
    await rm(
      folder,
      {
        force: true,
        recursive: true,
      },
    );
  }
}

//endregion Pruning
