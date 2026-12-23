/**
 The dev-tools layer on the finished Windows templates: a bake starts a guest on
 an overlay of the newest plain Windows template, installs the tools, shuts it
 down cleanly and publishes the standalone result as a dated template whose name
 carries the recipe digest.

 Installing Windows is never repeated for a new tool release. The plain templates
 stay reachable as `windows-plain` and `windows-desktop-plain`.

 @module
 */

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  NO_LOCK_ROOT,
  lockRootOf,
} from './backend/run-commit/run-commit-work-needs.ts';
import {
  newestFixedImageTemplate,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import type { WindowsImageSpec } from './registry.ts';
import { ensureWindowsTemplate, } from './template-windows.ts';
import { bakeWindowsDevToolsTemplate, } from './windows-dev-tools-template-bake.ts';
import {
  layerSpecOf,
  plainWindowsSpecOf,
  removeOlderWindowsDevToolsTemplates,
} from './windows-dev-tools-template-definition.ts';
import { windowsDevToolsRecipeOf, } from './windows-dev-tools-recipe.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Plain fallback

/**
 The plain Windows template of a dev-tools layer, reusing the newest one or
 baking it from the evaluation ISO when none is here.

 @param plainSpec - the plain image specification

 @returns path of the plain template

 @throws Error when the plain template must be installed and that fails
 */
async function plainWindowsTemplateOf(plainSpec: WindowsImageSpec,): Promise<string> {
  /**
   Newest plain template already in the images folder.
   */
  const existing = await newestFixedImageTemplate(plainSpec,);
  if (existing !== NO_FIXED_IMAGE_TEMPLATE)
    return existing;
  return await ensureWindowsTemplate(plainSpec,);
}

/**
 The one line a plain-template fallback logs when no lock file is found.

 @param root - folder the search started from

 @param plainTemplatePath - plain template the layer falls back to

 @returns the message

 @example
 ```ts
 windowsDevToolsPlainFallbackLine({ plainTemplatePath: '/images/template-windows.qcow2', root: '/tmp' });
 ```
 */
export function windowsDevToolsPlainFallbackLine({
  plainTemplatePath,
  root,
}: {
  readonly plainTemplatePath: string;
  readonly root: string;
},): string {
  return `no chromapm.lock.json was found at or above ${root}, so the plain Windows template ${plainTemplatePath} is used without the dev tools layer`;
}

//endregion Plain fallback

//region Public entry points

/**
 Ensures the dev-tools template for a Windows image is present, baking the layer
 on first use or when the recipe digest changed. Uses the plain template and says
 so in one line when no `chromapm.lock.json` is found.

 @param spec - the dev-tools layer image specification

 @param root - folder the lock search starts from

 @returns path of the dev-tools template, or of the plain template when no lock is found

 @throws Error when the plain template or the layer bake fails

 @example
 ```ts
 const template = await ensureWindowsDevToolsTemplate({ spec: IMAGES.windows });
 ```
 */
export async function ensureWindowsDevToolsTemplate({
  root = process.cwd(),
  spec,
}: {
  readonly root?: string;
  readonly spec: WindowsImageSpec;
},): Promise<string> {
  /**
   Logger scoped to this call so the messages carry the function name.
   */
  const rl = tagged({
    tag: ensureWindowsDevToolsTemplate.name,
    l,
  },);
  /**
   Plain image specification the layer is built over.
   */
  const plainSpec = plainWindowsSpecOf({ spec, },);
  /**
   Folder holding the lock, or the sentinel when none is found.
   */
  const lockRoot = await lockRootOf({ root, },);
  if (lockRoot === NO_LOCK_ROOT) {
    /**
     Plain template the fallback uses.
     */
    const plainPath = await plainWindowsTemplateOf(plainSpec,);
    rl.info(windowsDevToolsPlainFallbackLine({
      plainTemplatePath: plainPath,
      root,
    },),);
    return plainPath;
  }
  /**
   Newest plain template the layer starts from.
   */
  const plainPath = await plainWindowsTemplateOf(plainSpec,);
  /**
   Recipe built from the lock and the plain template.
   */
  const recipe = await windowsDevToolsRecipeOf({
    plainTemplatePath: plainPath,
    root: lockRoot,
  },);
  /**
   Existing template of this digest, absent when this digest was never baked.
   */
  const existing = await newestFixedImageTemplate(layerSpecOf({
    digest: recipe.digest,
    spec,
  },),);
  if (existing !== NO_FIXED_IMAGE_TEMPLATE) {
    rl.info(`using cached template ${existing}`,);
    return existing;
  }
  return await bakeWindowsDevToolsTemplate({
    plainTemplatePath: plainPath,
    recipe,
    rl,
    spec,
  },);
}

/**
 Renews the dev-tools template for an update: bakes a new layer only when the
 recipe digest changed, and otherwise keeps the template of this digest whole.
 Uses the plain template and says so in one line when no `chromapm.lock.json` is
 found.

 @param spec - the dev-tools layer image specification

 @param root - folder the lock search starts from

 @returns path of the kept or newly baked dev-tools template, or of the plain template when no lock is found

 @throws Error when the plain template or the layer bake fails; old templates stay whole

 @example
 ```ts
 const template = await refreshWindowsDevToolsTemplate({ spec: IMAGES.windows });
 ```
 */
export async function refreshWindowsDevToolsTemplate({
  root = process.cwd(),
  spec,
}: {
  readonly root?: string;
  readonly spec: WindowsImageSpec;
},): Promise<string> {
  /**
   Logger scoped to this call so the messages carry the function name.
   */
  const rl = tagged({
    tag: refreshWindowsDevToolsTemplate.name,
    l,
  },);
  /**
   Plain image specification the layer is built over.
   */
  const plainSpec = plainWindowsSpecOf({ spec, },);
  /**
   Folder holding the lock, or the sentinel when none is found.
   */
  const lockRoot = await lockRootOf({ root, },);
  if (lockRoot === NO_LOCK_ROOT) {
    /**
     Plain template the fallback uses.
     */
    const plainPath = await plainWindowsTemplateOf(plainSpec,);
    rl.info(windowsDevToolsPlainFallbackLine({
      plainTemplatePath: plainPath,
      root,
    },),);
    return plainPath;
  }
  /**
   Newest plain template the layer starts from.
   */
  const plainPath = await plainWindowsTemplateOf(plainSpec,);
  /**
   Recipe built from the lock and the plain template.
   */
  const recipe = await windowsDevToolsRecipeOf({
    plainTemplatePath: plainPath,
    root: lockRoot,
  },);
  /**
   Existing template of this digest, absent when this digest was never baked.
   */
  const existing = await newestFixedImageTemplate(layerSpecOf({
    digest: recipe.digest,
    spec,
  },),);
  if (existing !== NO_FIXED_IMAGE_TEMPLATE) {
    rl.info(`the Windows dev tools digest is unchanged, keeping ${existing}`,);
    await removeOlderWindowsDevToolsTemplates({
      digest: recipe.digest,
      keepPath: existing,
      spec,
    },);
    return existing;
  }
  return await bakeWindowsDevToolsTemplate({
    plainTemplatePath: plainPath,
    recipe,
    rl,
    spec,
  },);
}

//endregion Public entry points
