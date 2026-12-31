/**
 Built testing seam for the closure rule check.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs the check from source, and nothing imports this seam but the tests beside it.

 @module
 */

export {
  CLOSURE_RECORD_STATE_PREFIX,
  CLOSURE_RUST_CHECK_ID,
  CLOSURE_RUST_MARKER,
  decodeClosureRecordState,
  encodeClosureRecordState,
  isClosurePackageFolder,
  mergeClosureRecordStates,
  type ClosureRecordStateRead,
} from './ci-push-checks-closure-record-state.ts';
export {
  allClosurePackages,
  CLOSURE_SHARED_READ_PATTERNS,
  isClosureSharedReadPath,
  selectClosurePackages,
  type ClosureSelection,
} from './ci-push-checks-closure-package-selection.ts';
export {
  CLOSURE_RUST_SHARED_INPUT_PATTERNS,
  CLOSURE_RUST_TOOL_LOCK_ROWS,
} from './ci-push-checks-closure-rust-inputs.data.ts';
export {
  closureToolLockChangeOfRange,
  closureToolLockChangedOfRange,
  closureToolLockRowsOf,
} from './ci-push-checks-closure-tool-lock.ts';
export {
  decideClosureRustCheck,
  type ClosureDecision,
} from './ci-push-checks-closure-check-decision.ts';
export {
  CLOSURE_MEASURED_PACKAGE_MILLISECONDS,
  CLOSURE_MEASURED_PACKAGE_MILLISECONDS_BY_FOLDER,
} from './ci-push-checks-closure-package-times.data.ts';
export {
  CLOSURE_CUT_FAMILY_SHARED_BUILD_MILLISECONDS,
  CLOSURE_MEASURED_SETUP_MILLISECONDS,
  CLOSURE_SHARD_TARGET_MILLISECONDS,
  CLOSURE_SHARDS_WHILE_MACHINES_ARE_FREE,
  CLOSURE_SHORT_SHARD_TARGET_MILLISECONDS,
  closureFamiliesOf,
  closureFamilyOf,
  closurePackageMillisecondsOf,
  closureShardCountOf,
  closureShardFoldersOf,
  closureShardMatrixOf,
} from './ci-push-checks-closure-shards.ts';
export {
  closureBuildEnvironmentOf,
  closureBuildFamilyOf,
  closureFamilyTargetFolderOf,
  removeClosureBuildFolderOf,
} from './ci-push-checks-closure-build-folder.ts';
export {
  CLOSURE_RULE_CODE,
  closureRunJudgementOf,
  closureRunProblemOf,
  type ClosureCheckPrinter,
  type ClosureProgramAnswer,
  type ClosureProgramRunner,
  type ClosureRunJudgement,
} from './ci-push-checks-closure-packages.ts';
export { closureChangedPackages, } from './ci-push-checks-closure-package-pool.ts';
export {
  systemLibrariesFor,
} from './ci-push-checks-system-libraries.ts';
export {
  CLOSURE_LIBRARY_PATH,
} from './lint-monochromatic-lint-warm.ts';
export {
  closureSampleOf,
  preparedClosureCratesOf,
  preparedClosureFoldersOf,
} from './ci-push-checks-rust-sample.ts';
export {
  CLOSURE_TOOLS_LOCK_ROWS,
  closureToolsRowsDigestOf,
} from './ci-push-checks-closure-tools-stored.ts';
