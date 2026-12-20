/**
 Reading what moved in the locks that bear on one check, for the issue that check's failure opens.

 @module
 */

import { linterMoveSourceFor, } from './daily-update-linter-move.ts';
import {
  cargoLockMoves,
  pnpmImporterMoves,
} from './daily-update-lock-moves.ts';
import type {
  CheckEffects,
  MoveSource,
  PackageCheck,
} from './daily-update-package-check-types.ts';

/**
 Reads what moved in the locks that bear on one check.

 @param checkEffects - the outside world of the checks

 @param check - the newly red check

 @param commits - the commit before the update and the last commit of the update

 @param shared - moves that bear on every check (the repository and machine-global toolchains)

 @returns the moves per lock, leaving out locks where nothing moved

 @example
 ```ts
 const moves = await movesFor({ checkEffects, check, commits, shared: [], },);
 ```
 */
export async function movesFor({
  checkEffects,
  check,
  commits,
  shared,
}: {
  readonly checkEffects: CheckEffects;
  readonly check: PackageCheck;
  readonly commits: {
    readonly before: string;
    readonly after: string
  };
  readonly shared: readonly MoveSource[];
},): Promise<readonly MoveSource[]> {
  /**
   The lock that holds this kind of package's versions.
   */
  const path = check.kind === 'rust' ? `${check.package}/Cargo.lock` : 'pnpm-lock.yaml';
  // The two texts do not depend on each other, so they are read side by side.
  /**
   The lock before and after the update.
   */
  const [before, after,] = await Promise.all([
    checkEffects.fileAt({
      commit: commits.before,
      path,
    },),
    checkEffects.fileAt({
      commit: commits.after,
      path,
    },),
  ],);
  return [
    {
      source: path,
      moves: check.kind === 'rust'
        ? cargoLockMoves({
          before,
          after,
        },)
        : pnpmImporterMoves({
          before,
          after,
          importer: check.package,
        },),
    },
    ...await linterMoveSourceFor({
      check,
      checkEffects,
      commits,
    },),
    ...shared,
  ].filter(function hasMoves(source,) {
    return source.moves
      .length
      > 0;
  },);
}
