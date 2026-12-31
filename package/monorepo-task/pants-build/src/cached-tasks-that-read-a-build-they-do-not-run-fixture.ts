/**
 Finds every cached task that runs in the checkout and whose package imports a built file no step of the task writes.
 Test support of the suite beside it.

 Pants sees no built file, so the key of a cached answer cannot hold one. The answer is honest when the task builds the
 file first, because its key then holds what the build reads. A task that only checks what is there is answered anew in
 every run instead: a type check builds nothing (the owner's answer of 2026-12-07).

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  join,
  posix,
} from 'node:path';

import { importedSpecifiersIn, } from './import-specifiers-in-a-test-file-fixture.ts';
import {
  builtPathsOfImport,
  packageFolderOf,
  packageManifestsOf,
  type PackageManifest,
  taskBuildsPath,
} from './type-check-imports-of-built-packages-fixture.ts';
import { doesNothing, } from './what-a-step-writes-fixture.ts';
import type { Checkout, } from './what-each-pants-target-writes-and-runs-fixture.ts';

/**
 One built file with the first source file that imports it.
 */
type BuiltImport = {
  readonly builtPath: string;
  readonly sourceFile: string;
};

/**
 The declaration file that stands beside a built module, which is what a checker reads.

 @param path - built path as imported

 @returns the declaration's path, or the path itself for any other file
 */
function declarationBeside(path: string,): string {
  return path.endsWith('.mjs',)
    ? `${path.slice(
      0,
      -'.mjs'.length,
    )}.d.mts`
    : path;
}

/**
 Built files one import names.

 @param specifier - imported specifier

 @param sourceFile - repository-relative file that imports it

 @param manifests - every workspace package's manifest

 @returns repository-relative built paths, none for source
 */
function builtPathsNamedBy({
  specifier,
  sourceFile,
  manifests,
}: {
  readonly specifier: string;
  readonly sourceFile: string;
  readonly manifests: readonly PackageManifest[];
},): readonly string[] {
  if (specifier.startsWith('.',)) {
    /**
     The imported path from the repository root.
     */
    const path = posix.normalize(posix.join(
      posix.dirname(sourceFile,),
      specifier,
    ),);
    return path.startsWith(`${packageFolderOf(path,)}/dist/`,) ? [declarationBeside(path,),] : [];
  }
  return manifests.flatMap(function pathsOf(manifest,) {
    return builtPathsOfImport({
      manifest,
      specifier,
    },);
  },);
}

/**
 Whether reading a file failed because it is not there.

 @param reason - what the read threw

 @returns whether the file is missing
 */
function isMissingFile(reason: unknown,): reason is Error {
  return (reason instanceof Error) && ('code' in reason)
    && (reason.code === 'ENOENT');
}

/**
 Every cached task that runs in the checkout and whose package imports a built file the task does not build.

 @param checkout - the checkout

 @param root - checkout's folder

 @param sourceFiles - tracked TypeScript files of the packages

 @returns one sentence for each task

 @example
 ```ts
 await cachedTasksThatReadABuildTheyDoNotRun({ checkout, root: process.cwd(), sourceFiles: [], }); // []
 ```
 */
export async function cachedTasksThatReadABuildTheyDoNotRun({
  checkout,
  root,
  sourceFiles,
}: {
  readonly checkout: Checkout;
  readonly root: string;
  readonly sourceFiles: readonly string[];
},): Promise<readonly string[]> {
  /**
   Every workspace package's manifest.
   */
  const manifests = await packageManifestsOf({ root, },);
  /**
   Every import of a built file.
   */
  const imports = (await Promise.all(sourceFiles.map(async function importsOf(sourceFile,): Promise<readonly BuiltImport[]> {
    /**
     The file's text; a tracked file whose deletion is not committed yet has none.
     */
    const [read,] = await Promise.allSettled([readFile(
      join(
        root,
        sourceFile,
      ),
      'utf8',
    ),]);
    if (read.status === 'rejected') {
      if (isMissingFile(read.reason,)) return [];
      throw read.reason;
    }
    return importedSpecifiersIn(read.value,)
      .flatMap(function builtImports(specifier,) {
        return builtPathsNamedBy({
          specifier,
          sourceFile,
          manifests,
        },)
          .map(function builtImport(builtPath,) {
            return {
              builtPath,
              sourceFile,
            };
          },);
      },);
  },),)).flat();
  /**
   Those imports by the folder of the package that holds the source file.
   */
  const byFolder = Map.groupBy(
    imports,
    function folderOf(found,) {
      return packageFolderOf(found.sourceFile,);
    },
  );
  return [...checkout.targets
    .values(),].flatMap(function findingOf(task,) {
      if ((task.kind === 'files') || (task.cacheScope !== 'success')
        || (task.environment !== 'workspace')
        || doesNothing(task,)) return [];
      /**
       The first built file the task's package imports and the task does not build.
       */
      const missing = (byFolder.get(task.folder,) ?? []).find(function isNotBuilt({ builtPath, },) {
        return !taskBuildsPath({
          checkout,
          taskAddress: task.address,
          builtPath,
        },);
      },);
      return missing === undefined
        ? []
        : [`${task.address} is answered from the cache, ${missing.sourceFile} imports ${missing.builtPath}, and no step of the `
          .concat('task builds it; give it cache_scope="session", or run that build in the task',),];
    },);
}
