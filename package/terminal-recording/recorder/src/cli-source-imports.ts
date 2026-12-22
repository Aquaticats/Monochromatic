/**
 Finding TypeScript source files and the bare package imports a source-run CLI
 loads from them.

 Node executes a TypeScript entry through its built-in type stripping, so a
 staged source CLI must keep relative imports beside its entry and load
 workspace packages through their `/ts` exports outside `node_modules`.
 */

import {
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import {
  extname,
  join,
  sep,
} from 'node:path';

import {
  barePackageNamesInModuleText,
} from './cli-dependencies.ts';

//region Constants

/**
 File extensions Node can execute after stripping TypeScript types.
 */
const TYPESCRIPT_EXTENSIONS: ReadonlySet<string> = new Set([
  '.ts',
  '.mts',
  '.cts',
]);

/**
 Folder names never copied from a staged source package.
 */
export const SKIPPED_COPY_FOLDERS: ReadonlySet<string> = new Set([
  'node_modules',
  '.git',
  'target',
]);

//endregion Constants

//region Source files

/**
 Strips line and block comments from TypeScript source while keeping strings and
 line breaks, so documentation examples are not read as imports.

 @param text - TypeScript module text

 @returns text with comments replaced by spaces and newlines kept
 */
function stripSourceComments(text: string,): string {
  /**
   Current scanner state.
   */
  let state: 'code' | 'line' | 'block' | 'single' | 'double' | 'template' = 'code';
  /**
   Text collected after dropping comments.
   */
  let result = '';
  /**
   Position of the character being inspected.
   */
  let index = 0;
  while (index < text.length) {
    /**
     Current character.
     */
    const character = text[index] ?? '';
    /**
     Character immediately after the current one.
     */
    const next = text[index + 1] ?? '';
    if (state === 'code') {
      if ((character === '/') && (next === '/')) {
        state = 'line';
        result += '  ';
        index += 2;
        continue;
      }
      if ((character === '/') && (next === '*')) {
        state = 'block';
        result += '  ';
        index += 2;
        continue;
      }
      if (character === '\'')
        state = 'single';
      else if (character === '"')
        state = 'double';
      else if (character === '`')
        state = 'template';
      result += character;
      index += 1;
      continue;
    }
    if (state === 'line') {
      if (character === '\n') {
        state = 'code';
        result += '\n';
      }
      else {
        result += ' ';
      }
      index += 1;
      continue;
    }
    if (state === 'block') {
      if ((character === '*') && (next === '/')) {
        state = 'code';
        result += '  ';
        index += 2;
        continue;
      }
      result += character === '\n' ? '\n' : ' ';
      index += 1;
      continue;
    }
    if (character === '\\') {
      result += character;
      /**
       Position of the escaped character after the backslash.
       */
      const escapedIndex = index + 1;
      /**
       Escaped character, absent at the end of the text.
       */
      const escaped = text[escapedIndex];
      if (escaped !== undefined)
        result += escaped;
      index += 2;
      continue;
    }
    if (((state === 'single') && (character === '\''))
      || ((state === 'double') && (character === '"'))
      || ((state === 'template') && (character === '`'))) {
      state = 'code';
    }
    result += character;
    index += 1;
  }
  return result;
}

/**
 Whether a path names a TypeScript entry file Node can run.

 @param path - file path to inspect

 @returns whether its extension is a TypeScript extension

 @example
 ```ts
 isTypeScriptEntryPath('src/index.ts'); // true
 ```
 */
export function isTypeScriptEntryPath(path: string,): boolean {
  return TYPESCRIPT_EXTENSIONS.has(extname(path,),);
}

/**
 Whether a source file is a declaration or test file that is never loaded.

 @param name - file name inside a source tree

 @returns whether the file should stay out of import discovery
 */
function isSkippedSourceFileName(name: string,): boolean {
  return name.endsWith('.d.ts',)
    || name.includes('.test.',)
    || name.includes('.spec.',);
}

/**
 Collects TypeScript source files under one folder, in sorted order.

 @param directory - folder to walk

 @param files - accumulator of discovered file paths

 @example
 ```ts
 const files: string[] = [];
 await collectSourceFiles({ directory, files });
 ```
 */
async function collectSourceFiles({
  directory,
  files,
}: {
  readonly directory: string;
  readonly files: string[];
},): Promise<void> {
  /**
   Entries of the folder before sorting.
   */
  const unsortedEntries = await readdir(
    directory,
    { withFileTypes: true, },
  );
  /**
   Sorted entries of the folder being walked.
   */
  const entries = unsortedEntries.toSorted(function byName(
    left,
    right,
  ): number {
    /**
     Left entry name to compare.
     */
    const leftName = left.name;
    /**
     Right entry name to compare.
     */
    const rightName = right.name;
    return leftName.localeCompare(rightName,);
  },);
  for (const entry of entries) {
    /**
     Absolute path of this entry.
     */
    const path = join(
      directory,
      entry.name,
    );
    if (entry.isDirectory()) {
      if (!SKIPPED_COPY_FOLDERS.has(entry.name,)) {
        // oxlint-disable-next-line eslint/no-await-in-loop -- walks each directory in sorted order.
        await collectSourceFiles({
          directory: path,
          files,
        },);
      }
      continue;
    }
    /**
     Whether the entry has a TypeScript extension.
     */
    const hasTypeScriptExtension = TYPESCRIPT_EXTENSIONS.has(
      extname(entry.name,),
    );
    /**
     Whether the entry is a file rather than a folder.
     */
    const isFileEntry = entry.isFile();
    /**
     Whether the entry is a loadable file rather than a test or declaration.
     */
    const isNotSkipped = !isSkippedSourceFileName(entry.name,);
    /**
     Whether the entry is a loadable TypeScript source file.
     */
    const isSourceFile = isFileEntry
      && hasTypeScriptExtension
      && isNotSkipped;
    if (isSourceFile)
      files.push(path,);
  }
}

/**
 Resolves the folder whose TypeScript files a package loads at run time.

 @param packageDirectory - package folder holding `package.json`

 @returns the package's `src` folder when it exists, otherwise the package folder
 */
async function sourceRootOf(packageDirectory: string,): Promise<string> {
  /**
   Conventional source folder inside a package.
   */
  const sourceDirectory = join(
    packageDirectory,
    'src',
  );
  try {
    /**
     Filesystem metadata for the conventional source folder.
     */
    const details = await stat(sourceDirectory,);
    return details.isDirectory() ? sourceDirectory : packageDirectory;
  }
  catch (error) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return packageDirectory;
    throw error;
  }
}

/**
 Reads the bare package imports of every source file a package loads.

 @param packageDirectory - package folder to scan

 @returns unique bare package names in discovery order

 @example
 ```ts
 await sourcePackageImports('/workspace/package/demo');
 ```
 */
export async function sourcePackageImports(
  packageDirectory: string,
): Promise<readonly string[]> {
  /**
   Collected source files in sorted order.
   */
  const files: string[] = [];
  await collectSourceFiles({
    directory: await sourceRootOf(packageDirectory,),
    files,
  },);
  /**
   Source text of every collected file.
   */
  const texts = await Promise.all(files.map(async function readSource(path,): Promise<string> {
    return await readFile(
      path,
      'utf8',
    );
  },),);
  /**
   Unique imported package names in discovery order.
   */
  const names: string[] = [];
  /**
   Set of names already added.
   */
  const seen = new Set<string>();
  for (const text of texts) {
    for (const name of barePackageNamesInModuleText(stripSourceComments(text,),)) {
      if (seen.has(name))
        continue;
      seen.add(name,);
      names.push(name,);
    }
  }
  return names;
}

//endregion Source files
