/**
 Finding TypeScript source files and the bare package imports a source-run CLI
 loads from them.

 Only the module graph reachable from the CLI entry and each staged workspace
 package's `/ts` entry is walked, so tests, fixtures, and documentation
 examples never add packages to the recording input.
 */

import {
  readFile,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  extname,
  join,
  relative,
  resolve,
} from 'node:path';

import {
  barePackageNamesInModuleText,
  packageDirectoryOf,
  resolveInstalledPackage,
} from './cli-dependencies.ts';
import {
  stripSourceComments,
} from './cli-source-text.ts';
import {
  RecordingEnvironmentError,
} from './errors.ts';
import {
  isUnknownRecord,
} from './unknown-record.ts';

//region Constants

/**
 File extensions a relative source import may resolve to.
 */
const MODULE_EXTENSIONS = [
  '',
  '.ts',
  '.mts',
  '.cts',
  '.js',
  '.mjs',
] as const;

/**
 Index file names a directory import may resolve to.
 */
const INDEX_SUFFIXES = [
  '/index.ts',
  '/index.mts',
  '/index.cts',
  '/index.js',
  '/index.mjs',
] as const;

/**
 Pattern matching an import or export source specifier in TypeScript text.
 */
// oxlint-disable-next-line no-restricted-syntax/no-regex -- fixed import declaration shape over source text; linear scan.
const IMPORT_SPECIFIER_PATTERN = /(?:^|[;}\n])\s*(?:import|export)\s+(?:type\s+)?(?:[\w$*{},\s]+)\s*from\s*["'](?<specifier>[^"']+)["']|(?:^|[;}\n])\s*import\s*["'](?<sideEffect>[^"']+)["']/gmu;

/**
 Sentinel returned when no file matches a relative import specifier.
 */
const RELATIVE_IMPORT_NOT_FOUND: unique symbol = Symbol('relative import did not resolve to a file',);

/**
 Sentinel returned when a package exports no TypeScript `/ts` entry.
 */
const NO_PACKAGE_SOURCE_ENTRY: unique symbol = Symbol('package exports no TypeScript source entry',);

//endregion Constants

//region Resolution

/**
 Whether a path is a readable regular file.

 @param path - candidate file path

 @returns whether the path exists as a file
 */
async function isFile(path: string,): Promise<boolean> {
  try {
    return (await stat(path,)).isFile();
  }
  catch (error) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT'))
      return false;
    throw error;
  }
}

/**
 Resolves a relative specifier from one source file to its target file.

 @param fromFile - file holding the import

 @param specifier - relative import specifier

 @returns resolved file path, or {@link RELATIVE_IMPORT_NOT_FOUND}
 */
async function resolveRelativeImport({
  fromFile,
  specifier,
}: {
  readonly fromFile: string;
  readonly specifier: string;
}): Promise<string | typeof RELATIVE_IMPORT_NOT_FOUND> {
  /**
   Base path the specifier names, before trying extensions and index files.
   */
  const base = resolve(
    dirname(fromFile,),
    specifier,
  );
  /**
   Candidate files in resolution order.
   */
  const candidates = [
    ...MODULE_EXTENSIONS.map(function withExtension(extension,): string {
      return `${base}${extension}`;
    },),
    ...INDEX_SUFFIXES.map(function withIndex(suffix,): string {
      return `${base}${suffix}`;
    },),
  ];
  for (const candidate of candidates) {
    // oxlint-disable-next-line eslint/no-await-in-loop -- tries each candidate in resolution order.
    if (await isFile(candidate,))
      return candidate;
  }
  return RELATIVE_IMPORT_NOT_FOUND;
}

/**
 Extracts import specifiers from stripped module text.

 @param strippedText - source text without comments

 @returns every import or export specifier in source order
 */
function importSpecifiersInText(strippedText: string,): readonly string[] {
  /**
   Specifiers found in the module text.
   */
  const specifiers: string[] = [];
  for (const match of strippedText.matchAll(IMPORT_SPECIFIER_PATTERN,)) {
    /**
     Named capture groups of this pattern match.
     */
    const {
      specifier,
      sideEffect,
    } = match.groups ?? {};
    /**
     Chosen specifier text.
     */
    const chosen = specifier ?? sideEffect;
    if (chosen !== undefined)
      specifiers.push(chosen,);
  }
  return specifiers;
}

/**
 Reads the source entry file a package exports as `./ts`.

 @param packageDirectory - package folder holding `package.json`

 @returns `/ts` entry file path, or {@link NO_PACKAGE_SOURCE_ENTRY} for a
   package published as built JavaScript only
 */
