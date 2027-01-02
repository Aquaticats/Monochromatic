/**
 Built testing seam for the Rust tests check.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs the programs from source, and nothing imports this seam but the tests beside
 it.

 @module
 */

export {
  CHECK_CATALOGUE,
} from './ci-push-checks-catalogue.ts';
export { manifestGraphOf, } from './ci-push-checks-manifests.ts';
export { publishRedState, } from './ci-push-checks-per-package-step.ts';
export { decideRustTestsCheck, } from './ci-push-checks-rust-tests-decision.ts';
export {
  RUST_TESTS_CHECK_ID,
  selectTestedCrates,
} from './ci-push-checks-rust-tests-check.ts';
export { CRATE_TEST_EXEMPTIONS, } from './ci-push-checks-rust-tests-exemptions.data.ts';
export {
  crateLegNeedsOf,
  prerequisiteTasksOf,
} from './ci-push-checks-rust-tests-leg-needs.ts';
export {
  CRATE_TEST_MILLISECONDS,
  DEFAULT_CRATE_TEST_MILLISECONDS,
} from './ci-push-checks-rust-tests-times.data.ts';
export {
  startOrderOf,
  testCrates,
} from './ci-push-checks-rust-tests-run.ts';
export { cratesAtOnceOf, } from './ci-push-checks-rust-crates-at-once.ts';
export {
  CRATE_TEST_RUNNER_NEEDS,
  FIREFOX_NEED,
  GIT_NEED_MARK,
} from './ci-push-checks-rust-tests-runner-needs.data.ts';
export type { AptSourceUpdateRetryOptions, } from './apt-get-update-of-one-package-source-with-growing-pauses.ts';
export {
  FIREFOX_APT_REPOSITORY_URL,
  FIREFOX_APT_SOURCE_PATH,
  FIREFOX_SIGNING_KEY_FINGERPRINT,
  FIREFOX_SIGNING_KEY_URL,
} from './ci-push-checks-rust-tests-install-firefox.ts';
export {
  GIT_APT_REPOSITORY_URL,
  GIT_SIGNING_KEY_FINGERPRINT,
  GIT_SIGNING_KEY_URL,
} from './ci-push-checks-rust-tests-install-git.ts';
export {
  GIT_PACKAGES_CACHE_FAMILY,
  GIT_PACKAGES_CACHE_FOLDER_VARIABLE,
  GIT_PACKAGES_CHECKSUMS_FILE_NAME,
  gitPackagesCacheKey,
  gitPackagesCacheKeyPrefix,
} from './ci-push-checks-rust-tests-git-packages-cache.ts';
export { isOlderGit, } from './git-releases-compared.ts';
export { stepsNeededBy, } from './ci-push-checks-package-tests-runner-needs.ts';
export { rustTestsSampleOf, } from './ci-push-checks-rust-sample.ts';
export {
  RUST_TESTS_TIMES_FASTER_ON_NAMESPACE,
  rustTestsShardFoldersOf,
  rustTestsShardMatrixOf,
} from './ci-push-checks-rust-tests-shards.ts';
export {
  MOST_NAMESPACE_LEGS,
  namespaceMachineCountOf,
  SECOND_MACHINE_MILLISECONDS,
} from './ci-push-checks-where-the-rust-jobs-run.ts';
export {
  foldersTestedByOtherChecks,
  targetsReaderOf,
  targetsRunBy,
} from './ci-push-checks-rust-tests-other-checks.ts';
export {
  crateTestTaskOf,
  testedCratesOf,
  type TestableCrates,
} from './ci-push-checks-rust-tests-targets.ts';
export {
  btrfsControlFilterOf,
  btrfsSkippedTestsOf,
  withBtrfsControlsOf,
} from './ci-push-checks-rust-tests-btrfs.ts';
export {
  CARGO_NEXTEST_FOLDER,
  CRATE_TEST_RESTARTED_AFTER_LOST_DIGEST,
  cargoNextestSearchPathOf,
  crateFailingLinesOf,
  crateRedReasonOf,
  PANTS_LOST_DIGEST_ANSWER,
  pantsLostADigestBeforeProgramBegan,
  testsRunOf,
  withoutColorCodes,
} from './ci-push-checks-rust-tests-task.ts';
export {
  inspectionRedReasonOf,
  inspectionTasksIn,
  inspectTaskAddressesOf,
  testCrateInspections,
  withInspectionOutcomes,
  type CrateInspectionOutcome,
} from './ci-push-checks-rust-tests-inspections.ts';
export {
  crateWindowTaskIn,
  testCrateWindows,
} from './ci-push-checks-rust-tests-window.ts';
export {
  cachedCompositorVerdictOf,
  compositorFailureOf,
  drawingLinesOf,
  WINDOW_COMPOSITOR_BINARY_PATH,
  WINDOW_COMPOSITOR_BUILD_TASK,
  WINDOW_COMPOSITOR_CACHE_VERIFIED_MARKER,
  type CachedCompositorVerdict,
  type CompositorPreparation,
} from './ci-push-checks-rust-tests-window-compositor.ts';
export {
  clearTestEvidence,
  keepWindowEvidence,
  WINDOW_EVIDENCE_FOLDER,
  WINDOW_EVIDENCE_OF_TESTS_FOLDER,
} from './ci-push-checks-rust-tests-window-evidence.ts';
export {
  windowRedReasonOf,
  withWindowOutcomes,
  type CrateWindowOutcome,
} from './ci-push-checks-rust-tests-window-outcomes.ts';
