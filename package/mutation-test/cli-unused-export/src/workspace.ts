/**
 Workspace package discovery for unused-export analysis.
 
 @example
 ```ts
 const packages = await discoverWorkspacePackages({ workspaceRoot: '/repo' });
 ```
 */

import {
  glob,
  readFile,
  stat,
} from 'node:fs/promises';
import {
  dirname,
  join,
  posix,
} from 'node:path';
import { parse as parseYaml, } from 'yaml';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

//region Logger

/**
 Module logger for workspace discovery.
 */
const l = tagged({ tag: 'unused-export', },);

//endregion Logger

//region Package shape

/**
 One discovered workspace package with its analyzable sources.
 */
export type WorkspacePackage = {
  /**
   Workspace-relative package directory, forward slashes.
   */
  readonly dir: string;
  /**
   Published package name from the manifest.
   */
  readonly name: string;
  /**
   Workspace-relative TypeScript source paths under `src/`.
   */
  readonly sourceFiles: readonly string[];
};

//endregion Package shape

//region Workspace globs

/**
 Workspace manifest file name marking the repository root.
 */
const WORKSPACE_MANIFEST = 'pnpm-workspace.yaml';

/**
 Parses manifest text and names the manifest path when parsing fails.
 
 @param manifestFile - Absolute manifest path included in the error.
 
 @param manifestText - Raw manifest text.
 
 @param parse - Format-specific parser.
 
 @returns Parsed manifest value.
 
 @throws Error naming the manifest path with the parser error as cause.
 */
function parseManifestWithPath({
  manifestFile,
  manifestText,
  parse,
}: Readonly<{
  manifestFile: string;
  manifestText: string;
  parse: (text: string) => unknown;
}>): unknown {
  try {
    return parse(manifestText,);
  }
  catch (error) {
    throw new Error(
      `could not parse ${manifestFile}: ${String(error,)}`,
      { cause: error, },
    );
  }
}

/**
 Finds the nearest directory holding the workspace manifest at or above a
 starting directory.
 
 @param startDirectory - Absolute directory to begin the walk from.
 
 @returns Absolute nearest directory holding `pnpm-workspace.yaml`.
 
 @throws Error when no directory up to the filesystem root holds the manifest.
 
 @example
 ```ts
 const root = findWorkspaceRoot({ startDirectory: process.cwd() });
 ```
 */
export async function findWorkspaceRoot({
  startDirectory,
}: Readonly<{
  startDirectory: string;
}>): Promise<string> {
  /* oxlint-disable eslint/no-await-in-loop -- Walk parents in order until the nearest workspace manifest. */
  for (let current = startDirectory; ;) {
    if (await stat(
      join(
        current,
        WORKSPACE_MANIFEST,
      ),
      { throwIfNoEntry: false, },
    ) !== undefined)
      return current;
    /**
     Parent directory, equal to the current directory at the filesystem root.
     */
    const parent = dirname(current,);
    if (parent === current)
      throw new Error(`no ${WORKSPACE_MANIFEST} in ${startDirectory} or any directory above it`,);
    current = parent;
  }
  /* oxlint-enable eslint/no-await-in-loop */
}

/**
 Reads the pnpm workspace package globs.
 
 @param workspaceRoot - Absolute workspace root holding `pnpm-workspace.yaml`.
 
 @returns Workspace package glob patterns.
 
 @throws Error when the workspace manifest is malformed or carries no
 package globs; parse errors name the manifest path and carry the parser
 error as cause.
 
 @example
 ```ts
 await workspaceGlobs({ workspaceRoot: '/repo' });
 // ['package/*\/*']
 ```
 */
