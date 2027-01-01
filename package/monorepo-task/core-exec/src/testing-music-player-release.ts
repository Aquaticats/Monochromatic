/**
 Built testing seam for the music-player release step programs: the Flatpak repository upload order and signing-key
 match, the platform table, the job matrices, the release files, the shared-input list, the selection rule, the checks
 of a release APK and the release notes, so the package's tests exercise the bundled code the workflow runs.

 A seam of its own rather than a third block in `testing.ts`: that file is at its `eslint/max-lines` budget, and the same
 reason already gave this package `testing-build.ts`. Every name re-exported here is internal and carries no compatibility
 promise.

 @module
 */

export * from './music-player-flatpak-repository-order.ts';
export * from './music-player-flatpak-repository-signing-key.ts';
export * from './music-player-release-platforms.ts';
export * from './music-player-release-selection.ts';
export {
  archiveNameOf,
  type CompositorLockRow,
  compositorRowOf,
  programPathOf,
} from './music-player-desktop-e2e-job-lock.ts';
export {
  failedCheckLines,
  type RunVerdict,
  summaryLineOf,
  verdictOf,
} from './music-player-desktop-e2e-job-verdict.ts';
export * from './music-player-android-job-apk-checks.ts';
export {
  androidComponentsDigest,
  buildToolsVersionOf,
} from './music-player-android-job-lock.ts';
export {
  alpineBranchOf,
  releaseNotes,
  type ReleaseNotesValues,
} from './music-player-release-notes.ts';
export { firstDifference, } from './music-player-release-verify-checksums.ts';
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
} from './music-player-release-action-support.ts';
export { rustcHost, } from './rustc-host.ts';
export { appPathPackagesOf, } from './music-player-app-packages-tests-path-packages.ts';
export { ownArtifactPatternsOf, } from './music-player-app-packages-tests-artifacts.ts';
