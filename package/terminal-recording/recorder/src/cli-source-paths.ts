/**
 Classifying TypeScript source entries and the folders a staged source package
 copy omits.

 Node executes a TypeScript entry through its built-in type stripping, so a
 staged source CLI keeps its package tree outside `node_modules` and its
 installed dependencies are read from its manifest.
 */

import {
  extname,
} from 'node:path';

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

//region Source paths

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

//endregion Source paths
