/**
 The one recipe that prepares a plain Ubuntu 24.04 for the repository's dev
 tools: a shell script made from the pins and a digest that names the result.

 The recipe is the interface other image writers share: a cloud image or a
 template runs `script` as root and stores `digest` in the image's name and
 marker. The digest changes with the pins, the packages and the script itself.

 @module
 */

import { createHash, } from 'node:crypto';

import { DEV_TOOLS_DIGEST_PLACEHOLDER, } from './dev-tools-recipe-paths.ts';
import {
  DEV_TOOLS_PACKAGES,
  devToolsPinsOf,
} from './dev-tools-recipe-pins.ts';
import { devToolsRecipeTemplateOf, } from './dev-tools-recipe-shell-lines.ts';

//region Constants

/**
 Hexadecimal characters the returned digest keeps.
 */
const DIGEST_HEX_LENGTH = 32;

//endregion Constants

//region Shapes

/**
 The prepared recipe: one POSIX shell script and the digest naming its result.

 @example
 ```ts
 const { digest, script } = await devToolsRecipeOf({ root: process.cwd() });
 ```
 */
export type DevToolsRecipe = {
  /**
   Lower-case hexadecimal digest of the pins, packages and script.
   */
  readonly digest: string;
  /**
   One POSIX shell script that prepares plain Ubuntu 24.04 when run as root.
   */
  readonly script: string;
};

//endregion Shapes

//region Recipe

/**
 Builds the dev-tools recipe from the repository's lock file and the recorded
 release pins.

 @param root - folder holding `chromapm.lock.json`

 @returns the recipe's digest and shell script, with the digest written into the
 script's marker

 @throws Error when the lock cannot be read or lacks a release the recipe needs

 @example
 ```ts
 const { digest, script } = await devToolsRecipeOf({ root: '/work/monochromatic' });
 ```
 */
export async function devToolsRecipeOf({ root, }: { readonly root: string; },): Promise<DevToolsRecipe> {
  /**
   Every release and component the recipe holds.
   */
  const pins = await devToolsPinsOf({ root, },);
  /**
   Script with the digest left as a placeholder so the digest covers every line.
   */
  const template = devToolsRecipeTemplateOf(pins,);
  /**
   Digest of the pins, the package list and the script before the digest is
   written into it.
   */
  const digest = createHash('sha256',)
    .update(JSON.stringify({
      packages: DEV_TOOLS_PACKAGES,
      pins,
    },),)
    .update('\n',)
    .update(template,)
    .digest('hex',)
    .slice(
    0,
    DIGEST_HEX_LENGTH,
    );
  return {
    digest,
    script: template.replaceAll(
      DEV_TOOLS_DIGEST_PLACEHOLDER,
      digest,
    ),
  };
}

//endregion Recipe
