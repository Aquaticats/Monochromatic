/**
 Baking one local dev-tools template now, in the background unit a create
 starts when no template stands. It never removes an older template and does
 nothing when a dev-tools template already stands, so two creates cannot bake
 in turns over each other's template.
 */

import { basename, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  devToolsImageChoiceOf,
  devToolsLockRoot,
  isDevToolsImage,
} from './dev-tools-image.ts';
import {
  newestFixedImageTemplate,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import type { LinuxImageSpec, } from './registry.ts';
import { IMAGES, } from './registry.ts';
import { ensureLinuxTemplate, } from './template-linux.ts';
import { NO_LOCK_ROOT, } from './backend/run-commit/run-commit-work-needs.ts';

//region Constants

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//endregion Constants

//region Baking

/**
 The registry's dev-tools Ubuntu image specification.

 @returns the Ubuntu specification carrying the dev tools flag

 @throws Error when the registry no longer holds the dev-tools Ubuntu image

 @example
 ```ts
 const spec = devToolsUbuntuSpecification();
 ```
 */
export function devToolsUbuntuSpecification(): LinuxImageSpec {
  /**
   Registry entry for the default Ubuntu image.
   */
  const spec = IMAGES.ubuntu;
  if ((spec === undefined) || (spec.osFamily !== 'linux') || !isDevToolsImage(spec,))
    throw new Error('the registry holds no dev-tools ubuntu entry any more',);
  return spec;
}

/**
 Bakes the dev-tools template for the lock this process reads, unless one
 already stands.

 A create starts this in a transient user unit when it found no template; the
 daily update bakes the new digest itself. No older template is removed here:
 only `mvm update` does that, after the new template is whole.

 @returns nothing

 @throws Error when the lock cannot be read, a new template already stands, or the bake fails

 @example
 ```ts
 await bakeDevToolsTemplate();
 ```
 */
export async function bakeDevToolsTemplate(): Promise<void> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({ tag: bakeDevToolsTemplate.name, l, },);
  /**
   Folder holding the lock this bake reads, or the sentinel when none is found.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT) {
    rl.info('no chromapm.lock.json was found, so no dev-tools template is baked',);
    return;
  }
  /**
   The Ubuntu specification with the dev tools.
   */
  const spec = devToolsUbuntuSpecification();
  /**
   Newest dev-tools template already here, whatever digest it carries.
   */
  const newest = await newestFixedImageTemplate(spec,);
  if (newest !== NO_FIXED_IMAGE_TEMPLATE) {
    rl.info(`a dev-tools template already stands at ${newest}, so no bake runs for ${basename(newest,)}`,);
    return;
  }
  /**
   Recipe and spec this bake installs.
   */
  const choice = await devToolsImageChoiceOf({ spec, },);
  if (choice.kind === 'plain') {
    rl.info(choice.note,);
    return;
  }
  /**
   New dev-tools template path.
   */
  const templatePath = await ensureLinuxTemplate(spec,);
  rl.info(`baked the dev-tools template ${templatePath} for digest ${choice.recipe.digest}`,);
}

//endregion Baking
