/**
 UTM base folders and the old bases that leave once no machine stands on them.
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  readHostNotes,
  withHostHold,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import { runMacScript, } from './utm-base-host-script.ts';
import {
  BASE_NOTE_NAME,
  NO_READY_BASE,
  readReadyBaseRecord,
  type UtmBaseRecord,
} from './utm-base-record.ts';
import {
  posixQuote,
  runUtmctl,
} from './utmctl.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Display name UTM lists the original base folder under.
 */
const ORIGINAL_BASE_DISPLAY_NAME = 'mvm-base';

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
    8,
  )}`;
}

/**
 Every base folder that stands on the Mac, original and beside-named alike.

 @param alias - SSH alias of the Mac

 @param root - mvm's root folder on the Mac

 @returns base folder paths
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
    script: `for d in ${posixQuote(root,)}/base ${posixQuote(root,)}/base-*; do if [ -d "$d" ]; then printf '%s\\n' "$d"; fi; done`,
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
 */
export async function readyBasesOf({
  alias,
  root,
}: {
  readonly alias: string;
  readonly root: string;
},): Promise<readonly UtmBaseRecord[]> {
  /**
   Records found so far.
   */
  const bases: UtmBaseRecord[] = [];
  for (const folder of await baseFoldersOf({ alias, root, },)) {
    // oxlint-disable-next-line no-await-in-loop -- one folder's record read at a time
    const record = await readReadyBaseRecord({
      alias,
      bundle: baseBundleOf(folder,),
      folder,
    },);
    if (record !== NO_READY_BASE)
      bases.push(record,);
  }
  return bases;
}

/**
 Whether a machine note other than a base's stands on the Mac, so no old base
 may leave.

 @param alias - SSH alias of the Mac

 @returns whether such a note stands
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
 Removes old ready bases once no machine note stands, keeping the fresh one.

 @param alias - SSH alias of the Mac

 @param bases - bases standing before

 @param keepFolder - folder of the fresh base to keep

 @param onLine - sink for one removed-base line

 @returns whether old bases were left because a machine note stands
 */
export async function removeOldBases({
  alias,
  bases,
  keepFolder,
  onLine,
}: {
  readonly alias: string;
  readonly bases: readonly UtmBaseRecord[];
  readonly keepFolder: string;
  readonly onLine: (line: string,) => void;
},): Promise<boolean> {
  /**
   Bases other than the fresh one.
   */
  const old = bases.filter(function notKept(base,) {
    return base.folder !== keepFolder;
  },);
  if (old.length === 0)
    return false;
  if (await machineNoteStands({ alias, },)) {
    onLine(`kept the old UTM base${old.length === 1 ? '' : 's'} on host ${alias}: a machine still stands on it`,);
    return true;
  }
  for (const base of old) {
    // oxlint-disable-next-line no-await-in-loop -- one old base removed at a time
    const deleted = await runUtmctl({
      alias,
      args: [
        'delete',
        base.uuid,
      ],
    },);
    if (deleted.status !== 0) {
      /**
       What UTM printed for its refusal.
       */
      const words = deleted.stderr.trim() || deleted.stdout.trim() || 'no output';
      onLine(`kept the old UTM base ${base.folder} on host ${alias}: UTM refused to delete it: ${words}`,);
      continue;
    }
    // oxlint-disable-next-line no-await-in-loop -- one old base folder removed at a time
    await runMacScript({
      alias,
      script: `rm -rf -- ${posixQuote(base.folder,)}`,
    },);
    onLine(`removed the old UTM base ${base.folder} on host ${alias}`,);
  }
  return false;
}

//endregion Helpers
