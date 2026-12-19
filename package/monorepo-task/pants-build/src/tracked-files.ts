/**
 Repository paths Git tracks, and whether each is a file or a directory.

 @module
 */

/* oxlint-disable no-restricted-syntax/no-sync -- scoped suppression justified in README.md */
/* oxlint-disable no-restricted-syntax/no-regex -- scoped suppression justified in README.md */
/* oxlint-disable tsdoc/require-example -- scoped suppression justified in README.md */

import {
  spawnSync,
} from 'node:child_process';
import {
  existsSync,
  statSync,
} from 'node:fs';
import {
  join,
} from 'node:path';

//region Reading tracked paths

/**
 Sentinel for a repository root that is not a Git checkout.
 */
export const NOT_A_GIT_CHECKOUT: unique symbol = Symbol('not a Git checkout',);

/**
 Tracked paths from Git, or the sentinel outside a Git checkout.
 */
export type TrackedPaths = ReadonlySet<string> | typeof NOT_A_GIT_CHECKOUT;

/**
 Read the repository-relative paths in a Git checkout's index.

 Outside a Git checkout every file beside the fixture is treated as tracked because the fixture has no ignore state.

 @param repoRoot - absolute repository root

 @returns tracked paths, or {@link NOT_A_GIT_CHECKOUT} outside a Git checkout
 */
export function trackedPathsOf(repoRoot: string,): TrackedPaths {
  if (!existsSync(join(
    repoRoot,
    '.git',
  ),)) {
    return NOT_A_GIT_CHECKOUT;
  }
  /**
   Result of asking Git for the index paths.
   */
  const result = spawnSync(
    'git',
    [
      '-C',
      repoRoot,
      'ls-files',
      '-z',
    ],
    {
      encoding: 'utf8',
      maxBuffer: Number.POSITIVE_INFINITY,
      stdio: [
        'ignore',
        'pipe',
        'ignore',
      ],
    },
  );
  if ((result.status !== 0) || ((typeof result.stdout) !== 'string')) {
    return NOT_A_GIT_CHECKOUT;
  }
  return new Set(result.stdout
    .split('\0',)
    .filter(function nonEmpty(path: string,) {
      return path !== '';
    },),);
}

/**
 Tell whether one repository-relative path is a tracked file, the parent of tracked files, or absent.

 @param repoRoot - absolute repository root

 @param relativePath - repository-relative path, with or without a trailing slash

 @param trackedPaths - tracked paths from {@link trackedPathsOf}, or {@link NOT_A_GIT_CHECKOUT}

 @returns absence sentinel, `file` or `directory`
 */
export function trackedPathKind({
  repoRoot,
  relativePath,
  trackedPaths,
}: {
  readonly repoRoot: string;
  readonly relativePath: string;
  readonly trackedPaths: TrackedPaths;
},): 'absent' | 'file' | 'directory' {
  /**
   Path without edge slashes, for index lookup.
   */
  const normalized = relativePath.replaceAll(
    /^\/+|\/+$/gu,
    '',
  );
  if (trackedPaths === NOT_A_GIT_CHECKOUT) {
    /**
     Absolute path in the fixture.
     */
    const absolute = join(
      repoRoot,
      relativePath,
    );
    if (!existsSync(absolute,)) {
      return 'absent';
    }
    return statSync(absolute,)
      .isDirectory()
      ? 'directory'
      : 'file';
  }
  if (trackedPaths.has(normalized,)) {
    return 'file';
  }
  /**
   Prefix of paths below the directory.
   */
  const prefix = `${normalized}/`;
  for (const path of trackedPaths) {
    if (path.startsWith(prefix,)) {
      return 'directory';
    }
  }
  return 'absent';
}

//endregion Reading tracked paths
