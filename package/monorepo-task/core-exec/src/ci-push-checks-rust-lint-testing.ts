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
export {
  decideRustLintCheck,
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
  RUST_LINT_PREREQUISITES,
  type RustLintPrerequisite,
} from './ci-push-checks-rust-lint-job-prerequisites.data.ts';
export {
  lintCrates,
  summaryLinesOfLint,
  type CrateLintOutcome,
} from './ci-push-checks-rust-lint-job-run.ts';
export {
  RUST_LINT_SETUP_MILLISECONDS,
  RUST_LINT_SHARD_TARGET_MILLISECONDS,
  rustLintMillisecondsOf,
  rustLintShardCountOf,
  rustLintShardFoldersOf,
  rustLintShardMatrixOf,
} from './ci-push-checks-rust-lint-shards.ts';
