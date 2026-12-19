/**
 The read-only mounts that let a container resolve this checkout's installed packages.

 This repository installs with `storeDir` and `virtualStoreType: global` (`pnpm-workspace.yaml`), so every entry in a
 `node_modules` folder is a symbolic link into one shared store under the home directory, and the package files
 themselves live only in that store. A container that mounts this checkout and nothing else therefore finds links
 whose targets do not exist inside it, and every import of an installed package fails with `ERR_MODULE_NOT_FOUND`
 (measured 2026-11-08T19:18:31-05:00 on the `env-local-json` matrix cell, and again on 2026-11-09; see
 `doc/handover/container-limits-everywhere.md`, section The shared pnpm store inside a container).

 Mounting the store read-only at the absolute path a link resolves to is what makes it resolve: a link is interpreted
 against its own directory, so any other mount point leaves it dangling, and the store needs no write access because
 pnpm, not the container, installs into it. pnpm writes those links relative to the link's own directory
 (`pnpm/crates/fs/src/symlink_dir.rs`, `relative_target_for`), so the path a link resolves to inside a container
 depends on how deep the checkout is mounted: at the host path it is the store as the host spells it, and at a
 shallower path such as `/workspace` the climb passes the container's root and it is the store's home-relative
 spelling under that root ({@link STORE_DIRECTORY_BELOW_CONTAINER_ROOT}). Both are mounted, because one cell may
 mount the checkout either way.

 A container given these mounts also needs `--security-opt label=disable`, for two reasons measured on this host: a
 `:Z` relabel of the store would rewrite the labels of a directory every worktree shares, and an unlabelled read-only
 mount is denied under an enforcing SELinux (`ERR_INVALID_PACKAGE_CONFIG ... permission denied`).
 */

import { realpathSync, } from 'node:fs';
import { homedir, } from 'node:os';
import {
  join,
  posix,
} from 'node:path';

//region Names

/**
 The `storeDir` setting of `pnpm-workspace.yaml`, relative to the home directory, which is where pnpm itself writes the
 links every `node_modules` entry is.

 The workspace file cannot be read here: this module builds `podman run` arguments synchronously, for tasks that start
 containers and for the matrix runner, and this repository bans the synchronous `node:fs` API outside tests. The
 setting is therefore mirrored as this constant, and `pnpm-store-mount.unit.test.ts` reads the workspace file and fails
 when the two disagree.
 */
export const STORE_DIRECTORY_FROM_HOME: string = join(
  '.local',
  'share',
  'pnpm',
  'store',
);

/**
 Resolves symbolic links in an existing home directory synchronously, falling back to the supplied spelling when the
 directory cannot be resolved.

 The mount arguments and their callers are synchronous, so an asynchronous resolution would change this module's
 contract; see `DECISION.synchronous-canonical-home-in-pnpm-store-mount.md`.

 @param home - home directory spelling to resolve

 @returns physical spelling when it resolves, else the given spelling
 */
function canonicalHome(home: string,): string {
  try {
    /* oxlint-disable-next-line no-restricted-syntax/no-sync -- Synchronously resolves the home spelling so pnpmStoreMountArguments keeps its synchronous contract; see DECISION.synchronous-canonical-home-in-pnpm-store-mount.md. */
    return realpathSync(home,);
  }
  catch (error) {
    if (Error.isError(error,) && ('code' in error)
      && ((error.code === 'ENOENT') || (error.code === 'ENOTDIR'))) {
      return home;
    }
    throw error;
  }
}

/**
 The path where the links of a checkout mounted shallower than on the host find the store.

 Every `node_modules` entry is a symbolic link whose target is relative to that entry's own directory: it climbs once
 per folder between the entry and the home directory, then names the store's path from the home directory
 ({@link STORE_DIRECTORY_FROM_HOME}). A container that mounts the checkout at a single folder such as `/workspace` or
 `/work` has fewer folders to climb than the link counts, so the climb runs past the container's root, the kernel keeps
 the root, and the entry resolves to the remaining spelling under that root. The home directory's own name never
 appears: the climb consumes it, which is why this path is the same whatever the container's user is called. A mount
 at some intermediate depth keeps the folders it has and resolves to neither this path nor the host spelling, so the
 helper names only the two shapes the containers here use.

 Spelled with the POSIX rules because it is a path inside a Linux container, never a path of the host this module runs
 on.
 */
export const STORE_DIRECTORY_BELOW_CONTAINER_ROOT: string = posix.join(
  '/',
  STORE_DIRECTORY_FROM_HOME,
);

//endregion Names

//region Mount arguments

