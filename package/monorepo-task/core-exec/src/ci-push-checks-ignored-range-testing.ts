/**
 Built testing seam for the range changes the plan ignores: games, version-only manifests and changelogs.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs the plan from source, and nothing imports this seam but the tests beside it.

 @module
 */

export {
  EXCLUDE_GAMES,
  GAME_FILES_GLOB,
} from './ci-repository-paths.ts';
export {
  changedPathsOf,
  treePathsOf,
} from './ci-push-checks-git.ts';
export {
  changedPathsWithoutIgnored,
  ignoredPathsOfAnyCheck,
  ignoredPathsOfCheck,
  ignoredPathsOfRange,
  ignoredRangeChangesOfRange,
  isChangelogPath,
  PACKAGE_VERSION_READING_MANIFESTS_BY_CHECK,
  type IgnoredRangeChanges,
} from './ci-push-checks-ignored-range-changes.ts';
