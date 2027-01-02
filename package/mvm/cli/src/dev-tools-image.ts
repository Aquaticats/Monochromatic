/**
 Which image one dev-tools template bake uses: the recipe-bearing Ubuntu when a
 `chromapm.lock.json` is found, or the plain Ubuntu image with one sentence when
 none is.

 The lock folder is `MVM_DEV_TOOLS_LOCK_ROOT` when that variable names one, so a
 test or a caller can point a bake at a lock file without changing directory,
 and the nearest folder at or above the working folder holding the lock
 otherwise.

 @module
 */

import {
  NO_LOCK_ROOT,
  lockRootOf,
} from './backend/run-commit/run-commit-work-needs.ts';
import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import type { DevToolsSystem, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-systems.ts';
import { withVirtualizationTools, } from './dev-tools-virtualization.ts';
import {
  IMAGES,
  type LinuxImageSpec,
} from './registry.ts';

//region Constants

/**
 Environment variable naming the folder that holds `chromapm.lock.json` for a
 dev-tools bake, or a folder with no lock above it to force the plain image.
 */
export const DEV_TOOLS_LOCK_ROOT_ENV = 'MVM_DEV_TOOLS_LOCK_ROOT';

/**
 Environment variable naming the system a background dev-tools template bake
 prepares, `cachyos` or `ubuntu`; absent means `ubuntu`.
 */
export const DEV_TOOLS_SYSTEM_ENV = 'MVM_DEV_TOOLS_SYSTEM';

/**
 Registry name of the plain Ubuntu image, without the repository's dev tools.
 */
export const PLAIN_UBUNTU_IMAGE_NAME = 'ubuntu-plain';

/**
 The one line mvm prints when no `chromapm.lock.json` is found and it falls back
 to the plain Ubuntu template.
 */
export const NO_LOCK_PLAIN_TEMPLATE_NOTE =
  'mvm: no chromapm.lock.json was found, so the plain ubuntu template is made without the repository dev tools';

/**
 The one line mvm prints when no `chromapm.lock.json` is found for a CachyOS
 dev-tools bake and it falls back to the plain CachyOS template.
 */
export const NO_LOCK_PLAIN_CACHYOS_TEMPLATE_NOTE =
  'mvm: no chromapm.lock.json was found, so the plain cachyos template is made without the repository dev tools';

//endregion Constants

//region Choosing

/**
 The system a background bake names in its environment, Ubuntu when unset.

 @returns the dev-tools system the bake prepares

 @throws Error when the variable names no system this recipe prepares

 @example
 ```ts
 const system = devToolsSystemFromEnvironment();
 ```
 */
export function devToolsSystemFromEnvironment(): DevToolsSystem {
  /**
   System word the starting create passed, empty when unset.
   */
  const value = process.env[DEV_TOOLS_SYSTEM_ENV] ?? '';
  if (value === '')
    return 'ubuntu';
  if ((value === 'ubuntu') || (value === 'cachyos'))
    return value;
  throw new Error(`${DEV_TOOLS_SYSTEM_ENV} names no system a dev-tools bake prepares: "${value}"`,);
}

/**
 The folder holding the repository's lock file for a dev-tools bake, or the
 absent sentinel when none is found.

 @returns the lock folder or {@link NO_LOCK_ROOT}

 @example
 ```ts
 const root = await devToolsLockRoot();
 ```
 */
export async function devToolsLockRoot(): Promise<string | typeof NO_LOCK_ROOT> {
  /**
   Value of the override variable, empty when unset.
   */
  const override = process.env[DEV_TOOLS_LOCK_ROOT_ENV] ?? '';
  if (override !== '')
    return await lockRootOf({ root: override, },);
  return await lockRootOf({ root: process.cwd(), },);
}

/**
 The plain Ubuntu registry entry.

 @returns the plain image specification

 @throws Error when the registry no longer holds the plain Ubuntu entry

 @example
 ```ts
 const plain = plainUbuntuSpec();
 ```
 */
export function plainUbuntuSpec(): LinuxImageSpec {
  /**
   Registry entry looked up by its image name.
   */
  const spec = IMAGES[PLAIN_UBUNTU_IMAGE_NAME];
  if ((spec === undefined) || (spec.osFamily !== 'linux'))
    throw new Error(`the registry holds no ${PLAIN_UBUNTU_IMAGE_NAME} Linux image`,);
  return spec;
}

/**
 The system one registry image's dev-tools recipe prepares, Ubuntu when the
 image names none.

 @param spec - a registry image specification

 @returns the dev-tools system that image's recipe prepares

 @example
 ```ts
 devToolsSystemOf(IMAGES.ubuntu); // 'ubuntu'
 ```
 */
export function devToolsSystemOf(spec: {
  readonly devToolsSystem?: DevToolsSystem
},): DevToolsSystem {
  return spec.devToolsSystem ?? 'ubuntu';
}

/**
 The one line mvm prints when no `chromapm.lock.json` is found for a system's
 dev-tools bake.

 @param system - system whose plain fallback note is wanted

 @returns one line with no newline

 @example
 ```ts
 noLockPlainTemplateNoteOf('cachyos');
 ```
 */
export function noLockPlainTemplateNoteOf(system: DevToolsSystem,): string {
  return (system === 'cachyos')
    ? NO_LOCK_PLAIN_CACHYOS_TEMPLATE_NOTE
    : NO_LOCK_PLAIN_TEMPLATE_NOTE;
}

/**
 The image and recipe one dev-tools template bake uses.

 @param spec - the registry's dev-tools image

 @param system - system whose recipe the image prepares; defaults to the one
 the image names

 @returns either the plain image with its note or the recipe with its digest

 @throws Error when the lock file cannot be read

 @example
 ```ts
 const choice = await devToolsImageChoiceOf({ spec: IMAGES.ubuntu as LinuxImageSpec });
 ```
 */
export async function devToolsImageChoiceOf({
  spec,
  system = devToolsSystemOf(spec,),
}: {
  readonly spec: LinuxImageSpec;
  readonly system?: DevToolsSystem;
},): Promise<
  | {
    readonly kind: 'plain';
    readonly note: string;
    readonly spec: LinuxImageSpec;
  }
    | {
      readonly digest: string;
      readonly kind: 'dev-tools';
      readonly recipe: DevToolsRecipe;
      readonly root: string;
      readonly spec: LinuxImageSpec;
    }
  > {
  /**
   Folder holding the repository's lock file, or the absent sentinel.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT) {
    return {
      kind: 'plain',
      note: noLockPlainTemplateNoteOf(system,),
      spec: {
        ...spec,
        devTools: false,
      },
    };
  }
  /**
   The recipe the lock file names, with the virtualization tools a guest of this computer can use.
   */
  const recipe = withVirtualizationTools({
    recipe: await devToolsRecipeOf({
      root,
      system,
    },),
    system,
  },);
  return {
    digest: recipe.digest,
    kind: 'dev-tools',
    recipe,
    root,
    spec,
  };
}

/**
 Whether one registry image carries the repository's dev tools.

 @param spec - a registry image specification

 @returns whether its template is the dev-tools one

 @example
 ```ts
 isDevToolsImage(IMAGES.ubuntu); // true
 isDevToolsImage(IMAGES['ubuntu-plain']); // false
 ```
 */
export function isDevToolsImage(spec: {
  readonly osFamily: string;
  readonly devTools?: boolean
},): boolean {
  return (spec.osFamily === 'linux') && (spec.devTools === true);
}

//endregion Choosing
