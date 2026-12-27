/**
 The packages the desktop app is built from, walked from the app through the Cargo metadata's resolved graph, and the
 repository packages whose own artifacts a cache trim removes.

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
  NOT_TEXT,
  arrayFieldOf,
  metadataPackageOf,
  objectOf,
  textFieldOf,
  type MetadataPackage,
} from './music-player-app-packages-tests-metadata.ts';

/**
 What {@link repoFolderOfManifest} answers for a manifest outside the repository.
 */
export const OUTSIDE_REPOSITORY: unique symbol = Symbol('manifest whose folder lies outside the repository checkout',);

/**
 What the app's root lookup answers when no lookup named the app.
 */
const NO_ROOT: unique symbol = Symbol('metadata document whose lookups named no root package for the desktop app',);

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
 Finds the app's package identifier in the metadata: the graph root, the first workspace member, or the package whose
 manifest is the app.

 @param resolve - The resolved graph object

 @param packagesById - Packages by identifier

 @param workspaceMembers - Workspace member identifiers the document names

 @param repoRoot - Checkout root

 @returns The app's identifier, or {@link NO_ROOT}

 @example
 ```ts
 const rootId = rootPackageIdOf({ resolve, packagesById, workspaceMembers, repoRoot });
 ```
 */
function rootPackageIdOf({
  resolve,
  packagesById,
  workspaceMembers,
  repoRoot,
}: {
  readonly resolve: object;
  readonly packagesById: ReadonlyMap<string, MetadataPackage>;
  readonly workspaceMembers: readonly unknown[];
  readonly repoRoot: string;
},): string | typeof NO_ROOT {
  /**
   The graph root field.
   */
  const rootField = textFieldOf({
    object: resolve,
    key: 'root',
  },);
  if (rootField !== NOT_TEXT)
    return rootField;
  for (const member of workspaceMembers) {
    if ((typeof member) === 'string')
      return member;
  }
  for (const packageEntry of packagesById.values()) {
    if (repoFolderOfManifest({
      manifestPath: packageEntry.manifestPath,
      repoRoot,
    },) === APP_FOLDER)
      return packageEntry.id;
  }
  return NO_ROOT;
}

/**
 The packages the desktop app is built from, read from its Cargo metadata: every repository package the app's
 resolved graph reaches for the target of the run, development dependencies included, without the app itself.

 @param metadata - Parsed `cargo metadata` document

 @param repoRoot - Checkout root

 @returns The packages in folder order

 @throws {@link Error} When the document holds no packages or no resolved graph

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
   Each package by identifier.
   */
  const packagesById = new Map<string, MetadataPackage>();
  for (const entry of packagesList) {
    /**
     One package's fields.
     */
    const packageEntry = metadataPackageOf(entry,);
    if (packageEntry !== NOT_A_PACKAGE)
      packagesById.set(
        packageEntry.id,
        packageEntry,
      );
  }
  /**
   The resolved graph.
   */
  const resolve = objectOf(Reflect.get(
    document,
    'resolve',
  ),);
  if (resolve === NOT_AN_OBJECT)
    throw new Error('cargo metadata printed no resolved graph',);
  /**
   The resolved nodes.
   */
  const nodes = arrayFieldOf({
    object: resolve,
    key: 'nodes',
  },);
  /**
   Each resolved node's dependency identifiers, by node identifier.
   */
  const dependenciesByNode = new Map<string, readonly string[]>();
  for (const nodeValue of nodes) {
    /**
     One node as an object.
     */
    const node = objectOf(nodeValue,);
    if (node === NOT_AN_OBJECT)
      continue;
    /**
     The node's package identifier.
     */
    const id = textFieldOf({
      object: node,
      key: 'id',
    },);
    if (id === NOT_TEXT)
      continue;
    /**
     The dependency identifiers of the node.
     */
    const dependencyIds: string[] = [];
    for (const depValue of arrayFieldOf({
      object: node,
      key: 'deps',
    },)) {
      /**
       One dependency as an object.
       */
      const dep = objectOf(depValue,);
      if (dep === NOT_AN_OBJECT)
        continue;
      /**
       The package identifier it names.
       */
      const pkg = textFieldOf({
        object: dep,
        key: 'pkg',
      },);
      if (pkg !== NOT_TEXT)
        dependencyIds.push(pkg,);
    }
    for (const dependency of arrayFieldOf({
      object: node,
      key: 'dependencies',
    },)) {
      if ((typeof dependency) === 'string')
        dependencyIds.push(dependency,);
    }
    dependenciesByNode.set(
      id,
      dependencyIds,
    );
  }
  /**
   The app's package identifier.
   */
  const rootId = rootPackageIdOf({
    resolve,
    packagesById,
    workspaceMembers: arrayFieldOf({
      object: document,
      key: 'workspace_members',
    },),
    repoRoot,
  },);
  if (rootId === NO_ROOT)
    throw new Error('cargo metadata named no root package for the desktop app',);
  /**
   The identifiers still to visit, starting at the app.
   */
  const pending = [rootId,];
  /**
   Every identifier already visited.
   */
  const visited = new Set<string>();
  /**
   The repository packages the app reaches.
   */
  const reached: AppPathPackage[] = [];
  while (pending.length > 0) {
    /**
     The next identifier in the walk.
     */
    const id = pending.pop();
    if ((id === undefined) || visited.has(id,))
      continue;
    visited.add(id,);
    /**
     The package with this identifier.
     */
    const packageEntry = packagesById.get(id,);
    if (packageEntry === undefined)
      continue;
    /**
     Its folder inside the repository, or nothing for a package outside it.
     */
    const folder = repoFolderOfManifest({
      manifestPath: packageEntry.manifestPath,
      repoRoot,
    },);
    if ((folder !== OUTSIDE_REPOSITORY) && (folder !== APP_FOLDER)) {
      reached.push({
        name: packageEntry.name,
        folder,
        manifestPath: packageEntry.manifestPath,
        targetNames: packageEntry.targetNames,
      },);
    }
    for (const dependencyId of dependenciesByNode.get(id,) ?? [])
      pending.push(dependencyId,);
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
