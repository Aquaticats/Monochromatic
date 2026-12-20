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
   Absolute paths of the package's own TypeScript files.
   */
  const paths = await typeScriptPaths(packageRoot,);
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
    declarationPath: `${directory}/${PACKAGE_DECLARATION}`,
    sources,
  };
}

/**
 The text of a package's declaration, empty when the package holds none.

 @param repository - absolute repository path

 @param directory - repository-relative package directory

 @returns the declaration's text

 @example
 ```ts
 const declaration = await readPackageDeclaration({ repository: '/r', directory: 'package/a/b', },);
 ```
 */
export function readPackageDeclaration({
  repository,
  directory,
}: {
  readonly repository: string;
  readonly directory: string;
},): Promise<string> {
  return readDeclaration(join(
    repository,
    directory,
  ),);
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
 Every TypeScript file of a package's own source, without entering the folders a build or an install writes.

 The walk keeps a stack of the folders still to read rather than recursing, and it never enters `node_modules`, `dist` or
 `.cache` at all: a package holds tens of its own files and tens of thousands of another package's.

 @param root - absolute path of the package

 @returns absolute paths of its TypeScript files, in the order the folders are read

 @example
 ```ts
 const paths = await typeScriptPaths('/repo/package/a/b',);
 ```
 */
async function typeScriptPaths(root: string,): Promise<readonly string[]> {
  /**
   Folders still to read.
   */
  const pending: string[] = [root,];
  /**
   The files found so far.
   */
  const paths: string[] = [];
  while (pending.length > 0) {
    /**
     The folder this step reads.
     */
    const folder = pending.pop();
    if (folder === undefined)
      continue;
    /**
     What it holds, or nothing when it is not there.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- the walk reads one folder at a time and keeps no promise per folder, so a tree of a hundred thousand installed files is never held at once
    const entries = await readFolder(folder,);
    for (const entry of entries) {
      /**
       The entry's own path.
       */
      const path = join(
        folder,
        entry.name,
      );
      if (entry.isDirectory()) {
        if (!FOLDERS_NO_SOURCE_READS.has(entry.name,))
          pending.push(path,);
        continue;
      }
      /**
       The entry's name.
       */
      const { name, } = entry;
      /**
       Whether the entry is a TypeScript file rather than a folder.
       */
      const isATypeScriptFile = entry.isFile() && name.endsWith(TYPESCRIPT_SUFFIX,);
      if (isATypeScriptFile)
        paths.push(path,);
    }
  }
  return paths;
}

/**
 What a folder holds, or nothing when it is not there or cannot be read.

 @param folder - absolute path of the folder

 @returns the entries

 @example
 ```ts
 const entries = await readFolder('/repo/package/a/b/src',);
 ```
 */
async function readFolder(folder: string,): Promise<Dirent[]> {
  try {
    return await readdir(
      folder,
      { withFileTypes: true, },
    );
  }
  catch (error) {
    if (!isAbsent(error,)) {
      process.stderr
        .write(`daily-update: a package folder could not be read, so no file of it counts: ${folder}: ${String(error,)}\n`,);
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