async function workspaceGlobs({
  workspaceRoot,
}: Readonly<{
  workspaceRoot: string;
}>,): Promise<readonly string[]> {
  /**
   Absolute workspace manifest path, named in parse errors.
   */
  const manifestFile = posix.join(
    workspaceRoot,
    WORKSPACE_MANIFEST,
  );
  /**
   Raw workspace manifest text before parsing.
   */
  const manifestText = await readFile(
    manifestFile,
    'utf8',
  );
  /**
   Parsed workspace manifest before shape validation.
   */
  const manifest = parseManifestWithPath({
    manifestFile,
    manifestText,
    parse: parseYaml,
  },);

  if (((typeof manifest) !== 'object') || (manifest === null)
    || (!('packages' in manifest)))
    throw new Error(`pnpm-workspace.yaml under ${workspaceRoot} declares no packages list`,);

  /**
   Raw package globs before element validation.
   */
  const { packages, } = manifest;

  if ((!Array.isArray(packages,)) || (!packages.every(function isString(entry,): entry is string {
    return (typeof entry) === 'string';
  },)))
    throw new Error(`pnpm-workspace.yaml under ${workspaceRoot} packages list is not a string array`,);

  return packages;
}

//endregion Workspace globs

//region Package discovery

/**
 Discovers workspace packages and their TypeScript sources.
 
 Declaration files are excluded; generated `.d.ts` carries no runtime
 exports worth reporting.
 
 @param workspaceRoot - Absolute workspace root holding `pnpm-workspace.yaml`.
 
 @returns Packages sorted by directory.
 
 @throws Error when the workspace manifest is missing or malformed, or
 when a discovered package manifest is malformed or declares no name;
 parse errors name the manifest path and carry the parser error as cause.
 
 @example
 ```ts
 const packages = await discoverWorkspacePackages({ workspaceRoot: '/repo' });
 ```
 */
export async function discoverWorkspacePackages({
  workspaceRoot,
}: Readonly<{
  workspaceRoot: string;
}>,): Promise<readonly WorkspacePackage[]> {
  /**
   Discovery logger tagged with the calling function.
   */
  const dl = tagged({
    tag: discoverWorkspacePackages.name,
    l,
  },);
  /**
   Workspace package glob patterns.
   */
  const globs = await workspaceGlobs({ workspaceRoot, },);
  /**
   Manifest paths matched by every package glob.
   */
  const manifestPaths: string[] = [];

  for await (const entry of glob(
    globs.map(function toManifestGlob(pattern,): string {
      return posix.join(
        pattern,
        'package.json',
      );
    },),
    { cwd: workspaceRoot, },
  ))
    manifestPaths.push(entry,);

  /**
   Discovered packages, unsorted.
   */
  const discovered = await Promise.all(manifestPaths
    .filter(function outsideDependencies(manifestPath,): boolean {
      return !manifestPath.includes('node_modules',);
    },)
    .map(async function toPackage(manifestPath,): Promise<WorkspacePackage> {
      /**
       Workspace-relative package directory.
       */
      const dir = posix.dirname(manifestPath,);
      /**
       Absolute package manifest path, named in parse errors.
       */
      const manifestFile = posix.join(
        workspaceRoot,
        manifestPath,
      );
      /**
       Raw package manifest text before parsing.
       */
      const manifestText = await readFile(
        manifestFile,
        'utf8',
      );
      /**
       Parsed package manifest before name validation.
       */
      const manifest = parseManifestWithPath({
        manifestFile,
        manifestText,
        parse: JSON.parse,
      },);

      if (((typeof manifest) !== 'object') || (manifest === null)
        || (!('name' in manifest))
        || ((typeof manifest.name) !== 'string'))
        throw new Error(`workspace package manifest under ${dir} declares no package name`,);

      dl.debug(`discovered ${dir}`,);

      /**
       Source paths matched under the package's src tree.
       */
      const sourceFiles: string[] = [];

      for await (const sourcePath of glob(
        [
          'src/**/*.ts',
          'src/**/*.tsx',
        ],
        {
          cwd: posix.join(
            workspaceRoot,
            dir,
          ),
        },
      )) {
        if (!sourcePath.endsWith('.d.ts',))
          sourceFiles.push(posix.join(
            dir,
            sourcePath,
          ),);
      }

      return {
        dir,
        name: manifest.name,
        sourceFiles: sourceFiles.toSorted(),
      };
    },),);

  return discovered.toSorted(function byDir(
    a,
    b,
  ): number {
    return a.dir < b.dir ? -1 : 1;
  },);
}

//endregion Package discovery
