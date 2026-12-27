/**
 The Windows dev-tools recipe on a Hyper-V host: the shared Windows dev-tools
 layer recipe of `windows-dev-tools*.ts`, keyed by the plain Windows base's file
 name and length, and the one line a create prints when it uses a standing base
 while a bake runs beside it.
 */

import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import {
  windowsDevToolsRecipeFor,
  type WindowsDevToolsRecipe,
} from '../../windows-dev-tools-recipe.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';
import { HYPER_V_WINDOWS_BASE_BAKE_UNIT, } from './windows-base-dev-tools-start.ts';

//region Shapes

/**
 Plain Windows base a dev-tools layer stands on: its file name and byte length.
 */
export type WindowsBaseDevToolsPlain = {
  /**
   File name of the plain base, without any folder.
   */
  readonly fileName: string;
  /**
   Length of the plain base disk in bytes.
   */
  readonly size: number;
};

//endregion Shapes

//region Recipe

/**
 The Windows dev-tools recipe for one plain Windows base, or the sentinel when
 no `chromapm.lock.json` stands.

 @param plain - plain Windows base the layer stands on

 @param root - folder holding the lock file, the one the environment names when absent

 @returns recipe with its digest and script, or {@link NO_LOCK_ROOT}

 @throws Error when the lock cannot be read or lacks a release the recipe needs

 @example
 ```ts
 const recipe = await windowsBaseDevToolsRecipeOf({
   plain: { fileName: 'windows-server-2025-eval-20260102T030405Z.vhdx', size: 4096 },
 });
 ```
 */
export async function windowsBaseDevToolsRecipeOf({
  plain,
  root,
}: {
  readonly plain: WindowsBaseDevToolsPlain;
  readonly root?: string;
},): Promise<WindowsDevToolsRecipe | typeof NO_LOCK_ROOT> {
  /**
   Folder holding the lock file, from the caller or the environment.
   */
  const lockRoot = (root === undefined) ? await devToolsLockRoot() : root;
  if (lockRoot === NO_LOCK_ROOT)
    return NO_LOCK_ROOT;
  return await windowsDevToolsRecipeFor({
    base: {
      name: plain.fileName,
      size: plain.size,
    },
    root: lockRoot,
  },);
}

/**
 Recipe digest one plain Windows base's dev-tools layer carries, or the sentinel
 when no lock file stands.

 @param plain - plain Windows base the layer stands on

 @returns recipe digest or {@link NO_LOCK_ROOT}

 @example
 ```ts
 const digest = await windowsBaseDevToolsDigestOf({ plain });
 ```
 */
export async function windowsBaseDevToolsDigestOf({
  plain,
  root,
}: {
  readonly plain: WindowsBaseDevToolsPlain;
  readonly root?: string;
},): Promise<string | typeof NO_LOCK_ROOT> {
  /**
   Recipe the lock and the plain base name.
   */
  const recipe = await windowsBaseDevToolsRecipeOf({
    plain,
    ...((root === undefined) ? {} : { root, }),
  },);
  if ((typeof recipe) === 'symbol')
    return NO_LOCK_ROOT;
  return recipe.digest;
}

/**
 The log line one call prints when no fresh Windows dev-tools base of its recipe
 stands on the host.

 @param alias - host alias

 @param current - base the call uses meanwhile

 @param digest - recipe digest the base should carry

 @param started - whether the background bake started

 @returns one line with no newline

 @example
 ```ts
 windowsBaseBakeNote({ alias: 'x13-win', current: 'b.vhdx', digest: 'aa', started: true });
 ```
 */
export function windowsBaseBakeNote({
  alias,
  current,
  digest,
  started,
}: {
  readonly alias: string;
  readonly current: string;
  readonly digest: string;
  readonly started: boolean;
},): string {
  return `no fresh Hyper-V Windows dev-tools base for recipe digest ${digest} stands on host ${alias}, so this call uses ${current} and ${
    started
      ? `started a Windows dev-tools base bake in the background unit ${HYPER_V_WINDOWS_BASE_BAKE_UNIT}.service`
      : 'could not start a Windows dev-tools base bake'
  }`;
}

/**
 The log line one call prints when no `chromapm.lock.json` was found and no
 dev-tools base bake is started.

 @param current - base the call uses meanwhile

 @param root - folder the lock search started from

 @returns one line with no newline

 @example
 ```ts
 windowsBaseNoLockNote({ current: 'b.vhdx', root: '/work' });
 ```
 */
export function windowsBaseNoLockNote({
  current,
  root,
}: {
  readonly current: string;
  readonly root: string;
},): string {
  return `no chromapm.lock.json was found at or above ${root}, so this call uses ${current} and starts no Windows dev-tools base bake`;
}

//endregion Recipe