async function packageSourceEntry(
  packageDirectory: string,
): Promise<string | typeof NO_PACKAGE_SOURCE_ENTRY> {
  /**
   Parsed package manifest.
   */
  const manifest: unknown = JSON.parse(await readFile(
    join(
      packageDirectory,
      'package.json',
    ),
    'utf8',
  ),);
  if (!isUnknownRecord(manifest,))
    return NO_PACKAGE_SOURCE_ENTRY;
  /**
   Package exports map.
   */
  const { exports, } = manifest;
  if (!isUnknownRecord(exports,))
    return NO_PACKAGE_SOURCE_ENTRY;
  /**
   Declaration of the `/ts` subpath export.
   */
  const tsExport = exports['./ts'];
  /**
   Raw file target of that export.
   */
  const target = (typeof tsExport) === 'string'
    ? tsExport
    : (isUnknownRecord(tsExport,))
      ? tsExport.default ?? tsExport.import
      : undefined;
  if ((typeof target) !== 'string')
    return NO_PACKAGE_SOURCE_ENTRY;
  /**
   Absolute path of the `/ts` entry file.
   */
  const entryPath = resolve(
    packageDirectory,
    target,
  );
  return await isFile(entryPath,) ? entryPath : NO_PACKAGE_SOURCE_ENTRY;
}

//endregion Resolution

//region Graph walk

/**
 Collects bare package names from a module graph, queueing local relative
 imports as it goes.

 @param entryFile - entry file to start reading

 @param packageDirectory - package folder that must contain the graph

 @param visited - files already read from the graph

 @param names - collected bare package names

 @param seenNames - names already added to `names`

 @throws RecordingEnvironmentError when a relative import resolves to no file
 */
async function walkModuleGraph({
  entryFile,
  packageDirectory,
  visited,
  names,
  seenNames,
}: {
  readonly entryFile: string;
  readonly packageDirectory: string;
  readonly visited: Set<string>;
  readonly names: string[];
  readonly seenNames: Set<string>;
},): Promise<void> {
  /**
   Module files still to read, starting from the entry.
   */
  const pending: string[] = [entryFile,];
  /* oxlint-disable eslint/no-await-in-loop -- walks module graph files in discovery order. */
  while (pending.length > 0) {
    /**
     File being read.
     */
    const file = pending.shift();
    if ((file === undefined) || visited.has(file))
      continue;
    visited.add(file,);
    /**
     Stripped source text of the current file.
     */
    const stripped = stripSourceComments(await readFile(
      file,
      'utf8',
    ),);
    for (const specifier of importSpecifiersInText(stripped,)) {
      if (specifier.startsWith('.',)) {
        /**
         Resolved target of the relative import.
         */
        const target = await resolveRelativeImport({
          fromFile: file,
          specifier,
        },);
        if (target === RELATIVE_IMPORT_NOT_FOUND) {
          throw new RecordingEnvironmentError(
            `cannot resolve relative import "${specifier}" from ${file}`,
          );
        }
        /**
         Whether the target stayed inside the package folder.
         */
        const inside = relative(
          packageDirectory,
          target,
        );
        if (inside.startsWith('..',))
          throw new RecordingEnvironmentError(
            `relative import "${specifier}" from ${file} leaves package folder ${packageDirectory}`,
          );
        pending.push(target,);
        continue;
      }
      if (specifier.startsWith('#',))
        continue;
      for (const name of barePackageNamesInModuleText(`import "${specifier}";`,)) {
        if (seenNames.has(name))
          continue;
        seenNames.add(name,);
        names.push(name,);
      }
    }
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Reads the bare package imports of the TypeScript source graph a package loads
 from its `/ts` entry.

 @param packageDirectory - package folder to scan

 @returns unique bare package names in discovery order

 @example
 ```ts
 await sourcePackageImports('/workspace/package/logger/core');
 ```
 */
export async function sourcePackageImports(
  packageDirectory: string,
): Promise<readonly string[]> {
  /**
   Package's `/ts` entry file, absent for a built-JavaScript-only package.
   */
  const entryFile = await packageSourceEntry(packageDirectory,);
  if (entryFile === NO_PACKAGE_SOURCE_ENTRY)
    return [];
  /**
   Unique imported package names in discovery order.
   */
  const names: string[] = [];
  /**
   Set of names already added.
   */
  const seenNames = new Set<string>();
  /**
   Files already read from the graph.
   */
  const visited = new Set<string>();
  await walkModuleGraph({
    entryFile,
    packageDirectory,
    visited,
    names,
    seenNames,
  },);
  return names;
}

/**
 Reads the bare package imports of a CLI's TypeScript entry graph.

 @param cliSourcePath - TypeScript entry path

 @returns unique bare package names in discovery order

 @example
 ```ts
 await cliEntryPackageImports('package/demo/src/index.ts');
 ```
 */
export async function cliEntryPackageImports(
  cliSourcePath: string,
): Promise<readonly string[]> {
  /**
   Absolute path of the CLI entry file.
   */
  const entryFile = resolve(cliSourcePath,);
  /**
   Package folder owning the CLI entry.
   */
  const packageDirectory = await packageDirectoryOf(entryFile,);
  /**
   Unique imported package names in discovery order.
   */
  const names: string[] = [];
  /**
   Set of names already added.
   */
  const seenNames = new Set<string>();
  /**
   Files already read from the graph.
   */
  const visited = new Set<string>();
  await walkModuleGraph({
    entryFile,
    packageDirectory,
    visited,
    names,
    seenNames,
  },);
  return names;
}

//endregion Graph walk
