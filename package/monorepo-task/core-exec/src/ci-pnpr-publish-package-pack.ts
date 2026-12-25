/**
 Packing one planned package for a publish to pnpr, and comparing its tarball's built files with the ones its tests loaded.

 Imports only `node:` modules and sibling files that do, because the job runs it with the runner's own Node.

 @module
 */

import {
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  runStreamed,
  type PackageTestRun,
} from './ci-push-checks-package-tests-task.ts';
import { pathFacts, } from './github-actions-step-support.ts';
import {
  builtDifferences,
  builtEntries,
} from './packed-npm-package.ts';

//region Packing one package and comparing it with what was tested

/**
 Folder under the checkout where tarballs are unpacked for comparing.
 */
const UNPACK_PARENT = 'node_modules/.monochromatic/pnpr-publish-tests';

/**
 Name of one package's tarball in the output folder.

 @param folder - the package folder

 @returns a file name no other folder under `package/` has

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
 Packs one package into a file, building it first when nothing has.

 @param folder - the package folder

 @param tarball - the file to write

 @param build - whether to run the package's build first

 @param cwd - the checkout root

 @returns the packing program's status and output

 @example
 ```ts
 await runPackProgram({ folder: 'package/a/core', tarball: '/tmp/out/a--core.tgz', build: false, cwd: process.cwd() });
 ```
 */
export async function runPackProgram({
  folder,
  tarball,
  build,
  cwd,
}: {
  readonly folder: string;
  readonly tarball: string;
  readonly build: boolean;
  readonly cwd: string;
},): Promise<PackageTestRun> {
  return await runStreamed({
    file: process.execPath,
    args: [
      'package/config/pnpr/src/pack-tested-package.ts',
      folder,
      tarball,
      ...(build ? ['--build',] : []),
    ],
    cwd,
  },);
}

/**
 Which built files of a package's folder are no longer the ones its tarball holds.
 Files the tarball leaves out are no difference: a manifest may keep built files out of what publishes.

 @param folder - the package folder

 @param tarball - its tarball

 @param cwd - the checkout root

 @returns one line per file that differs or is gone, none for a tarball without built files

 @throws {@link Error} when the tarball cannot be unpacked

 @example
 ```ts
 await packedDifferences({ folder: 'package/a/core', tarball: '/tmp/out/a--core.tgz', cwd: process.cwd() });
 ```
 */
export async function packedDifferences({
  folder,
  tarball,
  cwd,
}: {
  readonly folder: string;
  readonly tarball: string;
  readonly cwd: string;
},): Promise<readonly string[]> {
  /**
   Where unpacked tarballs go.
   */
  const parent = join(
    cwd,
    UNPACK_PARENT,
  );
  await mkdir(
    parent,
    { recursive: true, },
  );
  /**
   Where this tarball is unpacked.
   */
  const unpackRoot = await mkdtemp(join(
    parent,
    'packed-',
  ),);
  /**
   Removes it on the way out.
   */
  await using _removed = {
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        unpackRoot,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
  /**
   How unpacking went.
   */
  const unpacking = await runStreamed({
    file: 'tar',
    args: [
      '--extract',
      '--gzip',
      '--file',
      tarball,
      '--directory',
      unpackRoot,
    ],
    cwd,
  },);
  if (unpacking.status !== 0)
    throw new Error(`tar could not unpack ${tarball}: ${unpacking.output}`,);
  /**
   The unpacked package, which a tarball of `pnpm pack` keeps under `package/`.
   */
  const unpacked = join(
    unpackRoot,
    'package',
  );
  /**
   Whether the tarball holds built files at all.
   */
  const built = await pathFacts(join(
    unpacked,
    'dist',
  ),);
  if (!built.exists)
    return [];
  return await builtDifferences({
    unpacked,
    folder: join(
      cwd,
      folder,
    ),
    entries: await builtEntries(unpacked,),
    onlyPacked: true,
  },);
}

//endregion Packing one package and comparing it with what was tested
