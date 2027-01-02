/**
 The provider-neutral rule choosing which stored dev-tools image a cloud
 backend's create or run boots: the newest fresh image of this checkout's recipe
 when one stands, else the newest fresh image of any recipe, with a bake started
 when the chosen image was made from another recipe or none stands at all.

 The digest each backend passes is the one its bake writes, additions included,
 so a bake's own image is recognized by the next create. A checkout without a
 recipe lock has no digest to compare, so it boots the newest fresh image and
 starts no bake.

 @module
 */

import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import { withVirtualizationTools, } from '../../dev-tools-virtualization.ts';
import { toolchainLockOnMain, } from '../../toolchain-lock-on-main.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import type { StoredCloudImage, } from './stored-image-lifetime.ts';

//region Constants

/**
 Sentinel returned when no repository recipe lock was found, so the absence travels
 as a domain value instead of a nullish union.
 */
export const NO_RECIPE_DIGEST: unique symbol = Symbol('no recipe digest because no chromapm.lock.json was found',);

//endregion Constants

//region Shapes

/**
 Which stored image a create or run boots, whether it came from this checkout's
 recipe, and whether a bake starts beside it.

 @example
 ```ts
 const choice = storedImageChoiceOf({ digest: '0123456789abcdef0123456789abcdef', images });
 ```
 */
export type StoredImageRecipeChoice<TImage extends { readonly digest: string } = StoredCloudImage> = {
  /**
   Fresh image chosen: the newest of this recipe when one stands, else the
   newest fresh image of any recipe, absent when none is fresh.
   */
  readonly chosen?: TImage;
  /**
   Whether the chosen image carries this checkout's recipe digest.
   */
  readonly sameRecipe: boolean;
  /**
   Whether a bake starts beside the create or run.
   */
  readonly startBake: boolean;
};

//endregion Shapes

//region Choice

/**
 Chooses the image one create or run boots: the newest image of this checkout's
 recipe when one stands, else the newest image of any recipe among those fresh.
 A bake starts when a digest is known and the chosen image carries another
 recipe, or when no fresh image stands and a digest is known.

 @param digest - digest of this checkout's recipe, absent when no lock was found

 @param images - fresh images, newest first, already filtered to the backend's
 own dev-tools family

 @returns the image chosen, whether it is this recipe's, and whether a bake starts

 @example
 ```ts
 const choice = storedImageChoiceOf({ digest, images: fresh });
 ```
 */
export function storedImageChoiceOf<const TImage extends { readonly digest: string }>({
  digest,
  images,
}: {
  readonly digest?: string;
  readonly images: readonly TImage[];
},): StoredImageRecipeChoice<TImage> {
  /**
   Digest to compare against, empty when the checkout has no recipe lock.
   */
  const wanted = digest ?? '';
  /**
   Newest image of this recipe, when one stands.
   */
  const sameRecipeImage = (wanted === '')
    ? undefined
    : images.find(function sameRecipe(image,) {
      return image.digest === wanted;
    },);
  /**
   Image chosen: this recipe's newest, else the newest of any.
   */
  const chosen = sameRecipeImage ?? images[0];
  if (chosen === undefined) {
    return {
      sameRecipe: false,
      startBake: wanted !== '',
    };
  }
  /**
   Whether the chosen image carries this checkout's recipe digest.
   */
  const sameRecipe = (wanted !== '') && (chosen.digest === wanted);
  return {
    chosen,
    sameRecipe,
    startBake: (wanted !== '') && (!sameRecipe),
  };
}

//endregion Choice

//region Digest

/**
 Reads the digest of the recipe one dev-tools bake of this checkout writes.

 The lock is the nearest `chromapm.lock.json` at or above the working folder, or
 the folder `MVM_DEV_TOOLS_LOCK_ROOT` names. A backend whose bake reads the lock
 on the branch `main` passes `lockOnMain`, and one whose bake installs the
 virtualization tools passes `addVirtualizationTools`, so the digest compared is
 the one the bake writes.

 @param addVirtualizationTools - whether the backend's bake adds the virtualization tools

 @param lockOnMain - whether the backend's bake reads the lock on the branch `main` first

 @param rl - logger told why Git could not be asked for the lock on `main`

 @param system - system whose recipe the digest names

 @returns the recipe digest, or {@link NO_RECIPE_DIGEST} when no lock was found

 @throws Error when the lock cannot be read or lacks a release the recipe needs

 @example
 ```ts
 const digest = await storedImageRecipeDigestOf({ addVirtualizationTools: true, lockOnMain: true, rl, system: 'ubuntu' });
 ```
 */
export async function storedImageRecipeDigestOf({
  addVirtualizationTools = false,
  lockOnMain = false,
  rl,
  system = 'ubuntu',
}: {
  readonly addVirtualizationTools?: boolean;
  readonly lockOnMain?: boolean;
  readonly rl: { readonly info: (message: string,) => void; };
  readonly system?: DevToolsSystem;
},): Promise<string | typeof NO_RECIPE_DIGEST> {
  /**
   Folder holding the lock, or the absent sentinel when none was found.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT)
    return NO_RECIPE_DIGEST;
  /**
   Lock text the branch `main` holds, when this bake reads it and one stands.
   */
  const fromMain = (lockOnMain)
    ? await toolchainLockOnMain({
      rl,
      root,
    },)
    : {};
  /**
   Recipe this checkout makes, before the backend's own additions.
   */
  const shared = await devToolsRecipeOf({
    ...fromMain,
    root,
    system,
  },);
  /**
   Recipe the backend's bake writes, additions included.
   */
  const recipe: DevToolsRecipe = (addVirtualizationTools)
    ? withVirtualizationTools({
      recipe: shared,
      system,
    },)
    : shared;
  return recipe.digest;
}

//endregion Digest
