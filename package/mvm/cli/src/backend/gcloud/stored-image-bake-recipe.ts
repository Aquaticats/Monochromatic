/**
 Which recipe one Google Cloud dev-tools image bake runs, and from which lock.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import { withVirtualizationTools, } from '../../dev-tools-virtualization.ts';
import { toolchainLockOnMain, } from '../../toolchain-lock-on-main.ts';
import { GCLOUD_DEFAULT_IMAGE_FAMILY, } from './config.ts';
import type { GcloudLog, } from './machine-presence.ts';
import type { GcloudProject, } from './runner.ts';
import { readGcloudStoredImagesAt, } from './stored-image-store.ts';

/**
 Builds the recipe one bake runs. The Ubuntu image is made from the lock that
 `main` holds when the bake runs, because every checkout's creates boot the
 newest stored image. The CachyOS image keeps the checkout's own lock: its
 create compares recipe digests, and would bake again for a checkout that
 differs from `main`. Both hold virtualization tools, which work on the
 machines made for a job that needs KVM.

 @param rl - logger that says which lock the recipe was read from

 @param root - repository root the bake was started in

 @param system - system the image holds

 @returns the recipe

 @throws Error when the lock cannot be read or lacks a release the recipe needs

 @example
 ```ts
 const recipe = await storedImageBakeRecipeOf({ rl, root: '/work/monochromatic', system: 'ubuntu' });
 ```
 */
export async function storedImageBakeRecipeOf({
  rl,
  root,
  system,
}: {
  readonly rl: GcloudLog;
  readonly root: string;
  readonly system: DevToolsSystem;
},): Promise<DevToolsRecipe> {
  if (system !== 'ubuntu') {
    return withVirtualizationTools({
      recipe: await devToolsRecipeOf({
        root,
        system,
      },),
      system,
    },);
  }
  /**
   The lock's text on `main`, absent when `root` has no `main` to read it from.
   */
  const fromMain = await toolchainLockOnMain({
    rl,
    root,
  },);
  rl.info((fromMain.lockText === undefined)
    ? `the dev-tools image bake could not read the lock on the branch main of ${root}, so it reads the folder's own lock file`
    : `the dev-tools image bake reads the lock the branch main holds in ${root}`,);
  return withVirtualizationTools({
    recipe: await devToolsRecipeOf({
      ...fromMain,
      root,
      system,
    },),
    system,
  },);
}

/**
 Sentinel for no fresh stored image of the bake's system carrying the recipe
 digest, when none stands or the listing cannot be read.
 */
export const NO_STORED_RECIPE_IMAGE: unique symbol = Symbol('no fresh stored Google Cloud image matches this bake recipe digest',);

/**
 Name of the newest fresh stored image of this bake's system that already
 carries a recipe digest, or the absent sentinel when none does or the listing
 cannot be read.

 @param digest - recipe digest the bake would make

 @param nowMs - current time in milliseconds since the Unix epoch

 @param project - project holding the stored images

 @param rl - logger the listing failure reports through

 @param system - system whose stored image is checked

 @returns name of the matching fresh image, or {@link NO_STORED_RECIPE_IMAGE}

 @example
 ```ts
 const name = await newestStoredImageOfRecipe({ digest, nowMs, project, rl, system: 'ubuntu' });
 ```
 */
export async function newestStoredImageOfRecipe({
  digest,
  nowMs,
  project,
  rl,
  system,
}: {
  readonly digest: string;
  readonly nowMs: number;
  readonly project: GcloudProject;
  readonly rl: GcloudLog;
  readonly system: DevToolsSystem;
},): Promise<string | typeof NO_STORED_RECIPE_IMAGE> {
  try {
    /**
     Stored images after the expired sweep.
     */
    const stored = await readGcloudStoredImagesAt({
      nowMs,
      project,
      rl,
    },);
    /**
     Newest fresh stored image of this bake's system.
     */
    const newest = stored.fresh
      .find(function isForThisSystem(image,) {
        return (system === 'cachyos')
          ? (image.guestSystem === 'cachyos-devtools')
          : ((image.guestSystem === undefined) && (image.base === GCLOUD_DEFAULT_IMAGE_FAMILY));
      },);
    return (newest?.digest === digest) ? newest.name : NO_STORED_RECIPE_IMAGE;
  }
  catch (error: unknown) {
    rl.debug(`the stored dev-tools images could not be read before baking: ${caughtValueText(error,)}`,);
    return NO_STORED_RECIPE_IMAGE;
  }
}
