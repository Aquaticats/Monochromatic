/**
 Built testing seam for the Rust lint check.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs the programs from source, and nothing imports this seam but the tests beside
 it.

 @module
 */

export {
  isRustCrateFolder,
  reachedCratesOf,
  type CrateReach,
} from './ci-push-checks-rust-crates.ts';
export { decideRustLintCheck, } from './ci-push-checks-rust-lint-decision.ts';
export {
  isRustLintCrateFolder,
  RUST_LINT_CHECK_ID,
  RUST_LINT_LEFT_OUT_CRATES,
  RUST_LINT_MARKER,
  rustLintCratesOf,
  rustLintReachOf,
  selectRustLintCrates,
} from './ci-push-checks-rust-lint-check.ts';
export { RUST_LINT_SHARED_INPUT_PATTERNS, } from './ci-push-checks-rust-lint-inputs.data.ts';
export {
  crateLintTargetsOf,
  type CrateLintTargets,
} from './ci-push-checks-rust-lint-job-targets.ts';
export {
  findingsOfOutput,
  problemOfRun,
} from './ci-push-checks-rust-lint-job-findings.ts';
export {
  clippyCommandsFor,
  cratePlacesOf,
  DEFAULT_CLIPPY_COMMAND,
  otherSystemLintsOf,
  otherSystemLintsOfCrate,
  type CratePlace,
  type OtherSystemLint,
} from './ci-push-checks-rust-lint-job-other-systems.ts';
export { readReleasedMacReachOfCheckout, } from './rust-released-mac-checkout.ts';
export {
  excuseKeepsMacReach,
  macRefusalOf,
  RELEASE_REGISTRY_PATH,
  releasedMacReachOf,
  releasedProgramFoldersOf,
  type ReleasedMacReach,
  type ReleasedMacReachEntry,
} from './rust-released-mac-programs.ts';
export { releasedMacClosureOfManifests, } from './rust-released-mac-manifests.ts';
export { releasedMacSelectionOf, } from './rust-released-mac-selection.ts';
export {
  crateSourcePathsOf,
  LINUX_FACTS,
  LINUX_TRIPLE,
  OTHER_SYSTEMS,
  otherSystemPlacesOf,
  type CfgFacts,
  type OtherSystem,
  type OtherSystemPlace,
} from './rust-code-for-other-systems.ts';
export {
  RUST_JOB_PREREQUISITES,
  type RustJobPrerequisite,
} from './ci-push-checks-rust-job-prerequisites.data.ts';
export {
  lintCrates,
  summaryLinesOfLint,
  type CrateLintOutcome,
} from './ci-push-checks-rust-lint-job-run.ts';
export {
  cratesAtOnceOf,
} from './ci-push-checks-rust-crates-at-once.ts';
export { runInBoundedPool, } from './run-in-a-bounded-pool.ts';
export {
  MOST_NAMESPACE_LEGS,
  namespaceMachineCountOf,
  SAVING_THAT_PAYS_MILLISECONDS,
  SECOND_MACHINE_MILLISECONDS,
} from './ci-push-checks-where-the-rust-jobs-run.ts';
export { whichChecksTakeNamespace, } from './ci-push-checks-which-checks-take-namespace.ts';
export { planMachinesOf, } from './ci-push-checks-chooser-machines.ts';
export { rustTestsEndsOf, } from './ci-push-checks-rust-check-ends.ts';
export { PART_LIMIT_MILLISECONDS, } from './ci-push-checks-package-tests-task.ts';
export {
  MEASURED_TIME_STOPPED_WORD,
  reportMeasuredTime,
} from './ci-push-checks-measured-time.ts';
export { rustLintSampleOf, } from './ci-push-checks-rust-sample.ts';
export {
  RUST_LINT_SETUP_MILLISECONDS,
  RUST_LINT_SHARD_TARGET_MILLISECONDS,
  RUST_LINT_TIMES_FASTER_ON_NAMESPACE,
  RUST_LINT_TIMES_LONGER_IN_A_PART_RUN,
  rustLintMillisecondsOf,
  rustLintShardCountOf,
  rustLintShardFoldersOf,
  rustLintShardMatrixOf,
} from './ci-push-checks-rust-lint-shards.ts';
