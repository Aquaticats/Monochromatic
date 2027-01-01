/**
 Reads the workspace package manifests and the tracked files each manifest owns.

 A file belongs to the nearest ancestor folder holding a tracked `package.json`
 under `package/`, so nested workspace members such as the Fastly Compute app
 own their files rather than the package that contains them.

 @module
 */

import { EXCLUDE_GAMES, } from './ci-repository-paths.ts';
import {
  lstat,
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  sep,
} from 'node:path';

import spawn from 'nano-spawn';

//region Types

/**
 One `package.json` field holding dependency names and specifiers.
 */
export type DependencySpecifiers = Readonly<Record<string, string>>;

/**
 The parts of a workspace package manifest these scans read.
 */
export type PackageManifest = {
  /**
   Manifest package name, absent when the file names none.
   */
  readonly name?: string;
  /**
   Runtime dependency specifiers.
   */
  readonly dependencies: DependencySpecifiers;
  /**
   Development dependency specifiers.
   */
  readonly devDependencies: DependencySpecifiers;
  /**
   Peer dependency specifiers.
   */
  readonly peerDependencies: DependencySpecifiers;
  /**
   Optional dependency specifiers.
   */
  readonly optionalDependencies: DependencySpecifiers;
  /**
   Export map exactly as the manifest writes it.
   */
  readonly exports: unknown;
  /**
   Main entry path, absent when the manifest names none.
   */
  readonly main?: string;
  /**
   Module entry path, absent when the manifest names none.
   */
  readonly module?: string;
};

/**
 One workspace package manifest and the paths of the files it owns.
 */
export type PackageFileSet = {
  /**
   Repository-relative folder of the manifest, such as `package/logger/core`.
   */
  readonly directory: string;
  /**
   Manifest fields the scans read.
   */
  readonly manifest: PackageManifest;
  /**
   Repository-relative paths of the tracked files owned by this manifest, its own `package.json` excluded.
   */
  readonly files: readonly string[];
};

//endregion

//region Manifest reading

/**
 Whether a decoded JSON value is an object with named members.

 @param value - decoded JSON value

 @returns whether member lookup is safe on the value

 @example
 ```ts
 isRecord({ name: 'x' }); // true
 ```
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null);
}

/**
 Keep the string-valued entries of one dependency field.

 @param field - raw JSON value of the field

 @returns dependency names mapped to their written specifiers

 @example
 ```ts
 dependencySpecifiersOf({ chalk: 'catalog:' }); // { chalk: 'catalog:' }
 ```
 */
function dependencySpecifiersOf(field: unknown,): DependencySpecifiers {
  if (!isRecord(field,))
    return {};
  /**
   Dependency names mapped to their written specifiers.
   */
  const specifiers: Record<string, string> = {};
  for (const [name, specifier,] of Object.entries(field,)) {
    if ((typeof specifier) === 'string')
      specifiers[name] = specifier;
  }
  return specifiers;
}

/**
 Read the manifest fields the scans need from a `package.json` text.

 @param path - repository-relative path of the manifest, named when parsing fails

 @param text - text of the manifest

 @returns the parsed fields

 @throws Error when the text is not a JSON object

 @example
 ```ts
 manifestOf({ path: 'package/a/b/package.json', text: '{}' });
 ```
 */
