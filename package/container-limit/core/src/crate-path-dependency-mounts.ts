/**
 The container folders and `--volume` arguments that make a Rust crate's path dependencies reachable at the same
 relative place inside a container.

 A Cargo path dependency reaches outside the crate folder, so a container that mounts only the crate folder fails to
 resolve it. A Rust source reaching another crate's file with `#[path = "..."]` or `include!` needs the same mount.
 */

import {
  posix,
  relative,
  resolve,
} from 'node:path';

import {
  folderCovers,
  repositoryPathOf,
  diskCrateRepository,
  inMemoryCrateRepository,
  type CrateRepository,
} from './crate-path-dependency-repository.ts';
import {
  pathDependencyClosureOfCrate,
  pathDependencyFoldersOfCrate,
} from './crate-path-dependency-folders.ts';

export {
  diskCrateRepository,
  inMemoryCrateRepository,
  type CrateRepository,
} from './crate-path-dependency-repository.ts';
export {
  pathDependencyClosureOfCrate,
  pathDependencyFoldersOfCrate,
} from './crate-path-dependency-folders.ts';

/**
 One folder mounted from the host into a container.
 */
export type CrateFolderMount = {
  /**
   Host folder, relative to the repository root, with `/` separators.
   */
  readonly hostFolder: string;
  /**
   Absolute path the folder is mounted at inside the container.
   */
  readonly containerFolder: string;
};

/**
 One path dependency a task does not make reachable at its expected place.
 */
export type MissingPathDependency = {
  /**
   The crate whose build needs the dependency.
   */
  readonly crate: string;
  /**
   The dependency folder the crate reads.
   */
  readonly dependency: string;
  /**
   The absolute path inside the container where Cargo or rustc looks for it.
   */
  readonly expectedContainerFolder: string;
};

/**
 Whether one mount reaches a dependency at the exact place the crate's relative path expects.

 @param dependency - repository-relative dependency folder

 @param expectedContainerFolder - absolute folder the crate reads inside the container

 @param mounts - mounts the task declares

 @returns true when one mount maps the dependency to that container folder
 */
function mountCoversDependency({
  dependency,
  expectedContainerFolder,
  mounts,
}: {
  readonly dependency: string;
  readonly expectedContainerFolder: string;
  readonly mounts: readonly CrateFolderMount[];
},): boolean {
  for (const mount of mounts) {
    /**
     Normalized host folder of the mount.
     */
    const hostFolder = repositoryPathOf(mount.hostFolder,);
    if (!folderCovers({
      ancestor: hostFolder,
      path: dependency,
    },))
      continue;
    /**
     Path below the mounted folder.
     */
    const below = posix.relative(
      hostFolder,
      dependency,
    );
    /**
     Where the mount places the dependency inside the container.
     */
    const mapped = posix.normalize(posix.join(
      mount.containerFolder,
      below,
    ),);
    if (mapped === expectedContainerFolder) return true;
  }
  return false;
}

/**
 Path dependencies of a crate that its container task does not mount where the crate reads them.

 @param crate - repository-relative crate folder

 @param containerCrateFolder - absolute folder the crate is mounted at inside the container

 @param mounts - mounts the task declares

 @param repository - repository files

 @returns each missing dependency with the folder the crate expects

 @example
 ```ts
 const missing = missingPathDependencyMountsForCrate({
   crate: 'package/app',
   containerCrateFolder: '/work',
   mounts: [{ hostFolder: 'package/app', containerFolder: '/work' }],
   repository,
 });
 ```
 */
export function missingPathDependencyMountsForCrate({
  crate: crateInput,
  containerCrateFolder,
  mounts,
  repository,
}: {
  readonly crate: string;
  readonly containerCrateFolder: string;
  readonly mounts: readonly CrateFolderMount[];
  readonly repository: CrateRepository;
},): readonly MissingPathDependency[] {
  /**
   Normalized crate folder.
   */
  const crate = repositoryPathOf(crateInput,);
  if (!repository.hasFile(`${crate}/Cargo.toml`,)) return [];
  /**
   Dependencies the crate reads, transitively.
   */
  const dependencies = pathDependencyClosureOfCrate({
    crate,
    repository,
  },);
  /**
   Dependencies not reached by any mount.
   */
  const missing: MissingPathDependency[] = [];
  for (const dependency of dependencies) {
    /**
     Relative path Cargo or rustc uses from the crate folder.
     */
    const relativeFolder = posix.relative(
      crate,
      dependency,
    );
    /**
     Absolute container path the crate reads.
     */
    const expectedContainerFolder = posix.normalize(posix.join(
      containerCrateFolder,
      relativeFolder,
    ),);
    if (!mountCoversDependency({
      dependency,
      expectedContainerFolder,
      mounts,
    },))
      missing.push({
        crate,
        dependency,
        expectedContainerFolder,
      },);
  }
  return missing;
}

/**
 Volume arguments that mount every path dependency of a crate at the relative place inside its container.

 @param crateFolder - absolute host folder of the crate

 @param containerCrateFolder - absolute folder the crate is mounted at inside the container

 @param repositoryRoot - absolute repository root

 @param mounts - mounts the caller already passes, so covered dependencies get no second mount

 @returns `--volume` arguments, each followed by a host-to-container read-only pair

 @example
 ```ts
 const volumes = pathDependencyVolumeArguments({
   crateFolder: '/repository/package/app',
   containerCrateFolder: '/work',
   repositoryRoot: '/repository',
 });
 ```
 */
export function pathDependencyVolumeArguments({
  crateFolder,
  containerCrateFolder,
  repositoryRoot,
  mounts = [],
}: {
  readonly crateFolder: string;
  readonly containerCrateFolder: string;
  readonly repositoryRoot: string;
  readonly mounts?: readonly CrateFolderMount[];
},): readonly string[] {
  /**
   Repository files read from disk.
   */
  const repository = diskCrateRepository({ root: repositoryRoot, },);
  /**
   Repository-relative crate folder.
   */
  const crate = repositoryPathOf(relative(
    repositoryRoot,
    crateFolder,
  ),);
  if (!repository.hasFile(`${crate}/Cargo.toml`,)) return [];
  /**
   Dependencies missing from the caller's mounts.
   */
  const missing = missingPathDependencyMountsForCrate({
    crate,
    containerCrateFolder,
    mounts,
    repository,
  },);
  /**
   Arguments collected.
   */
  const argumentsList: string[] = [];
  for (const item of missing) {
    argumentsList.push(
      '--volume',
      `${resolve(
        repositoryRoot,
        item.dependency,
      )}:${item.expectedContainerFolder}:ro`,
    );
  }
  return argumentsList;
}
