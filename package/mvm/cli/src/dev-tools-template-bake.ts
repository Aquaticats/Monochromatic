/**
 Baking one local dev-tools template now, in the background unit a create
 starts when no template stands. It never removes an older template and does
 nothing when a dev-tools template already stands, so two creates cannot bake
 in turns over each other's template.
 */

import { basename, } from 'node:path';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  cachyosDevToolsImageForHost,
} from './cachyos-server-edition.ts';
import {
  DEV_TOOLS_SYSTEM_ENV,
  devToolsImageChoiceOf,
  devToolsLockRoot,
} from './dev-tools-image.ts';
import type { DevToolsSystem, } from './dev-tools-recipe-systems.ts';
import {
  newestFixedImageTemplate,
  NO_FIXED_IMAGE_TEMPLATE,
} from './fixed-image-templates.ts';
import {
  IMAGES,
  type LinuxImageSpec,
} from './registry.ts';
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
  if ((spec === undefined) || (spec.osFamily !== 'linux')
    || (spec.devTools !== true))
    throw new Error('the registry holds no dev-tools ubuntu entry any more',);
  return spec;
}

/**
 The registry's dev-tools image specification for one system, choosing the
 CachyOS level this host runs.

 @param system - system whose dev-tools spec is wanted

 @returns the registry dev-tools specification for that system

 @throws Error when the registry holds no such dev-tools image

 @example
 ```ts
 const spec = await devToolsSpecificationOf({ system: 'cachyos' });
 ```
 */
export async function devToolsSpecificationOf({
  system,
}: {
  readonly system: DevToolsSystem;
},): Promise<LinuxImageSpec> {
  if (system === 'cachyos') {
    /**
     Level and CachyOS dev-tools spec this host's loader report picks.
     */
    const choice = await cachyosDevToolsImageForHost();
    return choice.spec;
  }
  return devToolsUbuntuSpecification();
}

/**
 The system a background bake names in its environment, Ubuntu when unset.

 @returns the dev-tools system the bake prepares

 @throws Error when the variable names no system this recipe prepares
 */
function devToolsSystemFromEnvironment(): DevToolsSystem {
  /**
   System word the starting create passed, empty when unset.
   */
  const value = process.env[DEV_TOOLS_SYSTEM_ENV] ?? '';
  if (value === '')
    return 'ubuntu';
  if ((value === 'ubuntu') || (value === 'cachyos'))
    return value;
  throw new Error(`${DEV_TOOLS_SYSTEM_ENV} names no system the dev-tools template bake prepares: "${value}"`,);
}

/**
 Bakes the dev-tools template for the lock this process reads, unless one
 already stands.

 A create starts this in a transient user unit when it found no template; the
 daily update bakes the new digest itself. No older template is removed here:
 only `mvm update` does that, after the new template is whole.

 @param system - system the recipe prepares; defaults to the one the starting
 create named in {@link DEV_TOOLS_SYSTEM_ENV}, Ubuntu when unset

 @throws Error when the lock cannot be read or the bake fails

 @example
 ```ts
 await bakeDevToolsTemplate();
 await bakeDevToolsTemplate({ system: 'cachyos' });
 ```
 */
export async function bakeDevToolsTemplate({
  system = devToolsSystemFromEnvironment(),
}: {
  readonly system?: DevToolsSystem;
} = {},): Promise<void> {
  /**
   Logger scoped to this call.
   */
  const rl = tagged({
    tag: bakeDevToolsTemplate.name,
    l,
  },);
  /**
   Folder holding the lock this bake reads, or the sentinel when none is found.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT) {
    rl.info('no chromapm.lock.json was found, so no dev-tools template is baked',);
    return;
  }
  /**
   The system's dev-tools specification.
   */
  const spec = await devToolsSpecificationOf({ system, },);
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
  const choice = await devToolsImageChoiceOf({
    spec,
    system,
  },);
  if (choice.kind === 'plain') {
    rl.info(choice.note,);
    return;
  }
  /**
   New dev-tools template path.
   */
  const templatePath = await ensureLinuxTemplate(spec,);
  rl.info(`baked the dev-tools template ${templatePath} for digest ${choice.recipe
    .digest}`,);
}

//endregion Baking
