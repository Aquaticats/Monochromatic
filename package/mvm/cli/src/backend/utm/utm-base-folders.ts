/**
 UTM base folders and the old bases that leave once no machine stands on them.
 */

import {
  shellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  readHostNotes,
  withHostHold,
} from '../hosts/index.ts';
import { runMacScript, } from './utm-base-host-script.ts';
import { UTM_BASE_MAX_AGE_MS, } from './utm-base-freshness.ts';
import {
  BASE_NOTE_NAME,
  NO_READY_BASE,
  readReadyBaseRecord,
  type UtmBaseRecord,
} from './utm-base-record.ts';

import {
  runUtmctl,
} from './utmctl.ts';

/**
 One standing base as old-base removal reads it.

 @example
 ```ts
 const base: UtmBaseForRemoval = { folder: '/Volumes/MacData/mvm/base', madeAt: '2026-12-27T00:00:00.000Z', recipeDigest: 'abc', uuid: 'UUID' };
 ```
 */
export type UtmBaseForRemoval = {
  readonly folder: string;
  readonly madeAt: string;
  readonly recipeDigest: string;
  readonly uuid: string;
};

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Display name UTM lists the original base folder under.
 */
const ORIGINAL_BASE_DISPLAY_NAME = 'mvm-base';

/**
 Hexadecimal characters of the recipe digest a beside base folder names.
 */
const DIGEST_PREFIX_LENGTH = 8;

//endregion Constants

//region Helpers

/**
 Bundle path of one base folder.

 @param folder - base folder on the Mac

 @returns bundle path inside the folder

 @example
 ```ts
 baseBundleOf('/Volumes/MacData/mvm/base'); // '/Volumes/MacData/mvm/base/mvm-base.utm'
 ```
 */
export function baseBundleOf(folder: string,): string {
  return `${folder}/mvm-base.utm`;
}

/**
 Whether a base bundle still stands in its folder.

 @param alias - SSH alias of the Mac

 @param folder - base folder on the Mac

 @returns whether the bundle folder stands

 @example
 ```ts
 const stands = await baseFolderStands({ alias: 'm1', folder: '/Volumes/MacData/mvm/base' });
 ```
 */
