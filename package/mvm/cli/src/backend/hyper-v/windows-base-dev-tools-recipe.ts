/**
 The Windows dev-tools recipe on a Hyper-V host: the shared Windows dev-tools
 layer recipe of `windows-dev-tools*.ts`, keyed by the plain Windows base's file
 name and length, and the one line a create prints when it uses a standing base
 while a bake runs beside it.
 */

import { powerShellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import {
  WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,
  WINDOWS_DEV_TOOLS_REPOSITORY_URL,
  WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-pins.ts';
import {
  windowsDevToolsRecipeFor,
  type WindowsDevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-recipe.ts';
import {
  doneStepLineOf,
  startStepLineOf,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-dev-tools-recipe-helpers.ts';
import { RUN_COMMIT_FETCH_BOUNDS, } from '../run-commit/commit-fetch-retry.ts';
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

//region Repository objects

/**
 Lines storing the objects of one commit of the repository in a bare store,
 bounded by the same low-speed abort as the setup fetch.

 @returns PowerShell lines
 */
function repositoryLinesOf(): readonly string[] {
  return [
    startStepLineOf('repository',),
    'function Get-RepositoryObjects {',
    '  param([string]$Store, [string]$UrlFile, [string]$Url)',
    '  try {',
    '    if (Test-Path -LiteralPath $Store) { Remove-Item -LiteralPath $Store -Recurse -Force }',
    '    if (Test-Path -LiteralPath $UrlFile) { Remove-Item -LiteralPath $UrlFile -Force }',
    "    Invoke-MvmNative -Name 'repository' -FilePath 'git.exe' -Arguments @('init', '--bare', '--quiet', $Store)",
    `    $env:GIT_HTTP_LOW_SPEED_LIMIT = '${String(RUN_COMMIT_FETCH_BOUNDS.localLowSpeedLimitBytesPerSecond,)}'`,
    `    $env:GIT_HTTP_LOW_SPEED_TIME = '${String(RUN_COMMIT_FETCH_BOUNDS.lowSpeedTimeSeconds,)}'`,
    "    Invoke-MvmNative -Name 'repository' -FilePath 'git.exe' -Arguments @('-C', $Store, 'fetch', '--quiet', '--depth=1', $Url, 'main')",
    '    [IO.File]::WriteAllText($UrlFile, $Url)',
    "    Write-Output 'mvm dev tools: stored repository objects'",
    '  } catch {',
    '    Remove-Item -LiteralPath $UrlFile -Force -ErrorAction SilentlyContinue',
    '    Remove-Item -LiteralPath $Store -Recurse -Force -ErrorAction SilentlyContinue',
    "    Write-Output ('mvm dev tools: repository objects not stored: ' + $_.Exception.Message)",
    '  }',
    '}',
    `Get-RepositoryObjects -Store ${powerShellQuote(WINDOWS_DEV_TOOLS_REPOSITORY_STORE_PATH,)} -UrlFile ${powerShellQuote(WINDOWS_DEV_TOOLS_REPOSITORY_URL_PATH,)} -Url ${powerShellQuote(WINDOWS_DEV_TOOLS_REPOSITORY_URL,)}`,
    doneStepLineOf('repository',),
  ];
}

//endregion Repository objects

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
  const lockRoot = root ?? await devToolsLockRoot();
  if (lockRoot === NO_LOCK_ROOT)
    return NO_LOCK_ROOT;
  return await windowsDevToolsRecipeFor({
    base: {
      name: plain.fileName,
      size: plain.size,
    },
    extraLines: repositoryLinesOf(),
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
