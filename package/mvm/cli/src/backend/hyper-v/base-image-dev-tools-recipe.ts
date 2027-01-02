/**
 The recipe the Linux Hyper-V base carries: the shared dev-tools recipe and
 package lists every Linux image uses, its finished-file seed, and its digest.
 */

import { readFile, } from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  COMPILED_PROGRAM_DELIVERY_FILES,
  compiledProgramRecipeEntriesOf,
  devToolsCompiledProgramInputsOf,
  ensureDevToolsCompiledPrograms,
  type DevToolsCompiledFile,
} from '../../dev-tools-compiled-programs.ts';
import { devToolsLockRoot, } from '../../dev-tools-image.ts';
import { DEV_TOOLS_GUEST_SCRIPT_PATH, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-paths.ts';
import { devToolsPinsOf, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe-pins.ts';
import {
  devToolsRecipeOf,
  type DevToolsRecipe,
} from '@monochromatic-dev/mvm-dev-tools-recipe/ts/dev-tools-recipe.ts';
import {
  DEV_TOOLS_MACHINE_TRACES_GUEST_SCRIPT_PATH,
  machineTracesRemovalScript,
} from '@monochromatic-dev/mvm-machine-traces/ts/machine-traces-removal.ts';
import { withVirtualizationTools, } from '../../dev-tools-virtualization.ts';
import { createIso, } from '../../iso9660.ts';
import { NO_LOCK_ROOT, } from '../run-commit/run-commit-work-needs.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Shapes

/**
 Recipe and finished archives one base bake installs.
 */
export type HyperVBaseRecipe = {
  readonly digest: string;
  readonly recipe: DevToolsRecipe;
  readonly compiledFiles: readonly DevToolsCompiledFile[];
};

//endregion Shapes

//region Recipe

/**
 Recipe digest the Linux Hyper-V base should carry, or the sentinel when no
 lock file stands.

 @param root - folder holding the lock file, or {@link NO_LOCK_ROOT}

 @returns digest of the shared dev-tools recipe with virtualization tools, or
 {@link NO_LOCK_ROOT}

 @example
 ```ts
 const digest = await hyperVBaseDigestFrom({ root: '/work/monochromatic' });
 ```
 */
export async function hyperVBaseDigestFrom({
  root,
}: {
  readonly root: string | typeof NO_LOCK_ROOT;
},): Promise<string | typeof NO_LOCK_ROOT> {
  if (root === NO_LOCK_ROOT)
    return NO_LOCK_ROOT;
  return (await devToolsRecipeOf({
    root,
    system: 'ubuntu',
  },))
    .digest;
}

/**
 Recipe digest the Linux Hyper-V base should carry, or the sentinel when no
 lock file stands.

 @returns digest, or {@link NO_LOCK_ROOT}

 @example
 ```ts
 const digest = await hyperVBaseDigestOf();
 ```
 */
export async function hyperVBaseDigestOf(): Promise<string | typeof NO_LOCK_ROOT> {
  return await hyperVBaseDigestFrom({ root: await devToolsLockRoot(), },);
}

/**
 Recipe with finished Git and OpenSSH archives one base bake installs, or the
 sentinel when no lock file stands.

 @returns recipe and archives, or {@link NO_LOCK_ROOT}

 @example
 ```ts
 const chosen = await hyperVBaseRecipeOf();
 ```
 */
export async function hyperVBaseRecipeOf(): Promise<HyperVBaseRecipe | typeof NO_LOCK_ROOT> {
  /**
   Folder holding the lock file, or the absent sentinel.
   */
  const root = await devToolsLockRoot();
  if (root === NO_LOCK_ROOT)
    return NO_LOCK_ROOT;
  /**
   Recipe the lock names before its archives are known.
   */
  const baseRecipe = await devToolsRecipeOf({
    root,
    system: 'ubuntu',
  },);
  /**
   Pins of the recipe.
   */
  const pins = await devToolsPinsOf({ root, },);
  /**
   Finished archives of Git and OpenSSH, built when absent.
   */
  const compiled = await ensureDevToolsCompiledPrograms({
    programs: devToolsCompiledProgramInputsOf({
      pins,
      system: 'ubuntu',
    },),
  },);
  /**
   Recipe installing those finished archives.
   */
  const compiledRecipe = await devToolsRecipeOf({
    compiledPrograms: compiledProgramRecipeEntriesOf(compiled,),
    root,
    system: 'ubuntu',
  },);
  /**
   Recipe with the virtualization tools in front, as every Linux image has.
   */
  const virtualized = withVirtualizationTools({
    recipe: compiledRecipe,
    system: 'ubuntu',
  },);
  /**
   Files the seed ISO carries to the guest.
   */
  const compiledFiles: DevToolsCompiledFile[] = [];
  for (const file of COMPILED_PROGRAM_DELIVERY_FILES) {
    /**
     Cached archive of one program.
     */
    const program = compiled.get(file.program,);
    if (program === undefined)
      continue;
    /**
     Bytes of one finished archive read for the seed.
     */
    // oxlint-disable-next-line no-await-in-loop -- one archive at a time read into the seed ISO
    const archiveBytes = await readFile(program.archivePath,);
    compiledFiles.push(
      {
        bytes: archiveBytes,
        guestName: file.archiveName,
        isoName: file.isoArchiveName,
      },
      {
        bytes: new TextEncoder()
          .encode(`${program.sha256}\n`,),
        guestName: file.checksumName,
        isoName: file.isoChecksumName,
      },
    );
  }
  return {
    compiledFiles,
    digest: compiledRecipe.digest,
    recipe: {
      digest: baseRecipe.digest,
      script: virtualized.script,
    },
  };
}

/**
 The log line one call prints when no fresh base of the current recipe stands.

 @param alias - host alias

 @param current - base the call uses

 @param started - whether the background bake started

 @param digest - recipe digest the base should carry

 @returns one line with no newline

 @example
 ```ts
 hyperVBaseBakeNote({ alias: 'x13-win', current: 'b.vhdx', digest: 'aa', started: true });
 ```
 */
export function hyperVBaseBakeNote({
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
  return `no fresh Hyper-V dev-tools base for recipe digest ${digest} stands on host ${alias}, so this call uses ${current} and ${
    started ? 'started a dev-tools base bake in the background unit mvm-hyper-v-dev-tools-base-bake.service' : 'could not start a dev-tools base bake'
  }`;
}

//endregion Recipe
