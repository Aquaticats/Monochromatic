/**
 Removing older cache keys of one compiled program and base once a newer key
 stands, by age alone.

 An archive is needed only while an image is baked. Another bake may be reading
 one right now, so nothing younger than a day is removed; the newest key always
 stays.
 */

import type { Dirent, } from 'node:fs';
import {
  readdir,
  rm,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { MS_PER_DAY, } from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { CompiledProgramName, } from './dev-tools-compiled-program-key.ts';

/**
 Logger root for this module.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Sentinel saying one older folder's age could not be read.
 */
const NO_AGE: unique symbol = Symbol('folder age could not be read',);

//region Constants

/**
 How long an older archive of a program and base is kept: a day, so a bake
 reading it has time to finish.
 */
export const COMPILED_PROGRAM_OLDER_KEEP_MS: number = MS_PER_DAY;

//endregion Constants

//region Pruning

/**
 Removes older cache keys of one program and base that are older than a day,
 always keeping the newest key.

 @param base - target base of the program

 @param name - program name

 @param newestKey - key that just stood

 @param root - folder holding every compiled key

 @param nowMs - current time in milliseconds, for tests

 @example
 ```ts
 await pruneOlderKeysOf({ base: 'ubuntu-24.04', name: 'git', newestKey, root });
 ```
 */
export async function pruneOlderKeysOf({
  base,
  name,
  newestKey,
  nowMs = Date.now(),
  root,
}: {
  readonly base: string;
  readonly name: CompiledProgramName;
  readonly newestKey: string;
  readonly nowMs?: number;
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
    /**
     Folder name of one cache entry.
     */
    const entryName = entry.name;
    if (!entryName.startsWith(prefix,))
      continue;
    /**
     Folder of one older key.
     */
    const folder = join(
      root,
      entry.name,
    );
    /**
     Time one older key last changed, or absent when it cannot be read.
     */
    // oxlint-disable-next-line no-await-in-loop -- one older key folder is checked at a time
    const ageMs = await (async function lastChange(): Promise<number | typeof NO_AGE> {
      try {
        return (await stat(folder,)).mtimeMs;
      }
      catch (error: unknown) {
        tagged({
          tag: pruneOlderKeysOf.name,
          l,
        },)
          .debug(`could not read the age of ${folder}: ${caughtValueText(error,)}`,);
        return NO_AGE;
      }
    })();
    if ((ageMs === NO_AGE) || ((nowMs - ageMs) < COMPILED_PROGRAM_OLDER_KEEP_MS))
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
