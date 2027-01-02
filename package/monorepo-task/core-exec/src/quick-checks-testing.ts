/**
 Built testing seam for the quick-checks command.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the command runs from source, and nothing imports this seam but the tests beside it.

 @module
 */

export { checkChangedCargoLockAges, } from './quick-checks-cargo-lock-age.ts';
export { checkNothingNamesAMovedFileAtItsOldPlace, } from './quick-checks-a-moved-file-is-named-nowhere-at-its-old-place.ts';
export { QUICK_CHECKS, } from './quick-checks-table.data.ts';
export type {
  Change,
  Command,
  QuickCheck,
} from './quick-checks-table.data.ts';
export {
  NOT_JUDGED_STATUS,
  runQuickChecks,
  selectQuickChecks,
} from './quick-checks-running.ts';
export type {
  QuickCheckProgramResult,
  QuickCheckResult,
  RunProgram,
  RunProgramRequest,
} from './quick-checks-running.ts';
