/**
 Repository-root search and path-containment predicates used by store
 discovery.

 Repository roots come from `@monochromatic-dev/fs-path-core` markers rather
 than a second walker.

 @module
 */

import {
  isAbsolute,
  relative,
  sep,
} from 'node:path';

import {
  findRoot,
  GIT_REPOSITORY,
  PNPM_WORKSPACE,
} from '@monochromatic-dev/fs-path-core/ts';

//region Constants

/**
 Parent-relative prefix that marks a path outside an ancestor.
 */
const PARENT_PREFIX = `..${sep}`;

/**
 Sentinel returned when no repository root matches the search start.
 */
export const NO_REPOSITORY_ROOT: unique symbol = Symbol(
  'unmatched repository root search above the starting directory',
);

//endregion Constants

//region Predicates

/**
 Whether an ancestor directory contains a candidate path, segment-aware.

 @param ancestor - directory expected to contain the candidate

 @param candidate - path tested against the ancestor

 @returns `true` when candidate equals or sits below ancestor

 @example
 ```ts
 isAncestorOrEqual({ ancestor: '/repo', candidate: '/repo/a' }); // true
 ```
 */
export function isAncestorOrEqual({
  ancestor,
  candidate,
}: {
  readonly ancestor: string;
  readonly candidate: string;
},): boolean {
  if (candidate === ancestor)
    return true;
  /**
   Candidate relative to the ancestor.
   */
  const rest = relative(
    ancestor,
    candidate,
  );
  return (rest !== '..')
    && (!rest.startsWith(PARENT_PREFIX,))
    && (!isAbsolute(rest,));
}

//endregion Predicates

//region Repository roots

/**
 Finds the nearest ancestor that is a Git repository or a pnpm workspace.

 Both markers are probed concurrently; when both match at different depths,
 the deeper root wins, matching "nearest repository root".

 @param cwd - directory to start from

 @returns nearest repository root, or {@link NO_REPOSITORY_ROOT}

 @example
 ```ts
 const root = await findNearestRepositoryRoot({ cwd: process.cwd() });
 ```
 */
export async function findNearestRepositoryRoot({
  cwd,
}: {
  readonly cwd: string;
},): Promise<string | typeof NO_REPOSITORY_ROOT> {
  /**
   Settled results of the two repository-root probes.
   */
  const probes = await Promise.allSettled([
    findRoot({
      cwd,
      marker: GIT_REPOSITORY,
    },),
    findRoot({
      cwd,
      marker: PNPM_WORKSPACE,
    },),
  ],);

  /**
   Roots found by whichever probes succeeded.
   */
  const roots: string[] = [];
  for (const probe of probes) {
    if (probe.status === 'fulfilled')
      roots.push(probe.value,);
  }

  if (roots.length === 0)
    return NO_REPOSITORY_ROOT;

  return roots.reduce(function deeperRoot(
    current: string,
    candidate: string,
  ): string {
    return candidate.length > current.length ? candidate : current;
  },);
}

//endregion Repository roots
