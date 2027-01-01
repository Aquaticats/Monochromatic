/**
 Finds and digests the package source files that one Node build bundled into its command chunks.

 The digest covers the package's own modules of every emitted chunk, with each file's built-file-relative
 specifier and bytes, so a generated guard compares the same text and bytes at start.

 @module
 */

import {
  createHash,
} from 'node:crypto';
import {
  readFile,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  isAbsolute,
  join,
  relative,
  resolve,
  sep,
} from 'node:path';

import { isErrnoException, } from '@monochromatic-dev/type-guard-core/ts';

//region Constants and types

/**
 Folders below a package root that hold built or installed files rather than source the guard hashes.
 */
const NON_SOURCE_FOLDERS: ReadonlySet<string> = new Set([
  'bundle',
  'dist',
  'node_modules',
],);

/**
 Source files the build hashed, with the digest the guard compares at start.
 */
export type SourceDigest = {
  readonly digest: string;
};

//endregion Constants and types

//region Reading source inputs

/**
 Says whether a path is a regular file, treating an absent path as not one.

 @param path - absolute path to check

 @returns whether a regular file stands at the path

 @throws Error when the filesystem answers anything other than absence

 @example
 ```ts
 await isRegularFile('/repo/package/x/cli/src/cli.ts');
 ```
 */
async function isRegularFile(path: string,): Promise<boolean> {
  try {
    return (await stat(path,))
      .isFile();
  }
  catch (error) {
    if (isErrnoException(error,) && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Normalizes a relative path to forward slashes for hashing and for the launcher's import lookup.

 @param path - relative path to normalize

 @returns relative path with forward slashes

 @example
 ```ts
 normalizeRelative('src\\cli.ts');
 // 'src/cli.ts'
 ```
 */
function normalizeRelative(path: string,): string {
  return path.replaceAll(
    '\\',
    '/',
  );
}

/**
 Lists the package's own source files emitted chunks bundled, sorted by path.

 An installed package without its source has no such files; that is why a missing file at run time
 makes the guard silent, and this list is the only source the guard reads.

 @param moduleIds - module ids of every chunk the build emitted

 @param packageDir - absolute package folder

 @returns absolute source file paths below the package folder, sorted

 @example
 ```ts
 const inputs = await sourceInputsOfModules({ moduleIds, packageDir: '/repo/package/x/cli' });
 ```
 */
export async function sourceInputsOfModules({
  moduleIds,
  packageDir,
}: {
  readonly moduleIds: readonly string[];
  readonly packageDir: string;
},): Promise<readonly string[]> {
  /**
   Absolute package folder, checked against each module id.
   */
  const root = resolve(packageDir,);
  /**
   Prefix every file below the package folder carries.
   */
  const rootPrefix = `${root}${sep}`;
  /**
   Candidate paths of bundled modules that are the package's own source files.
   */
  const candidates: string[] = [];
  for (const moduleId of moduleIds) {
    if ((!isAbsolute(moduleId,)) || moduleId.startsWith('\0',))
      continue;
    /**
     Absolute path of the bundled module, without any query suffix.
     */
    const filePath = resolve(moduleId,);
    if (!filePath.startsWith(rootPrefix,))
      continue;
    /**
     Package-relative path split into its folder names.
     */
    const segments = relative(
      root,
      filePath,
    )
      .split(sep,);
    if (segments.some(function isNonSourceFolder(segment,) {
      return NON_SOURCE_FOLDERS.has(segment,);
    },))
      continue;
    candidates.push(filePath,);
  }
  /**
   Whether each candidate is a regular file standing on disk.
   */
  const present = await Promise.all(candidates.map(isRegularFile,),);
  return [...new Set(candidates.filter(function isPresent(
    _candidate,
    index,
  ) {
    return present[index] === true;
  },),),].toSorted();
}

//endregion Reading source inputs

//region Specifiers and digest

/**
 Relative URL path from a built file to one source file.

 @param builtFile - built file's path below the package folder

 @param packageDir - absolute package folder

 @param absoluteFile - absolute source file path

 @returns relative specifier beginning with a dot and using forward slashes

 @example
 ```ts
 const specifier = sourceSpecifierFromBuiltFile({
   builtFile: 'dist/final/node/cli.mjs',
   packageDir: '/repo/package/x/cli',
   absoluteFile: '/repo/package/x/cli/src/cli.ts',
 });
 // '../../../src/cli.ts'
 ```
 */
export function sourceSpecifierFromBuiltFile({
  builtFile,
  packageDir,
  absoluteFile,
}: {
  readonly builtFile: string;
  readonly packageDir: string;
  readonly absoluteFile: string;
},): string {
  /**
   Relative path from the built file's folder to the source file.
   */
  const relativePath = normalizeRelative(relative(
    dirname(join(
      resolve(packageDir,),
      builtFile,
    ),),
    absoluteFile,
  ),);
  return relativePath.startsWith('.',) ? relativePath : `./${relativePath}`;
}

/**
 Computes the digest the guard compares at start.

 The path hashed per file is the same specifier the guard embeds, so the build and the run hash
 the same bytes of text.

 @param absoluteFiles - package source files the chunks bundled, sorted

 @param specifiers - source file specifiers relative to the built file, in the same order

 @returns the digest over each specifier and its file's bytes

 @throws Error when the two lists have different lengths, which would leave a file out of the digest

 @example
 ```ts
 const { digest } = await sourceDigestOf({ absoluteFiles, specifiers: ['../../../src/cli.ts'] });
 ```
 */
export async function sourceDigestOf({
  absoluteFiles,
  specifiers,
}: {
  readonly absoluteFiles: readonly string[];
  readonly specifiers: readonly string[];
},): Promise<SourceDigest> {
  if (absoluteFiles.length !== specifiers.length) {
    throw new Error(
      `sourceDigestOf read ${String(absoluteFiles.length,)} file(s) beside ${String(specifiers.length,)} specifier(s), so the digest would not cover every input`,
    );
  }
  /**
   Bytes of every source file, read together before hashing.
   */
  const contents = await Promise.all(absoluteFiles.map(function readOne(file,) {
    return readFile(file,);
  },),);
  /**
   SHA-256 over each file's specifier and bytes in sorted order.
   */
  const hash = createHash('sha256',);
  for (const [index, bytes,] of contents.entries()) {
    hash.update(specifiers[index] ?? '',);
    hash.update('\0',);
    hash.update(bytes,);
    hash.update('\0',);
  }
  return { digest: hash.digest('hex',), };
}

//endregion Specifiers and digest