function manifestOf({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): PackageManifest {
  /**
   Value decoded from the manifest text.
   */
  const decoded: unknown = JSON.parse(text,);
  if (!isRecord(decoded,))
    throw new Error(`${path} does not decode to a JSON object`,);
  return {
    ...((typeof decoded.name) === 'string' ? { name: decoded.name, } : {}),
    dependencies: dependencySpecifiersOf(decoded.dependencies,),
    devDependencies: dependencySpecifiersOf(decoded.devDependencies,),
    peerDependencies: dependencySpecifiersOf(decoded.peerDependencies,),
    optionalDependencies: dependencySpecifiersOf(decoded.optionalDependencies,),
    exports: decoded.exports,
    ...((typeof decoded.main) === 'string' ? { main: decoded.main, } : {}),
    ...((typeof decoded.module) === 'string' ? { module: decoded.module, } : {}),
  };
}

//endregion

//region Workspace files

/**
 Every file Git tracks in the worktree, as repository-relative POSIX paths, without the games: CI leaves them out of its
 checkouts while Git still lists them.

 @param repositoryRoot - absolute path of the worktree root

 @returns tracked paths with no directory entries

 @example
 ```ts
 await trackedRepositoryFiles({ repositoryRoot: '/repo' });
 ```
 */
export async function trackedRepositoryFiles({
  repositoryRoot,
}: {
  readonly repositoryRoot: string;
},): Promise<readonly string[]> {
  /**
   Result of the Git listing.
   */
  const listing = await spawn(
    'git',
    [
      'ls-files',
      '-z',
      '--',
      EXCLUDE_GAMES,
    ],
    { cwd: repositoryRoot, },
  );
  return listing.stdout
    .split('\0',)
    .filter(function isNotTrailingEmpty(path,) {
      return path !== '';
    },);
}

/**
 Every folder under `package/` that holds a tracked `package.json`.

 @param trackedFiles - every tracked path

 @returns manifest folder to its path, keyed by POSIX-relative folder

 @example
 ```ts
 trackedManifestPaths({ trackedFiles: ['package/a/b/package.json'] });
 ```
 */
function trackedManifestPaths({
  trackedFiles,
}: {
  readonly trackedFiles: readonly string[];
},): ReadonlyMap<string, string> {
  /**
   Manifest folder to its repository-relative path.
   */
  const manifests = new Map<string, string>();
  for (const path of trackedFiles) {
    if ((!path.startsWith('package/',)) || (!path.endsWith('/package.json',)))
      continue;
    /**
     Folder holding the manifest, with `/` separators.
     */
    const directory = dirname(path,)
      .split(sep,)
      .join('/',);
    manifests.set(
      directory,
      path,
    );
  }
  return manifests;
}

/**
 The manifest folder that owns one tracked path, the nearest ancestor holding a manifest.

 @param path - tracked path

 @param manifestDirectories - folders that hold a tracked manifest

 @returns holder with its `directory` member present when an ancestor owns the path

 @example
 ```ts
 await ownerDirectoryOf({ path: 'package/a/b/src/x.ts', manifestDirectories: new Set(['package/a/b']) });
 ```
 */
function ownerDirectoryOf({
  path,
  manifestDirectories,
}: {
  readonly path: string;
  readonly manifestDirectories: ReadonlySet<string>;
},): { readonly directory?: string } {
  /**
   Candidate folder, starting at the file's own folder.
   */
  const start = dirname(path,)
    .split(sep,)
    .join('/',);
  /**
   Depth-walk state for the ancestor search.
   */
  const state = { directory: start, };
  for (;;) {
    if (manifestDirectories.has(state.directory,))
      return { directory: state.directory, };
    if ((state.directory === 'package') || (state.directory === '.')
      || (state.directory === ''))
      return {};
    state.directory = dirname(state.directory,)
      .split(sep,)
      .join('/',);
  }
}

/**
 Read every workspace package manifest under `package/` and sort the tracked files into the manifest that owns them.

 @param repositoryRoot - absolute path of the worktree root

 @returns one entry per manifest folder, ordered by folder path

 @example
 ```ts
 await trackedPackageFileSets({ repositoryRoot: '/repo' });
 ```
 */
export async function trackedPackageFileSets({
  repositoryRoot,
}: {
  readonly repositoryRoot: string;
},): Promise<readonly PackageFileSet[]> {
  /**
   Every tracked path in the worktree.
   */
  const trackedFiles = await trackedRepositoryFiles({ repositoryRoot, },);
  /**
   Manifest folder to its tracked `package.json` path.
   */
  const manifestPaths = trackedManifestPaths({ trackedFiles, },);
  /**
   Folders that hold a tracked manifest.
   */
  const manifestDirectories = new Set(manifestPaths.keys(),);
  /**
   Owned tracked file paths, keyed by manifest folder.
   */
  const filesByOwner = new Map<string, string[]>();
  for (const directory of manifestDirectories)
    filesByOwner.set(
      directory,
      [],
    );
  /**
   Each tracked path that is a regular file owned by a manifest folder, with that owner.
   */
  const ownedTracked = await Promise.all(trackedFiles
    .filter(function isNotManifest(path,) {
      return !path.endsWith('/package.json',);
    },)
    .map(async function ownerOf(path,): Promise<{
      readonly path: string;
      readonly directory?: string
    }> {
      /**
       Owner of the tracked path, absent when no ancestor holds a manifest.
       */
      const owner = ownerDirectoryOf({
        path,
        manifestDirectories,
      },);
      if ((owner.directory === undefined) || (owner.directory === 'package'))
        return { path, };
      /**
       File information used to keep links and directories out of the read.
       */
      const info = await lstat(
        `${repositoryRoot}/${path}`,
        { throwIfNoEntry: false, },
      );
      if ((info === undefined) || (!info.isFile()))
        return { path, };
      return {
        path,
        directory: owner.directory,
      };
    },),);
  for (const {
    path,
    directory,
  } of ownedTracked) {
    if (directory === undefined)
      continue;
    /**
     Owned file list of the owner folder.
     */
    const owned = filesByOwner.get(directory,);
    if (owned === undefined)
      continue;
    owned.push(path,);
  }
  /**
   Folders holding a manifest, sorted for stable output.
   */
  const directories = [...manifestDirectories,].toSorted();
  /**
   One entry per manifest folder.
   */
  const perDirectory = await Promise.all(directories.map(async function setOf(directory,): Promise<readonly PackageFileSet[]> {
    /**
     Tracked path of this folder's manifest.
     */
    const manifestPath = manifestPaths.get(directory,);
    if (manifestPath === undefined)
      return [];
    /**
     Manifest fields read from the tracked file.
     */
    const manifest = manifestOf({
      path: manifestPath,
      text: await readFile(
        `${repositoryRoot}/${manifestPath}`,
        'utf8',
      ),
    },);
    return [{
      directory,
      manifest,
      files: filesByOwner.get(directory,)
        ?? [],
    },];
  },),);
  return perDirectory.flat();
}

//endregion
