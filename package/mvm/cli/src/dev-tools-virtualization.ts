/**
 The dev-tools recipe with virtualization tools added, for images whose machines
 can have `/dev/kvm`: Google Cloud's stored images and this computer's libvirt
 templates. Beam's templates and every container image go without, because no
 machine or container made from them has the device.

 The tools are an addition in front of the shared recipe and no part of it. The
 marker inside an image names the shared recipe, and `run-commit` builds all of
 its tools anew where the marker differs, so the marker stays the same in every
 image. The image's own name carries the digest of both.

 @module
 */

import { createHash, } from 'node:crypto';

import type { DevToolsRecipe, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import {
  virtualizationInstallLinesOf,
  type DevToolsSystem,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';

//region Recipe

/**
 Adds the virtualization tools to a recipe.

 @param recipe - shared dev-tools recipe of the same system

 @param system - system the recipe prepares

 @returns a recipe that installs the tools first, so that the shared recipe
 cleans the package manager's caches after both

 @example
 ```ts
 const recipe = withVirtualizationTools({ recipe: await devToolsRecipeOf({ root }), system: 'ubuntu' });
 ```
 */
export function withVirtualizationTools({
  recipe,
  system,
}: {
  readonly recipe: DevToolsRecipe;
  readonly system: DevToolsSystem;
},): DevToolsRecipe {
  /**
   Script that installs the tools, then runs the shared recipe.
   */
  const script = [
    '#!/bin/sh',
    'set -eu',
    'export DEBIAN_FRONTEND=noninteractive',
    'export LC_ALL=C',
    ...virtualizationInstallLinesOf(system,),
    recipe.script,
  ].join('\n',);
  return {
    digest: createHash('sha256',)
      .update(script,)
      .digest('hex',)
      .slice(
      0,
      recipe.digest
        .length,
      ),
    script,
  };
}

//endregion Recipe
