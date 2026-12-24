/**
 Built testing seam for the music-player release step programs: the platform table, the job matrices, the release files,
 the shared-input list and the selection rule, so the package's tests exercise the bundled code the workflow runs.

 A seam of its own rather than a third block in `testing.ts`: that file is at its `eslint/max-lines` budget, and the same
 reason already gave this package `testing-build.ts`. Every name re-exported here is internal and carries no compatibility
 promise.

 @module
 */

export * from './music-player-release-platforms.ts';
export * from './music-player-release-selection.ts';
export {
  quotedValueAfter,
  tableNameOf,
} from './ci-push-checks-cargo-tables.ts';
export {
  withoutTrailingLineBreaks,
} from './github-actions-step-support.ts';
export {
  cargoManifestVersion,
  firstLowercaseWord,
  pythonSplitLines,
  rustcHost,
} from './music-player-release-action-support.ts';
