/**
 Making one UTM base into one folder, and baking a fresh base beside the one
 that stands in the background unit a call starts.
 */

import { createHash, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { repositoryRootFrom, } from '../../repository-root.ts';
import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import {
  withHostHold,
  writeHostNoteBeforeMachine,
} from '../hosts/index.ts';
import { utmBaseFolder, } from './config.ts';
import { UTM_BASE_BAKE_HOST_ENV, } from './utm-base-bake-start.ts';
import { buildBase, } from './utm-base-build.ts';
import {
  baseBundleOf,
  baseDisplayNameOf,
  besideBaseFolder,
  readyBasesOf,
  removeOldBases,
} from './utm-base-folders.ts';
import {
  EFI_STORE_SWIFT_SOURCE,
  QEMU_IMG_HELPER_C_SOURCE,
} from './utm-base-helper-sources.ts';
import {
  BASE_NOTE_NAME,
  settleBaseRecord,
  type UtmBaseRecord,
} from './utm-base-record.ts';
import { chooseUtmBase, } from './utm-base-freshness.ts';
import { newUtmUuid, } from './utm-bundle.ts';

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

//endregion Constants

//region One build

/**
 Builds one base into one folder after a making note for it stands.

 @param alias - SSH alias of the Mac

 @param folder - base folder to make

 @param recipe - dev-tools recipe to install

 @returns finished base record

 @throws Error when a build step fails

 @example
 ```ts
 const record = await buildBaseInto({ alias: 'm1', folder: '/Volumes/MacData/mvm/base', recipe });
 ```
 */
export async function buildBaseInto({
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
  /**
   Name UTM lists this base under.
   */
  const displayName = baseDisplayNameOf(folder,);
  return await buildBase({
    alias,
    bundle,
    displayName,
    efiSourceSha256,
    folder,
    note,
    qemuImgSourceSha256,
    recipe,
    uuid,
  },);
}

//endregion One build

//region Background bake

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
  await withHostHold({
    alias,
    fn: async function bakeUnderHold(): Promise<void> {
      /**
       Bases still standing once the hold is held.
       */
      const nowBases = await readyBasesOf({
        alias,
        root,
      },);
      /**
       Choice under the hold.
       */
      const nowChoice = chooseUtmBase({
        bases: nowBases,
        nowMs: Date.now(),
        recipeDigest: recipe.digest,
      },);
      if (nowChoice.kind === 'fresh') {
        /**
         Base that already stands.
         */
        const { base: freshBase, } = nowChoice;
        /**
         Folder of the fresh base that already stands.
         */
        const freshFolder = freshBase.folder;
        await removeOldBases({
          alias,
          bases: nowBases,
          holding: true,
          keepDigest: recipe.digest,
          keepFolder: freshFolder,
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
        const record = await buildBaseInto({
          alias,
          folder,
          recipe,
        },);
        /**
         Folder of the fresh base this bake made.
         */
        const freshFolder = record.folder;
        onLine(`baked the UTM dev-tools base ${freshFolder} for ${recipe.digest} on host ${alias}`,);
        await removeOldBases({
          alias,
          bases: [
            ...nowBases,
            record,
          ],
          holding: true,
          keepDigest: recipe.digest,
          keepFolder: freshFolder,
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

//endregion Background bake
