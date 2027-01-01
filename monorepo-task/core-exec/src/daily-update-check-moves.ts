/**
 Reading what moved in the locks that bear on one package, for the issue that package's failure opens.

 @module
 */

import {
  cargoLockMoves,
  pnpmImporterMoves,
  PNPM_LOCK_FILE,
} from './daily-update-lock-moves.ts';
import type {
  CheckEffects,
  GithubCheckId,
  MoveSource,
} from './daily-update-package-check-types.ts';

/**
 Reads what moved in the locks that bear on one package.

 @param checkEffects - the outside world of the report

 @param check - the check that fails

 @param package - the package folder

 @param commits - the commit before the update and the last commit of the update

 @param shared - moves that bear on every package

 @returns the moves per lock, leaving out locks where nothing moved

 @example
 ```ts
 const moves = await movesFor({ checkEffects, check: 'rust-lint', package: 'package/a/b', commits, shared: [], },);
 ```
 */
export async function movesFor({
  checkEffects,
  check,
  package: folder,
  commits,
  shared,
}: {
  readonly checkEffects: CheckEffects;
  readonly check: GithubCheckId;
  readonly package: string;
  readonly commits: {
    readonly before: string;
    readonly after: string
  };
  readonly shared: readonly MoveSource[];
},): Promise<readonly MoveSource[]> {
  /**
   The lock that holds this package's versions.
   */
  const path = check === 'rust-lint' ? `${folder}/Cargo.lock` : PNPM_LOCK_FILE;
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
      moves: check === 'rust-lint'
        ? cargoLockMoves({
          before,
          after,
        },)
        : pnpmImporterMoves({
          before,
          after,
          importer: folder,
        },),
    },
    ...shared,
  ].filter(function hasMoves(source,) {
    return source.moves
      .length
      > 0;
  },);
}
