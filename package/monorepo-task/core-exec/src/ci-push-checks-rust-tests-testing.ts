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
export {
  decideRustTestsCheck,
  RUST_TESTS_CHECK_ID,
  selectTestedCrates,
} from './ci-push-checks-rust-tests-check.ts';
export { CRATE_TEST_EXEMPTIONS, } from './ci-push-checks-rust-tests-exemptions.data.ts';
export {
  crateLegNeedsOf,
  testCrates,
} from './ci-push-checks-rust-tests-run.ts';
export {
  CRATE_TEST_PREREQUISITES,
  CRATE_TEST_RUNNER_NEEDS,
} from './ci-push-checks-rust-tests-runner-needs.data.ts';
export {
  rustTestsShardFoldersOf,
  rustTestsShardMatrixOf,
} from './ci-push-checks-rust-tests-shards.ts';
export {
  addressesRunBy,
  crateTestTaskOf,
  foldersTestedByOtherChecks,
  testedCratesOf,
  type TestableCrates,
} from './ci-push-checks-rust-tests-targets.ts';
export {
  crateFailingLinesOf,
  crateRedReasonOf,
  testsRunOf,
  withoutColorCodes,
} from './ci-push-checks-rust-tests-task.ts';
