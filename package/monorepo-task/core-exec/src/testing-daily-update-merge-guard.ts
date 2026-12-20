/**
 Built testing seam for the daily update's lock-free merge guard: reading a path at a commit, the exact three-way text
 merge, the guard passes, and the merge conflict error.

 This sub-entry exists only so this package's tests exercise bundled code. Every re-exported declaration is internal and
 carries no compatibility promise.

 @module
 */

export {
  mergeThreeTexts,
  readTextAtCommit,
} from './daily-update-merge-git.ts';
export {
  MERGE_CONFLICT,
  mergedTextOf,
  type MergedText,
  type MergeTexts,
} from './daily-update-merge-text.ts';
export {
  MAXIMUM_MERGE_GUARD_ROUNDS,
  MergeConflictError,
  reconcilePathsWithHead,
  repositoryPathsOfSnapshot,
  snapshotAtOneHead,
  uniquePaths,
} from './daily-update-merge-guard.ts';
export {
  changedOwnedPathsAgainstHead,
  restorePathsToHead,
} from './daily-update-merge-restore.ts';