export async function baseFolderStands({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<boolean> {
  /**
   Answer the Mac gave about the bundle folder.
   */
  const answer = await runMacScript({
    alias,
    script: `if [ -d ${shellQuote(baseBundleOf(folder,),)} ]; then printf YES; else printf NO; fi`,
  },);
  return answer.trim() === 'YES';
}

/**
 Display name UTM lists one base folder under: the original name for the kept
 `base` folder, a name of its own for every other folder.

 @param folder - base folder on the Mac

 @returns display name for the bundle

 @example
 ```ts
 baseDisplayNameOf('/Volumes/MacData/mvm/base-123-a'); // 'mvm-base-base-123-a'
 ```
 */
export function baseDisplayNameOf(folder: string,): string {
  /**
   Last path part of the base folder.
   */
  const baseId = folder.slice(
    Math.max(
      folder.lastIndexOf('/',),
      folder.lastIndexOf('\\',),
    ) + 1,
  );
  return baseId === 'base' ? ORIGINAL_BASE_DISPLAY_NAME : `mvm-base-${baseId}`;
}

/**
 Folder of a fresh base made beside the one that stands.

 @param root - mvm's root folder on the Mac

 @param digest - recipe digest the base is made for

 @returns a folder name no other base used

 @example
 ```ts
 besideBaseFolder({ digest: 'abcdef0123456789', root: '/Volumes/MacData/mvm' });
 ```
 */
export function besideBaseFolder({
  digest,
  root,
}: {
  readonly digest: string;
  readonly root: string;
},): string {
  return `${root}/base-${String(Date.now(),)}-${digest.slice(
    0,
    DIGEST_PREFIX_LENGTH,
  )}`;
}

/**
 Every base folder that stands on the Mac, original and beside-named alike.

 @param alias - SSH alias of the Mac

 @param root - mvm's root folder on the Mac

 @returns base folder paths

 @example
 ```ts
 const folders = await baseFoldersOf({ alias: 'm1', root: '/Volumes/MacData/mvm' });
 ```
 */
export async function baseFoldersOf({
  alias,
  root,
}: {
  readonly alias: string;
  readonly root: string;
},): Promise<readonly string[]> {
  /**
   Folders the Mac printed, one per line.
   */
  const printed = await runMacScript({
    alias,
    script: `for d in ${shellQuote(root,)}/base ${shellQuote(root,)}/base-*; do if [ -d "$d" ]; then printf '%s\\n' "$d"; fi; done`,
  },);
  return printed.split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(Boolean,);
}

/**
 All ready bases on the Mac.

 @param alias - SSH alias of the Mac

 @param root - mvm's root folder on the Mac

 @returns ready base records

 @example
 ```ts
 const bases = await readyBasesOf({ alias: 'm1', root: '/Volumes/MacData/mvm' });
 ```
 */
export async function readyBasesOf({
  alias,
  root,
}: {
  readonly alias: string;
  readonly root: string;
},): Promise<readonly UtmBaseRecord[]> {
  /**
   Folders that stand on the Mac.
   */
  const folders = await baseFoldersOf({
    alias,
    root,
  },);
  /**
   Records found so far.
   */
  /**
   Records read from each folder, absent when one has no ready record.
   */
  const found = await Promise.all(folders.map(async function readFolder(folder,) {
    /**
     Record of one folder, or the absent sentinel.
     */
    const record = await readReadyBaseRecord({
      alias,
      bundle: baseBundleOf(folder,),
      folder,
    },);
    return record;
  },),);
  return found.filter(function ready(record,): record is UtmBaseRecord {
    return record !== NO_READY_BASE;
  },);
}

/**
 Whether a machine note other than a base's stands on the Mac, so no old base
 may leave.

 @param alias - SSH alias of the Mac

 @returns whether such a note stands

 @example
 ```ts
 const stands = await machineNoteStands({ alias: 'm1' });
 ```
 */
export async function machineNoteStands({ alias, }: { readonly alias: string; },): Promise<boolean> {
  /**
   Notes standing on the Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  return notes.some(function machineNote(note,) {
    return note.name !== BASE_NOTE_NAME;
  },);
}

/**
 Removes old ready bases that are past a day or older bases of the kept
 recipe, under the Mac's hold, once no machine note stands. A younger base of
 another recipe stays until its day ends so two checkouts do not evict each
 other's fresh bases.

 @param alias - SSH alias of the Mac

 @param bases - bases standing before

 @param keepFolder - folder of the fresh base to keep

 @param keepDigest - recipe digest of the fresh base to keep

 @param onLine - sink for one removed-base line

 @param nowMs - current time in milliseconds, defaulting to the clock

 @returns whether old bases were left because a machine note stands

 @example
 ```ts
 await removeOldBases({ alias: 'm1', bases, keepFolder: '/Volumes/MacData/mvm/base', keepDigest: 'abc', onLine: console.log });
 ```
 */
export async function removeOldBases({
  alias,
  bases,
  holding = false,
  keepDigest,
  keepFolder,
  nowMs = Date.now(),
  onLine,
}: {
  readonly alias: string;
  readonly bases: readonly UtmBaseForRemoval[];
  readonly holding?: boolean;
  readonly keepDigest: string;
  readonly keepFolder: string;
  readonly onLine: (line: string,) => void;
  readonly nowMs?: number;
},): Promise<boolean> {
  /**
   Bases other than the fresh one that are old enough to leave: past a day,
   or older bases of the kept recipe.
   */
  const old = bases.filter(function removable(base,) {
    if (base.folder === keepFolder)
      return false;
    /**
     Age of one base in milliseconds.
     */
    const ageMs = nowMs - Date.parse(base.madeAt,);
    return (base.recipeDigest === keepDigest) || (ageMs >= UTM_BASE_MAX_AGE_MS);
  },);
  if (old.length === 0)
    return false;
  /**
   Removes each selected old base once no machine note stands.

   @returns whether old bases were left because a machine note stands
   */
  async function removeUnderHold(): Promise<boolean> {
    if (await machineNoteStands({ alias, },)) {
      onLine(`kept the old UTM base${old.length === 1 ? '' : 's'} on host ${alias}: a machine still stands on it`,);
      return true;
    }
    /**
     Lines one old base removal prints, in the order of the old bases.
     */
    const lines = await Promise.all(old.map(async function removeOne(base,) {
      /**
       Folder of one old base.
       */
      const baseFolder = base.folder;
      /**
       Answer UTM gave to the delete.
       */
      const deleted = await runUtmctl({
        alias,
        args: [
          'delete',
          base.uuid,
        ],
      },);
      if (deleted.status !== 0) {
        /**
         What UTM printed on standard error.
         */
        const { stderr: rawStderr, } = deleted;
        /**
         Standard output before trimming.
         */
        const { stdout: rawStdout, } = deleted;
        /**
         Standard error text, trimmed.
         */
        const stderr = rawStderr.trim();
        /**
         Standard output text, trimmed.
         */
        const stdout = rawStdout.trim();
        /**
         What UTM printed for its refusal.
         */
        const words = (stderr !== '') ? stderr : ((stdout !== '') ? stdout : 'no output');
        return `kept the old UTM base ${baseFolder} on host ${alias}: UTM refused to delete it: ${words}`;
      }
      await runMacScript({
        alias,
        script: `rm -rf -- ${shellQuote(baseFolder,)}`,
      },);
      return `removed the old UTM base ${baseFolder} on host ${alias}`;
    },),);
    for (const line of lines)
      onLine(line,);
    return false;
  }
  if (holding)
    return await removeUnderHold();
  return await withHostHold({
    alias,
    fn: removeUnderHold,
    os: 'macos',
  },);
}

//endregion Helpers
