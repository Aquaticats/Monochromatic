import { copyFile, } from 'node:fs/promises';

import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  buildIfDeclared,
  packForPnpr,
} from './publish-steps.ts';
import {
  readWorkspaceEntries,
  REPOSITORY_ROOT,
} from './registry-read.ts';

//region Packing one package for the publish job

/**
 Logger root for packing.
 */
const moduleLogger = tagged({ tag: 'pnpr-pack', },);

/**
 Packs one package into a file, building it first when asked: `pack-tested-package.ts <folder> <file.tgz> [--build]`.

 @throws Error when the folder holds no workspace package, or the build, pack or archive inspection fails.

 @example
 ```ts
 await packTestedPackage();
 ```
 */
async function packTestedPackage(): Promise<void> {
  /**
   Package folder, output file and flags.
   */
  const [
    folder,
    output,
    ...flags
  ] = process.argv
    .slice(2,);
  if ((folder === undefined) || (output === undefined))
    throw new Error('usage: pack-tested-package.ts <package folder> <file.tgz> [--build]',);
  /**
   The package in that folder.
   */
  const entry = (await readWorkspaceEntries({ rootDir: REPOSITORY_ROOT, },))
    .find(function isInFolder(candidate,) {
      return candidate.directory === folder;
    },);
  if (entry === undefined)
    throw new Error(`${folder} holds no workspace package`,);
  if (flags.includes('--build',))
    await buildIfDeclared({ entry, },);
  await copyFile(
    await packForPnpr({ entry, },),
    output,
  );
  moduleLogger.info(`packed ${entry.name} into ${output}`,);
}

await packTestedPackage();

//endregion Packing one package for the publish job
