import { copyFile, } from 'node:fs/promises';
import { join, } from 'node:path';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import type { PackResult, } from './publish-plan-file.ts';
import {
  buildIfDeclared,
  packForPnpr,
} from './publish-steps.ts';
import type { WorkspaceEntry, } from './registry-read.ts';

//region Building and packing the planned versions

/**
 Logger for each package's packing.
 */
const moduleLogger = tagged({ tag: 'pnpr-pack', },);

/**
 What packing one package calls, which tests replace with their own.
 */
export type PackSteps = {
  /**
   Builds the package when its `BUILD` declares a build.
   */
  readonly build: typeof buildIfDeclared;
  /**
   Packs it as pnpr receives it.
   */
  readonly pack: typeof packForPnpr;
};

/**
 The steps a real run takes.
 */
const PACK_STEPS: PackSteps = {
  build: buildIfDeclared,
  pack: packForPnpr,
};

/**
 Name of one package's tarball beside the results.

 @param folder - The package folder.

 @returns A file name no other folder under `package/` has.

 @example
 ```ts
 tarballNameOf('package/logger/core'); // 'logger--core.tgz'
 ```
 */
export function tarballNameOf(folder: string,): string {
  return `${folder.slice('package/'.length,)
    .replaceAll(
      '/',
      '--',
    )}.tgz`;
}

/**
 Builds and packs each folder's package in the order given. One that fails is recorded with why, and the others are
 still packed.

 @param folders - Package folders, dependencies first.

 @param entries - Workspace packages.

 @param outputDirectory - Where the tarballs are left.

 @param steps - What builds and packs.

 @returns What became of each folder.

 @example
 ```ts
 await packPlannedVersions({ folders: ['package/or-throw/core'], entries, outputDirectory: '/tmp/packed' });
 ```
 */
export async function packPlannedVersions(
  {
    folders,
    entries,
    outputDirectory,
    steps = PACK_STEPS,
  }: {
    readonly folders: readonly string[];
    readonly entries: readonly WorkspaceEntry[];
    readonly outputDirectory: string;
    readonly steps?: PackSteps;
  },
): Promise<readonly PackResult[]> {
  /**
   What became of each folder.
   */
  const results: PackResult[] = [];
  /* oxlint-disable eslint/no-await-in-loop -- builds write into one checkout, and a dependency is built before what needs it. */
  for (const folder of folders) {
    try {
      /**
       The package in that folder.
       */
      const entry = entries.find(function isInFolder(candidate,) {
        return candidate.directory === folder;
      },);
      if (entry === undefined)
        throw new Error(`${folder} holds no workspace package`,);
      await steps.build({ entry, },);
      await copyFile(
        await steps.pack({ entry, },),
        join(
          outputDirectory,
          tarballNameOf(folder,),
        ),
      );
      results.push({
        folder,
        tarball: tarballNameOf(folder,),
        reason: '',
      },);
      moduleLogger.info(`packed ${entry.name}`,);
    }
    catch (error) {
      moduleLogger.error(`${folder} could not be built and packed: ${String(error,)}`,);
      results.push({
        folder,
        tarball: '',
        reason: `it could not be built and packed: ${String(error,)}`,
      },);
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
  return results;
}

//endregion Building and packing the planned versions
