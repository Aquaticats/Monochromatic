/**
 The base of the UTM backend: finished Ubuntu 26.04 arm64 cloud images with the
 repository's dev tools, lying on the external drive. A base older than a day
 is used while a fresh one is made beside it in its own folder and background
 unit; only a missing, damaged or other-recipe base makes a call wait. An old
 base leaves once a fresh one is ready and no machine stands on it.

 @module
 */

import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import { devToolsRecipeOf, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import {
  HOST_HOLD_WAIT_ENV,
  holdWaitMs,
  readHostNotes,
  withHostHold,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import { startUtmBaseBake, } from './utm-base-bake-start.ts';
import { buildBaseInto, } from './utm-base-bake.ts';
import {
  baseBundleOf,
  besideBaseFolder,
  readyBasesOf,
  removeOldBases,
} from './utm-base-folders.ts';
import { runMacScript, } from './utm-base-host-script.ts';
import {
  BASE_NOTE_NAME,
  settleBaseRecord,
  type UtmBaseRecord,
} from './utm-base-record.ts';
import {
  chooseUtmBase,
  utmBaseNeedsRebuild,
} from './utm-base-freshness.ts';

export { UTM_BASE_BUILD_ESTIMATE, } from './utm-base-bake.ts';
export type { UtmBaseRecord, } from './utm-base-record.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Estimated time a needed base build takes, in words beside a waiting line.
 */
const ESTIMATE_MINUTES = 'about four minutes';

/**
 Longest a call waits for the Mac's hold while a base bake holds it.
 */
const BASE_BAKE_HOLD_WAIT_MINUTES = 4;

/**
 Longest a call waits for the Mac's hold while a base bake holds it, in
 milliseconds: four minutes, the time making a base takes.
 */
const BASE_BAKE_HOLD_WAIT_MS: number = BASE_BAKE_HOLD_WAIT_MINUTES * MS_PER_MINUTE;

//endregion Constants

//region Helpers

/**
 One line-sink tied to a logger.

 @param rl - logger the line goes to

 @returns sink writing each line at info level
 */
function infoSink(rl: {
  readonly info: (message: string,) => void;
}): (line: string,) => void {
  return function say(line,) {
    rl.info(line,);
  };
}

/**
 Whether a base build note stands on the Mac, so a killed build's remains are
 settled before any base is used.

 @param alias - SSH alias of the Mac

 @returns whether a base note stands
 */
async function baseNoteStands({ alias, }: { readonly alias: string; },): Promise<boolean> {
  /**
   Notes standing on the Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  return notes.some(function baseNote(note,) {
    return note.name === BASE_NOTE_NAME;
  },);
}

/**
 Longest this call waits for the Mac's hold while a base bake holds it: four
 minutes unless the environment names another bound.

 @returns milliseconds
 */
function baseBakeHoldWaitMs(): number {
  /**
   Value the environment names, empty text when unset.
   */
  const value = process.env[HOST_HOLD_WAIT_ENV] ?? '';
  return value === '' ? BASE_BAKE_HOLD_WAIT_MS : holdWaitMs();
}

//endregion Helpers

//region The base

/**
 Makes sure a usable base stands on the Mac and answers it, making one only
 when missing, damaged or of another recipe; a base only too old is used while
 a fresh one is made beside it in the background.

 @param alias - SSH alias of the Mac

 @returns the base record this call uses

 @throws Error when `/Volumes/MacData` is not there or a step of a waited-for build fails

 @example
 ```ts
 const base = await ensureUtmBase({ alias: 'm1' });
 ```
 */
export async function ensureUtmBase({
  alias,
  holding = false,
}: {
  readonly alias: string;
  readonly holding?: boolean;
},): Promise<UtmBaseRecord> {
  /**
   Root folder mvm keeps its files in on the Mac.
   */
  const root = utmBaseFolder();
  /**
   Whether the external drive stands there.
   */
  const driveThere = (await runMacScript({
    alias,
    script: 'if [ -d /Volumes/MacData ]; then printf YES; else printf NO; fi',
  },)).trim()
    === 'YES';
  if (!driveThere) {
    throw new Error(`the external drive /Volumes/MacData is not there on host ${alias}; nothing is made on the internal disk`,);
  }
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    l,
    tag: ensureUtmBase.name,
  },);
  /**
   Sink the progress lines go to.
   */
  const say = infoSink(rl,);
  /**
   Folder holding the repository's lock, or the absent sentinel.
   */
  const lockRoot = await devToolsLockRoot();
  if (lockRoot === NO_LOCK_ROOT) {
    throw new Error('the utm base carries the repository dev tools in one folder and needs a chromapm.lock.json; none was found at or above the working folder',);
  }
  /**
   Dev-tools recipe this base holds, for the Arm guest.
   */
  const recipe = await devToolsRecipeOf({
    architecture: 'arm64',
    root: lockRoot,
    system: 'ubuntu',
  },);
  /**
   Whether a base bake note already stands so this call waits for that bake.
   */
  const bakeNoteStands = await baseNoteStands({ alias, },);
  if (!bakeNoteStands) {
    /**
     Ready bases standing before this call.
     */
    const bases = await readyBasesOf({
      alias,
      root,
    },);
    /**
     What this call may use now.
     */
    const choice = chooseUtmBase({
      bases,
      nowMs: Date.now(),
      recipeDigest: recipe.digest,
    },);
    if (choice.kind === 'fresh') {
      /**
       Chosen fresh base.
       */
      const { base: freshChoice, } = choice;
      /**
       Folder of the fresh base this call uses.
       */
      const freshFolder = freshChoice.folder;
      if (!holding) {
        await removeOldBases({
          alias,
          bases,
          keepDigest: recipe.digest,
          keepFolder: freshFolder,
          onLine: say,
        },);
      }
      return choice.base;
    }
    if (choice.kind === 'stale') {
      /**
       Whether the beside bake started.
       */
      const started = holding
        ? false
        : await startUtmBaseBake({
          alias,
          rl,
        },);
      /**
       Chosen old base.
       */
      const { base: oldChoice, } = choice;
      /**
       Folder of the old base this call uses.
       */
      const oldFolder = oldChoice.folder;
      rl.info(`the UTM base ${oldFolder} on host ${alias} is older than a day and is used now; ${
        started
          ? 'a fresh base is made beside it in the background unit mvm-utm-dev-tools-base-bake.service and takes its place when ready and no machine stands on it'
          : 'a fresh base could not be started beside it'
      }`,);
      return choice.base;
    }
    if (choice.kind === 'other-recipe') {
      /**
       Folder of the old-recipe base that stands.
       */
      /**
       Chosen old base.
       */
      const { base: oldChoice, } = choice;
      /**
       Folder of the old base this call uses.
       */
      const oldFolder = oldChoice.folder;
      /**
       Recipe digest of the old-recipe base that stands.
       */
      const oldDigest = oldChoice.recipeDigest;
      rl.info(`the UTM base ${oldFolder} on host ${alias} was made from another recipe digest ${oldDigest}; this call waits for a new base for ${recipe.digest}, ${ESTIMATE_MINUTES}`,);
    }
    else {
      rl.info(`no usable UTM base stands on host ${alias} (missing or damaged); this call waits for a new base for ${recipe.digest}, ${ESTIMATE_MINUTES}`,);
    }
  }
  else if (!holding) {
    rl.info(`waiting for the Mac's hold for up to four minutes: a base bake holds it, and ${ESTIMATE_MINUTES} to make a base on host ${alias}`,);
  }
  /**
   Works on the base while the Mac's hold is held.

   @returns the base this call uses
   */
  async function holdWork(): Promise<UtmBaseRecord> {
    /**
     Folder of the original base.
     */
    const folder = `${root}/base`;
    /**
     What earlier base work left in the original folder.
     */
    const settled = await settleBaseRecord({
      alias,
      bundle: baseBundleOf(folder,),
      folder,
    },);
    if (settled.kind === 'ready') {
      /**
       Record found in the original folder.
       */
      const settledRecord = settled.record;
      if (!utmBaseNeedsRebuild({
        baseRecipeDigest: settledRecord.recipeDigest,
        madeAt: settledRecord.madeAt,
        nowMs: Date.now(),
        recipeDigest: recipe.digest,
      },)) {
        return settledRecord;
      }
    }
    /**
     Bases standing once the hold is held.
     */
    const laterBases = await readyBasesOf({
      alias,
      root,
    },);
    /**
     Fresh base of this recipe that may have appeared while waiting.
     */
    const laterFresh = laterBases.find(function freshRecord(entry,) {
      return (entry.recipeDigest === recipe.digest)
        && (!utmBaseNeedsRebuild({
          baseRecipeDigest: entry.recipeDigest,
          madeAt: entry.madeAt,
          nowMs: Date.now(),
          recipeDigest: recipe.digest,
        },));
    },);
    if (laterFresh !== undefined) {
      return laterFresh;
    }
    /**
     Whether a base already stands that the new one must sit beside.
     */
    const standsBeside = (settled.kind === 'ready') || (laterBases.length > 0);
    /**
     Folder the new base goes into.
     */
    const targetFolder = standsBeside
      ? besideBaseFolder({
        digest: recipe.digest,
        root,
      },)
      : folder;
    /**
     New base this call makes.
     */
    const record = await buildBaseInto({
      alias,
      folder: targetFolder,
      recipe,
    },);
    return record;
  }
  /**
   Base this call uses.
   */
  const answer = holding
    ? await holdWork()
    : await withHostHold({
      alias,
      fn: holdWork,
      os: 'macos',
      ...(bakeNoteStands ? { waitMs: baseBakeHoldWaitMs(), } : {}),
    },);
  if (!holding) {
    /**
     Bases standing once the base is chosen.
     */
    const finalBases = await readyBasesOf({
      alias,
      root,
    },);
    await removeOldBases({
      alias,
      bases: finalBases,
      keepDigest: recipe.digest,
      keepFolder: answer.folder,
      onLine: say,
    },);
  }
  return answer;
}

//endregion The base
