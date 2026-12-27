/**
 The base of the UTM backend: finished Ubuntu 24.04 arm64 cloud images with the
 repository's dev tools, lying on the external drive. A base older than a day
 is used while a fresh one is made beside it in its own folder and background
 unit; only a missing, damaged or other-recipe base makes a call wait. An old
 base leaves once a fresh one is ready and no machine stands on it.

 @module
 */

import { createHash, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { repositoryRootFrom, } from '../../repository-root.ts';
import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import { devToolsRecipeOf, type DevToolsRecipe, } from '../../dev-tools-recipe.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import {
  readHostNotes,
  readHostText,
  withHostHold,
  writeHostNoteBeforeMachine,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import {
  startUtmBaseBake,
  UTM_BASE_BAKE_HOST_ENV,
} from './utm-base-bake-start.ts';
import { buildBase, } from './utm-base-build.ts';
import {
  EFI_STORE_SWIFT_SOURCE,
  QEMU_IMG_HELPER_C_SOURCE,
} from './utm-base-helper-sources.ts';
import { runMacScript, } from './utm-base-host-script.ts';
import {
  BASE_NOTE_NAME,
  NO_READY_BASE,
  readReadyBaseRecord,
  settleBaseRecord,
  type UtmBaseRecord,
} from './utm-base-record.ts';
import {
  chooseUtmBase,
  utmBaseNeedsRebuild,
} from './utm-base-freshness.ts';
import { newUtmUuid, } from './utm-bundle.ts';
import {
  posixQuote,
  runUtmctl,
} from './utmctl.ts';

export type { UtmBaseRecord, } from './utm-base-record.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 How long making a base takes, in words beside a waiting line. Measured on
 2026-12-27 on m1: 243.92 s for the base part of one run.
 */
export const UTM_BASE_BUILD_ESTIMATE = 'about four minutes';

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
function baseBundleOf(folder: string,): string {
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
function baseDisplayNameOf(folder: string,): string {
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
 Every base folder that stands on the Mac, original and beside-named alike.

 @param alias - SSH alias of the Mac

 @param root - mvm's root folder on the Mac

 @returns base folder paths
 */
async function baseFoldersOf({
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
 Ready bases standing in the given folders.

 @param alias - SSH alias of the Mac

 @param folders - candidate base folders

 @returns ready base records
 */
async function readyBasesIn({
  alias,
  folders,
}: {
  readonly alias: string;
  readonly folders: readonly string[];
},): Promise<readonly UtmBaseRecord[]> {
  /**
   Records found so far.
   */
  const bases: UtmBaseRecord[] = [];
  for (const folder of folders) {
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
 All ready bases on the Mac.

 @param alias - SSH alias of the Mac

 @param root - mvm's root folder on the Mac

 @returns ready base records
 */
async function readyBasesOf({
  alias,
  root,
}: {
  readonly alias: string;
  readonly root: string;
},): Promise<readonly UtmBaseRecord[]> {
  return await readyBasesIn({
    alias,
    folders: await baseFoldersOf({ alias, root, },),
  },);
}

/**
 Whether another machine's note stands on the Mac, so no old base may leave.

 @param alias - SSH alias of the Mac

 @returns whether a machine note other than a base's stands
 */
async function machineNoteStands({ alias, }: { readonly alias: string; },): Promise<boolean> {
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
async function removeOldBases({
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
      onLine(`kept the old UTM base ${base.folder} on host ${alias}: UTM refused to delete it: ${deleted.stderr
        .trim() || deleted.stdout
          .trim() || 'no output'}`,);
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

/**
 Builds one base into one folder after nothing of an earlier try stands there.

 @param alias - SSH alias of the Mac

 @param folder - base folder to make

 @param recipe - dev-tools recipe to install

 @returns finished base record

 @throws Error when a build step fails
 */
async function buildInto({
  alias,
  folder,
  recipe,
}: {
  readonly alias: string;
  readonly folder: string;
  readonly recipe: DevToolsRecipe;
},): Promise<UtmBaseRecord> {
  /**
   Bundle path of this base.
   */
  const bundle = baseBundleOf(folder,);
  /**
   Hash of the EFI helper source.
   */
  const efiSourceSha256 = createHash('sha256',)
    .update(EFI_STORE_SWIFT_SOURCE,)
    .digest('hex',);
  /**
   Hash of the qemu-img helper source.
   */
  const qemuImgSourceSha256 = createHash('sha256',)
    .update(QEMU_IMG_HELPER_C_SOURCE,)
    .digest('hex',);
  /**
   UUID of the base bundle.
   */
  const uuid = newUtmUuid();
  /**
   Making note written before anything of the base stands on the Mac.
   */
  const note = await writeHostNoteBeforeMachine({
    alias,
    backend: 'utm',
    checkout: await repositoryRootFrom(process.cwd(),),
    folder,
    machineId: uuid,
    name: BASE_NOTE_NAME,
    os: 'macos',
  },);
  return await buildBase({
    alias,
    bundle,
    displayName: baseDisplayNameOf(folder,),
    efiSourceSha256,
    folder,
    note,
    qemuImgSourceSha256,
    recipe,
    uuid,
  },);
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
function besideBaseFolder({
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
export async function ensureUtmBase({ alias, }: { readonly alias: string; },): Promise<UtmBaseRecord> {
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
   Ready bases standing before this call.
   */
  const bases = await readyBasesOf({ alias, root, },);
  /**
   What this call may use now.
   */
  const choice = chooseUtmBase({
    bases,
    nowMs: Date.now(),
    recipeDigest: recipe.digest,
  },);
  if (choice.kind === 'fresh') {
    await removeOldBases({
      alias,
      bases,
      keepFolder: choice.base.folder,
      onLine: function say(line,) {
        rl.info(line,);
      },
    },);
    return choice.base;
  }
  if (choice.kind === 'stale') {
    /**
     Whether the beside bake started.
     */
    const started = await startUtmBaseBake({
      alias,
      rl,
    },);
    rl.info(`the UTM base ${choice.base.folder} on host ${alias} is older than a day and is used now; ${
      started
        ? `a fresh base is made beside it in the background unit mvm-utm-dev-tools-base-bake.service and takes its place when ready and no machine stands on it`
        : 'a fresh base could not be started beside it'
    }`,);
    return choice.base;
  }
  if (choice.kind === 'other-recipe') {
    rl.info(`the UTM base ${choice.base.folder} on host ${alias} was made from another recipe digest ${choice.base.recipeDigest}; this call waits for a new base for ${recipe.digest}, ${UTM_BASE_BUILD_ESTIMATE}`,);
    return await withHostHold({
      alias,
      fn: async function waitForNewRecipe(): Promise<UtmBaseRecord> {
        /**
         Bases still standing once the hold is held.
         */
        const nowBases = await readyBasesOf({ alias, root, },);
        /**
         Choice after waiting for the hold.
         */
        const nowChoice = chooseUtmBase({
          bases: nowBases,
          nowMs: Date.now(),
          recipeDigest: recipe.digest,
        },);
        if (nowChoice.kind === 'fresh') {
          await removeOldBases({
            alias,
            bases: nowBases,
            keepFolder: nowChoice.base.folder,
            onLine: function say(line,) {
              rl.info(line,);
            },
          },);
          return nowChoice.base;
        }
        /**
         Fresh base this call builds beside the standing ones.
         */
        const record = await buildInto({
          alias,
          folder: besideBaseFolder({
            digest: recipe.digest,
            root,
          },),
          recipe,
        },);
        await removeOldBases({
          alias,
          bases: [
            ...nowBases,
            record,
          ],
          keepFolder: record.folder,
          onLine: function say(line,) {
            rl.info(line,);
          },
        },);
        return record;
      },
      os: 'macos',
    },);
  }
  rl.info(`no usable UTM base stands on host ${alias} (missing or damaged); this call waits for a new base for ${recipe.digest}, ${UTM_BASE_BUILD_ESTIMATE}`,);
  return await withHostHold({
    alias,
    fn: async function makeFirstBase(): Promise<UtmBaseRecord> {
      /**
       Folder of the original base.
       */
      const folder = `${root}/base`;
      /**
       What earlier base work left on the Mac.
       */
      const settled = await settleBaseRecord({
        alias,
        bundle: baseBundleOf(folder,),
        folder,
      },);
      if (settled.kind === 'ready') {
        /**
         Record found while the hold was held.
         */
        const { record, } = settled;
        if (!utmBaseNeedsRebuild({
          baseRecipeDigest: record.recipeDigest,
          madeAt: record.madeAt,
          nowMs: Date.now(),
          recipeDigest: recipe.digest,
        },))
          return record;
      }
      /**
       Whether another base was made while this call waited for the hold.
       */
      const laterBases = await readyBasesOf({ alias, root, },);
      /**
       Fresh base that appeared while waiting.
       */
      const laterFresh = laterBases.find(function freshRecord(entry,) {
        return entry.recipeDigest === recipe.digest
          && (!utmBaseNeedsRebuild({
            baseRecipeDigest: entry.recipeDigest,
            madeAt: entry.madeAt,
            nowMs: Date.now(),
            recipeDigest: recipe.digest,
          },));
      },);
      if (laterFresh !== undefined) {
        await removeOldBases({
          alias,
          bases: laterBases,
          keepFolder: laterFresh.folder,
          onLine: function say(line,) {
            rl.info(line,);
          },
        },);
        return laterFresh;
      }
      /**
       New base made into the original folder.
       */
      const record = await buildInto({
        alias,
        folder,
        recipe,
      },);
      await removeOldBases({
        alias,
        bases: [
          ...laterBases,
          record,
        ],
        keepFolder: record.folder,
        onLine: function say(line,) {
          rl.info(line,);
        },
      },);
      return record;
    },
    os: 'macos',
  },);
}

/**
 Bakes one fresh UTM dev-tools base for the host named in the environment, in
 the background unit a create or run starts beside its machine.

 @throws Error when the lock is absent or the bake fails

 @example
 ```ts
 await bakeUtmBaseFromEnvironment();
 ```
 */
export async function bakeUtmBaseFromEnvironment(): Promise<void> {
  /**
   Host alias the starting command named, when any.
   */
  const alias = (process.env[UTM_BASE_BAKE_HOST_ENV] ?? '').trim();
  if (alias === '')
    throw new Error(`${UTM_BASE_BAKE_HOST_ENV} names no Mac host for the UTM base bake`,);
  await bakeUtmBase({
    alias,
    onLine: function say(line,) {
      tagged({
        l,
        tag: bakeUtmBase.name,
      },)
        .info(line,);
    },
  },);
}

/**
 Bakes one fresh UTM dev-tools base beside any standing one, unless a fresh base
 of the lock's recipe already stands; old bases leave when no machine stands.

 @param alias - SSH alias of the Mac

 @param onLine - sink for one progress line

 @throws Error when the lock is absent or the build fails

 @example
 ```ts
 await bakeUtmBase({ alias: 'm1', onLine: function say(line) { console.log(line); } });
 ```
 */
export async function bakeUtmBase({
  alias,
  onLine,
}: {
  readonly alias: string;
  readonly onLine: (line: string,) => void;
},): Promise<void> {
  /**
   Root folder mvm keeps its files in on the Mac.
   */
  const root = utmBaseFolder();
  /**
   Folder holding the repository's lock, or the absent sentinel.
   */
  const lockRoot = await devToolsLockRoot();
  if (lockRoot === NO_LOCK_ROOT)
    throw new Error('the UTM base carries the repository dev tools and needs a chromapm.lock.json; none was found at or above the working folder',);
  /**
   Dev-tools recipe this bake installs.
   */
  const recipe = await devToolsRecipeOf({
    architecture: 'arm64',
    root: lockRoot,
    system: 'ubuntu',
  },);
  /**
   Bases standing before the hold.
   */
  const bases = await readyBasesOf({ alias, root, },);
  /**
   Choice before the hold.
   */
  const choice = chooseUtmBase({
    bases,
    nowMs: Date.now(),
    recipeDigest: recipe.digest,
  },);
  if (choice.kind === 'fresh') {
    onLine(`a fresh UTM base ${choice.base.folder} for ${recipe.digest} already stands on host ${alias}, so no bake runs`,);
    return;
  }
  await withHostHold({
    alias,
    fn: async function bakeUnderHold(): Promise<void> {
      /**
       Bases still standing once the hold is held.
       */
      const nowBases = await readyBasesOf({ alias, root, },);
      /**
       Choice under the hold.
       */
      const nowChoice = chooseUtmBase({
        bases: nowBases,
        nowMs: Date.now(),
        recipeDigest: recipe.digest,
      },);
      if (nowChoice.kind === 'fresh') {
        await removeOldBases({
          alias,
          bases: nowBases,
          keepFolder: nowChoice.base.folder,
          onLine,
        },);
        return;
      }
      /**
       Folder this bake writes: the original folder when no base stands, a
       name of its own beside the standing bases otherwise.
       */
      const folder = (nowChoice.kind === 'missing')
        ? `${root}/base`
        : besideBaseFolder({
          digest: recipe.digest,
          root,
        },);
      if (nowChoice.kind === 'missing') {
        await settleBaseRecord({
          alias,
          bundle: baseBundleOf(folder,),
          folder,
        },);
      }
      onLine(`baking a UTM dev-tools base for ${recipe.digest} into ${folder} on host ${alias}, ${UTM_BASE_BUILD_ESTIMATE}`,);
      try {
        /**
         Fresh base this bake made.
         */
        const record = await buildInto({
          alias,
          folder,
          recipe,
        },);
        onLine(`baked the UTM dev-tools base ${record.folder} for ${recipe.digest} on host ${alias}`,);
        await removeOldBases({
          alias,
          bases: [
            ...nowBases,
            record,
          ],
          keepFolder: record.folder,
          onLine,
        },);
      }
      catch (error: unknown) {
        onLine(`baking the UTM dev-tools base on host ${alias} failed: ${caughtValueText(error,)}`,);
        throw error;
      }
    },
    os: 'macos',
  },);
}

//endregion The base
