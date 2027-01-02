/**
 The background bake one create starts when no Windows dev-tools layer template
 stands: the hidden command that runs in the create's background unit, claims
 the per-image bake lock, and bakes only when no layer template stands any more.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { IMAGES_DIR, } from './config.ts';
import { claimDevToolsTemplateBake, } from './dev-tools-template-bake-lock.ts';
import { bakeWindowsDevToolsTemplate, } from './windows-dev-tools-template-bake.ts';
import {
  installedWindowsDevToolsTemplates,
  plainWindowsSpecOf,
  windowsDevToolsBakeUnitOf,
  windowsDevToolsImageKeyOf,
  windowsDevToolsLayerSpecOf,
} from './windows-dev-tools-template-definition.ts';
import { plainWindowsTemplateOf, } from './windows-dev-tools-plain-template.ts';
import { windowsDevToolsRecipeOf, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-recipe.ts';

/**
 Logger root for mvm after removing the package log shim.

 @example
 ```ts
 const rl = tagged({ tag: someFunction.name, l, });
 ```
 */
const l = tagged({ tag: 'mvm', },);

//region Constants

/**
 Environment variable naming the lock folder a background bake reads its recipe
 from, set by the create that started the unit.
 */
export const WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV: string = 'MVM_WINDOWS_DEV_TOOLS_BAKE_ROOT';

/**
 Environment variable naming the dev-tools layer image a background bake makes.
 */
export const WINDOWS_DEV_TOOLS_BAKE_IMAGE_ENV: string = 'MVM_WINDOWS_DEV_TOOLS_BAKE_IMAGE';

/**
 Environment variables the background bake needs, passed with `--setenv=`
 because a user unit inherits the user manager's environment, not this
 process's own.
 */
export const WINDOWS_DEV_TOOLS_PASSED_ENVIRONMENT_KEYS: readonly string[] = [
  'HOME',
  'MVM_QEMU_IMG_COMMAND',
  'MVM_VIRSH_COMMAND',
  'PATH',
  'XDG_CACHE_HOME',
  'XDG_RUNTIME_DIR',
];

//endregion Constants

//region Running the hidden bake

/**
 Runs one background Windows dev-tools layer bake from the environment the
 starting create set: claims the image's bake lock, ensures the plain template
 stands, skips when a layer template already appeared, and bakes the recipe of
 the caller's lock otherwise.

 @throws Error when the environment names no lock folder or image, or when the bake fails

 @example
 ```ts
 await runWindowsDevToolsBakeFromEnvironment();
 ```
 */
export async function runWindowsDevToolsBakeFromEnvironment(): Promise<void> {
  /**
   Logger scoped to this bake.
   */
  const rl = tagged({
    tag: runWindowsDevToolsBakeFromEnvironment.name,
    l,
  },);
  /**
   Lock folder the create passed, empty when unset.
   */
  const lockRoot = process.env[WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV] ?? '';
  if (lockRoot === '')
    throw new Error(`${WINDOWS_DEV_TOOLS_BAKE_ROOT_ENV} names no chromapm.lock.json folder for the Windows dev tools bake`,);
  /**
   Image key the create passed, empty when unset.
   */
  const imageKey = process.env[WINDOWS_DEV_TOOLS_BAKE_IMAGE_ENV] ?? '';
  if (imageKey === '')
    throw new Error(`${WINDOWS_DEV_TOOLS_BAKE_IMAGE_ENV} names no Windows dev tools layer image for the bake`,);
  /**
   Registry specification of the layer image.
   */
  const spec = windowsDevToolsLayerSpecOf(imageKey,);
  /**
   Plain image specification the layer stands on.
   */
  const plainSpec = plainWindowsSpecOf({ spec, },);
  /**
   Plain template the layer starts from, installed first when missing.
   */
  const plainPath = await plainWindowsTemplateOf(plainSpec,);
  /**
   Claim of this image's bake lock.
   */
  const claim = await claimDevToolsTemplateBake({
    directory: IMAGES_DIR,
    image: imageKey,
    nowMs: Date.now(),
  },);
  if (!claim.claimed) {
    rl.info(`another Windows dev tools template bake for ${imageKey} already runs, so this bake does nothing`,);
    return;
  }
  /**
   Bake lock held while this hidden bake runs.
   */
  await using _bakeLock = claim;
  /**
   Newest layer template that stands now, whatever digest it has.
   */
  const [newest,] = await installedWindowsDevToolsTemplates({ spec, },);
  if (newest !== undefined) {
    rl.info(`a Windows dev tools template already stands at ${newest.path}, so this bake does nothing`,);
    return;
  }
  /**
   Recipe built from the caller's lock and the plain template.
   */
  const recipe = await windowsDevToolsRecipeOf({
    plainTemplatePath: plainPath,
    root: lockRoot,
  },);
  await bakeWindowsDevToolsTemplate({
    plainTemplatePath: plainPath,
    recipe,
    rl,
    spec,
  },);
}

//endregion Running the hidden bake
