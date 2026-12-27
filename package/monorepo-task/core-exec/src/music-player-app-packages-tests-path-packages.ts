/**
 The packages the desktop app is built from, read from its Cargo metadata, and the repository packages whose own
 artifacts a cache trim removes.

 `cargo metadata --filter-platform` already lists in `packages` only the packages the app reaches for that target,
 development dependencies included; Cargo filters the list through the resolve graph in
 `src/ops/cargo_metadata.rs` (`build_resolve_graph`). So the repository packages named there are the list.

 @module
 */

import {
  dirname,
  isAbsolute,
  relative,
  sep,
} from 'node:path';

import {
  APP_FOLDER,
  NOT_A_PACKAGE,
  NOT_AN_OBJECT,
  metadataPackageOf,
  objectOf,
} from './music-player-app-packages-tests-metadata.ts';

/**
 What {@link repoFolderOfManifest} answers for a manifest outside the repository.
 */
export const OUTSIDE_REPOSITORY: unique symbol = Symbol('manifest whose folder lies outside the repository checkout',);

/**
 One Cargo package the app's metadata names inside this repository.
 */
export type AppPathPackage = {
  /**
   The package name as Cargo writes it.
   */
  readonly name: string;
  /**
   The package's folder from the repository root, with forward slashes.
   */
  readonly folder: string;
  /**
   The package's manifest path as Cargo printed it.
   */
  readonly manifestPath: string;
  /**
   The package's target names as Cargo writes them.
   */
  readonly targetNames: readonly string[];
};

/**
 One repository package's names as the metadata holds them.
 */
export type RepositoryPackageNames = {
  /**
   The package name as Cargo writes it.
   */
  readonly name: string;
  /**
   The package's target names as Cargo writes them.
   */
  readonly targetNames: readonly string[];
};

/**
 Normalizes a path to forward slashes.

 @param path - Path text

 @returns The same text with forward slashes

 @example
 ```ts
 const folder = forwardSlashesOf('package\\a\\b');
 ```
 */
function forwardSlashesOf(path: string,): string {
  return path.split(sep,)
    .join('/',)
    .replaceAll(
    '\\',
    '/',
    );
}

/**
 A repository-relative folder for a manifest path, or nothing when it lies outside the repository.

 @param manifestPath - Path Cargo printed

 @param repoRoot - Checkout root

 @returns The folder with forward slashes, or {@link OUTSIDE_REPOSITORY}

 @example
 ```ts
 const folder = repoFolderOfManifest({ manifestPath, repoRoot });
 ```
 */
export function repoFolderOfManifest({
  manifestPath,
  repoRoot,
}: {
  readonly manifestPath: string;
  readonly repoRoot: string;
},): string | typeof OUTSIDE_REPOSITORY {
  /**
   The manifest's folder with forward slashes.
   */
  const manifestFolder = dirname(forwardSlashesOf(manifestPath,),);
  /**
   The folder from the checkout root.
   */
  const folder = forwardSlashesOf(relative(
    forwardSlashesOf(repoRoot,),
    manifestFolder,
  ),);
  if ((folder === '') || (folder === '.')
    || isAbsolute(folder,)
    || (folder === '..')
    || folder.startsWith('../',))
    return OUTSIDE_REPOSITORY;
  return folder;
}

/**
 The packages the desktop app is built from, read from its Cargo metadata: every repository package the metadata names
 for the target of the run, development dependencies included, without the app itself.

 @param metadata - Parsed `cargo metadata` document

 @param repoRoot - Checkout root

 @returns The packages in folder order

 @throws {@link Error} When the document holds no packages list

 @example
 ```ts
 const packages = appPathPackagesOf({ metadata, repoRoot: process.cwd() });
 ```
 */
export function appPathPackagesOf({
  metadata,
  repoRoot,
}: {
  readonly metadata: unknown;
  readonly repoRoot: string;
},): readonly AppPathPackage[] {
  /**
   The metadata document as an object.
   */
  const document = objectOf(metadata,);
  if (document === NOT_AN_OBJECT)
    throw new Error('cargo metadata printed no metadata object',);
  /**
   The packages list.
   */
  const packagesList: unknown = Reflect.get(
    document,
    'packages',
  );
  if (!Array.isArray(packagesList,))
    throw new Error('cargo metadata printed no packages list',);
  /**
   The repository packages found so far.
   */
  const reached: AppPathPackage[] = [];
  for (const entry of packagesList) {
    /**
     One package's fields.
     */
    const packageEntry = metadataPackageOf(entry,);
    if (packageEntry === NOT_A_PACKAGE)
      continue;
    /**
     Its folder inside the repository, or nothing for a package outside it.
     */
    const folder = repoFolderOfManifest({
      manifestPath: packageEntry.manifestPath,
      repoRoot,
    },);
    if ((folder === OUTSIDE_REPOSITORY) || (folder === APP_FOLDER))
      continue;
    reached.push({
      name: packageEntry.name,
      folder,
      manifestPath: packageEntry.manifestPath,
      targetNames: packageEntry.targetNames,
    },);
  }
  return reached.toSorted(function byFolder(
    left: AppPathPackage,
    right: AppPathPackage,
  ): number {
    if (left.folder < right.folder)
      return -1;
    if (left.folder > right.folder)
      return 1;
    return 0;
  },);
}

/**
 Every package in this repository that the app's metadata names, the app included.

 @param metadata - Parsed `cargo metadata` document

 @param repoRoot - Checkout root

 @returns The packages' names and target names

 @throws {@link Error} When the document holds no metadata object or no packages list

 @example
 ```ts
 const packages = repositoryPackageNamesOf({ metadata, repoRoot: process.cwd() });
 ```
 */
export function repositoryPackageNamesOf({
  metadata,
  repoRoot,
}: {
  readonly metadata: unknown;
  readonly repoRoot: string;
},): readonly RepositoryPackageNames[] {
  /**
   The metadata document as an object.
   */
  const document = objectOf(metadata,);
  if (document === NOT_AN_OBJECT)
    throw new Error('cargo metadata printed no metadata object',);
  /**
   The packages list.
   */
  const packagesList: unknown = Reflect.get(
    document,
    'packages',
  );
  if (!Array.isArray(packagesList,))
    throw new Error('cargo metadata printed no packages list',);
  /**
   The repository packages found so far.
   */
  const found: RepositoryPackageNames[] = [];
  for (const entry of packagesList) {
    /**
     One package's fields.
     */
    const packageEntry = metadataPackageOf(entry,);
    if (packageEntry === NOT_A_PACKAGE)
      continue;
    if (repoFolderOfManifest({
      manifestPath: packageEntry.manifestPath,
      repoRoot,
    },) === OUTSIDE_REPOSITORY)
      continue;
    found.push({
      name: packageEntry.name,
      targetNames: packageEntry.targetNames,
    },);
  }
  return found;
}
