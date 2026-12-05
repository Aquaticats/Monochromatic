/**
 Reads a package's own declaration and TypeScript files, which is what decides whether its check reads a file only a
 build of the package writes.

 Rationale: `doc/planning/toolchain-always-latest.md` ("Checking every package after the update").

 @module
 */

import type { Dirent, } from 'node:fs';
import {
  readdir,
  readFile,
} from 'node:fs/promises';
import {
  join,
  relative,
  sep,
} from 'node:path';

import type {
  PackageSourceFile,
  PackageSources,
} from './daily-update-package-check-types.ts';

/**
 Name of a package's declaration, which holds its name and its `exports`.
 */
const PACKAGE_DECLARATION = 'package.json';

/**
 Suffix of the files whose imports decide whether a check reads a built file.
 */
const TYPESCRIPT_SUFFIX = '.ts';

/**
 Folders of a package whose contents a build writes or an install puts there, which no import of its own source reads.
 */
const FOLDERS_NO_SOURCE_READS: ReadonlySet<string> = new Set([
  '.cache',
  'dist',
  'node_modules',
],);

/**
 Reads a package's declaration and the text of each TypeScript file it holds.

 A file that cannot be read is left out and named on standard error, so a package whose declaration or sources are
 unreadable is a package the decision answers nothing about rather than one it answers wrongly.

 @param repository - absolute repository path

 @param directory - repository-relative package directory

 @returns the declaration and the sources, by repository-relative path

 @example
 ```ts
 const sources = await readPackageSources({ repository: '/r', directory: 'package/a/b', },);
 ```
 */
export async function readPackageSources({
  repository,
  directory,
}: {
  readonly repository: string;
  readonly directory: string;
},): Promise<PackageSources> {
  /**
   Absolute path of the package.
   */
  const packageRoot = join(
    repository,
    directory,
  );
  /**
   The declaration's text, empty when the package holds none.
   */
  const declaration = await readDeclaration(packageRoot,);
  /**
   Every entry under the package, walked once.
   */
  const entries = await readEntries(packageRoot,);
  /**
   Absolute paths of the package's own TypeScript files, without the folders a build or an install writes.
   */
  const paths = entries.filter(function isTypeScript(entry,) {
    /**
     The entry's name.
     */
    const { name, } = entry;
    /**
     Whether the entry's name carries the TypeScript suffix.
     */
    const named = name.endsWith(TYPESCRIPT_SUFFIX,);
    /**
     Whether the entry is a file rather than a folder.
     */
    const isAFile = entry.isFile();
    return named && isAFile;
  },)
    .map(function pathOf(entry,) {
      return join(
        entry.parentPath,
        entry.name,
      );
    },)
    .filter(function outsideWrittenFolders(path,) {
      /**
       The file's path from the repository down.
       */
      const fromRepository = relative(
        repository,
        path,
      );
      /**
       Its segments, one of which names a folder a build or an install writes.
       */
      const segments = fromRepository.split(sep,);
      return !segments.some(function isWritten(folder,) {
        return FOLDERS_NO_SOURCE_READS.has(folder,);
      },);
    },);
  /**
   Each file with its text.
   */
  const sources = await Promise.all(paths.map(async function sourceOf(path,): Promise<PackageSourceFile> {
    /**
     The file's path, as the decision names it.
     */
    const relativePath = relative(
      repository,
      path,
    );
    try {
      return {
        path: relativePath,
        text: await readFile(
          path,
          'utf8',
        ),
      };
    }
    catch (error) {
      // A file that could not be read is kept with no text, so its imports are named as unseen rather than guessed.
      process.stderr
        .write(`daily-update: a package source could not be read, so its imports are not seen: ${path}: ${String(error,)}\n`,);
      return {
        path: relativePath,
        text: '',
      };
    }
  },),);
  return {
    declaration,
    sources,
  };
}

/**
 The text of a package's declaration, empty when the package holds none.

 @param packageRoot - absolute path of the package

 @returns the declaration's text

 @example
 ```ts
 const declaration = await readDeclaration('/repo/package/a/b',);
 ```
 */
async function readDeclaration(packageRoot: string,): Promise<string> {
  try {
    return await readFile(
      join(
        packageRoot,
        PACKAGE_DECLARATION,
      ),
      'utf8',
    );
  }
  catch (error) {
    if (!isAbsent(error,)) {
      process.stderr
        .write(`daily-update: a package declaration could not be read, so it counts as absent: ${packageRoot}: ${String(error,)}\n`,);
    }
    return '';
  }
}

/**
 Every entry under a package folder, or none when the folder is not there.

 @param packageRoot - absolute path of the package

 @returns the entries

 @example
 ```ts
 const entries = await readEntries('/repo/package/a/b',);
 ```
 */
async function readEntries(packageRoot: string,): Promise<Dirent[]> {
  try {
    return await readdir(
      packageRoot,
      {
        recursive: true,
        withFileTypes: true,
      },
    );
  }
  catch (error) {
    if (!isAbsent(error,)) {
      process.stderr
        .write(`daily-update: a package folder could not be read, so no file of it counts: ${packageRoot}: ${String(error,)}\n`,);
    }
    return [];
  }
}

/**
 Whether a file-system error says the path is not there, which is the normal answer for a package without a declaration.

 @param error - the thrown value

 @returns true when the error carries `ENOENT`

 @example
 ```ts
 isAbsent({ code: 'ENOENT', }); // true
 ```
 */
function isAbsent(error: unknown,): boolean {
  if (!Error.isError(error,))
    return false;
  return ('code' in error) && (error.code === 'ENOENT');
}
