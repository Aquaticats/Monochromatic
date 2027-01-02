/**
 Which recipe one Google Cloud dev-tools image bake runs, and from which lock.

 @module
 */

import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import { withVirtualizationTools, } from '../../dev-tools-virtualization.ts';
import { toolchainLockOnMain, } from '../../toolchain-lock-on-main.ts';
import type { GcloudLog, } from './machine-presence.ts';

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