/**
 Mount options of one store spelling the checkout's links can name: read-only, at the same absolute path on both
 sides.

 @param directory - absolute store directory, spelled the way the container must see it

 @returns `--volume` and the mount argument

 @example
 ```ts
 const options = mountOptionsOf('/home/user/.local/share/pnpm/store');
 ```
 */
function mountOptionsOf(directory: string,): readonly string[] {
  return [
    '--volume',
    `${directory}:${directory}:ro`,
  ];
}

/**
 Mount options that put the store where a link of a shallower-mounted checkout lands: read-only, under the
 container's root, so the destination differs from the host path it reads.

 @param directory - absolute store directory on the host the container reads from

 @returns `--volume` and the mount argument

 @example
 ```ts
 const options = mountOptionsBelowContainerRoot('/home/user/.local/share/pnpm/store');
 ```
 */
function mountOptionsBelowContainerRoot(directory: string,): readonly string[] {
  return [
    '--volume',
    `${directory}:${STORE_DIRECTORY_BELOW_CONTAINER_ROOT}:ro`,
  ];
}

/**
 The shared store directory, as the container that mounts this checkout must spell it.

 @param home - current user's home directory; taken from the runtime unless a caller supplies one

 @returns absolute store directory the `node_modules` links of this checkout point into

 @example
 ```ts
 const directory = pnpmStoreDirectory({ home: '/home/user' });
 // '/home/user/.local/share/pnpm/store'
 ```
 */
export function pnpmStoreDirectory({
  home = homedir(),
}: {
  readonly home?: string;
} = {},): string {
  return join(
    home,
    STORE_DIRECTORY_FROM_HOME,
  );
}

/**
 The `podman run` options that put the shared store at every path this checkout's links can resolve to, read-only.

 pnpm writes a fresh install's `node_modules` link as a path relative to the link's own directory, so the path it
 resolves to depends on how deep the checkout is mounted. A checkout mounted at its host path sees the store as the host
 spells it; one mounted at a single folder, `/workspace` or `/work`, makes the climb run past the container's root, and
 the link lands on {@link STORE_DIRECTORY_BELOW_CONTAINER_ROOT}. A mount at a third depth resolves to neither, which no
 container here does. On a host whose home directory is reached through a symbolic link the store has a logical and a
 physical spelling, and a link may carry either (`doc/troubleshooting/pnpm-symlinked-store-path.md`), so every distinct
 spelling is mounted as well. The below-root spelling is a path inside a Linux container, which is where the mounts are
 used; no container run starts from a host that spells paths another way.

 @param home - current user's home directory; taken from the runtime unless a caller supplies one

 @param physicalStoreDirectory - physical store spelling; derived from the canonical home directory unless supplied

 @returns `--volume` options, one per distinct store spelling at the same path on both sides, then one that puts the
   store below the container's root

 @example
 ```ts
 const options = pnpmStoreMountArguments({ home: '/home/user' });
 // ['--volume', '/home/user/.local/share/pnpm/store:/home/user/.local/share/pnpm/store:ro',
 //  '--volume', '/home/user/.local/share/pnpm/store:/.local/share/pnpm/store:ro']
 ```
 */
export function pnpmStoreMountArguments({
  home,
  physicalStoreDirectory,
}: {
  readonly home?: string;
  readonly physicalStoreDirectory?: string;
} = {},): readonly string[] {
  /**
   Home directory the mount spells first, from the runtime unless a caller supplies one.
   */
  const resolvedHome = home ?? homedir();
  /**
   Store directory spelled from the home directory, which is where pnpm installs, and where a link lands while the
   checkout keeps its host depth.
   */
  const logicalDirectory = pnpmStoreDirectory({ home: resolvedHome, },);
  /**
   Physical spelling this host installs into, from the canonical home directory unless the caller names one.
   */
  const physicalDirectory = (
    physicalStoreDirectory ?? join(
      canonicalHome(resolvedHome,),
      STORE_DIRECTORY_FROM_HOME,
    )
  ).trim();
  /**
   Every directory to mount, deduplicated so a host whose home is not a symbolic link gets one mount.
   */
  const directories = ((physicalDirectory === '') || (physicalDirectory === logicalDirectory))
    ? [
      logicalDirectory,
    ]
    : [
      logicalDirectory,
      physicalDirectory,
    ];
  /**
   Directory the container reads below its root; the physical spelling where a host gave one, because that is the
   directory this host's store files sit in.
   */
  const readableDirectory = directories.at(-1,) ?? logicalDirectory;

  return [
    ...directories.flatMap(mountOptionsOf,),
    ...mountOptionsBelowContainerRoot(readableDirectory,),
  ];
}

//endregion Mount arguments
