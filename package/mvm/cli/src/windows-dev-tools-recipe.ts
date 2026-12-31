/**
 The one recipe that prepares a finished Windows template with the repository's
 dev tools: a PowerShell script made from the pins and a digest that names the
 result.

 The digest changes with the pins, the script and the plain template the layer
 stands on. A Windows guest runs `script`, and a template baked from it is named
 with `digest`; a second bake for the same digest is recognised by its name.

 @module
 */

import { createHash, } from 'node:crypto';
import { stat, } from 'node:fs/promises';
import { basename, } from 'node:path';

import {
  type WindowsDevToolsPins,
  windowsDevToolsPinsOf,
} from './windows-dev-tools-pins.ts';
import {
  WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,
  windowsDevToolsScriptTemplateWithExtraLinesOf,
} from './windows-dev-tools-recipe-lines.ts';

//region Constants

/**
 Hexadecimal characters the returned digest keeps.
 */
const DIGEST_HEX_LENGTH = 32;

/**
 Version word of the recipe's script body, raised when its shape changes in a
 way the source hash would not show by itself.
 */
const WINDOWS_DEV_TOOLS_RECIPE_VERSION = 1;

//endregion Constants

//region Shapes

/**
 The prepared Windows recipe: one PowerShell script and the digest naming its
 result.

 @example
 ```ts
 const { digest, script } = await windowsDevToolsRecipeOf({ plainTemplatePath, root: process.cwd() });
 ```
 */
export type WindowsDevToolsRecipe = {
  /**
   Pins, base template name and size the digest covers.
   */
  readonly base: WindowsDevToolsRecipeBase;
  /**
   Lower-case hexadecimal digest of the pins, the base template and the script.
   */
  readonly digest: string;
  /**
   Pins the script was built from, in the order the marker lists them.
   */
  readonly pins: WindowsDevToolsPins;
  /**
   One PowerShell script that prepares the finished Windows template when run
   as Administrator inside the guest.
   */
  readonly script: string;
};

/**
 What the digest names of the plain Windows base the layer stands on: its file
 name and its size in bytes, so two bases of one name and different bytes get
 different digests.
 */
export type WindowsDevToolsRecipeBase = {
  /**
   File name of the plain base, without any folder.
   */
  readonly name: string;
  /**
   Length of the plain base in bytes.
   */
  readonly size: number;
};

//endregion Shapes

//region Recipe

/**
 Builds the Windows dev-tools recipe from the repository's lock file, the
 recorded Windows releases and the plain template it stands on.

 @param base - file name and byte length of the plain template the layer stands on

 @param extraLines - lines inserted after the Git step, none by default

 @param root - folder holding `chromapm.lock.json`

 @returns the recipe's digest, pins and PowerShell script, with the digest
 written into the script's marker

 @throws Error when the lock cannot be read or lacks a release the recipe needs

 @example
 ```ts
 const { digest, script } = await windowsDevToolsRecipeFor({
   base: { name: 'template-windows.qcow2', size: 4096 },
   root: '/work/monochromatic',
 });
 ```
 */
export async function windowsDevToolsRecipeFor({
  base,
  extraLines = [],
  root,
}: {
  readonly base: WindowsDevToolsRecipeBase;
  readonly extraLines?: readonly string[];
  readonly root: string;
},): Promise<WindowsDevToolsRecipe> {
  /**
   Every release and component the recipe holds.
   */
  const pins = await windowsDevToolsPinsOf({ root, },);
  /**
   Script with the digest left as a placeholder so the digest covers every line.
   */
  const template = windowsDevToolsScriptTemplateWithExtraLinesOf({
    extraLines,
    pins,
  },);
  /**
   Digest of the pins, the base template and the script before the digest is
   written into it.
   */
  const digest = createHash('sha256',)
    .update(JSON.stringify({
      base: {
        name: base.name,
        size: base.size,
      },
      pins,
      recipeVersion: WINDOWS_DEV_TOOLS_RECIPE_VERSION,
    },),)
    .update('\n',)
    .update(template,)
    .digest('hex',)
    .slice(
    0,
    DIGEST_HEX_LENGTH,
    );
  return {
    base,
    digest,
    pins,
    script: template.replaceAll(
      WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,
      digest,
    ),
  };
}

/**
 Builds the Windows dev-tools recipe from the repository's lock file, the
 recorded Windows releases and the plain template it stands on.

 @param plainTemplatePath - newest plain Windows template the layer starts from

 @param root - folder holding `chromapm.lock.json`

 @returns the recipe's digest, base, pins and PowerShell script, with the digest
 written into the script's marker

 @throws Error when the lock cannot be read or lacks a release the recipe needs

 @example
 ```ts
 const { digest, script } = await windowsDevToolsRecipeOf({
   plainTemplatePath: '/cache/mvm/images/template-windows.qcow2',
   root: '/work/monochromatic',
 });
 ```
 */
export async function windowsDevToolsRecipeOf({
  plainTemplatePath,
  root,
}: {
  readonly plainTemplatePath: string;
  readonly root: string;
},): Promise<WindowsDevToolsRecipe> {
  /**
   Metadata of the plain template the layer's overlay starts from.
   */
  const base = await stat(plainTemplatePath,);
  return await windowsDevToolsRecipeFor({
    base: {
      name: basename(plainTemplatePath,),
      size: base.size,
    },
    root,
  },);
}

//endregion Recipe
