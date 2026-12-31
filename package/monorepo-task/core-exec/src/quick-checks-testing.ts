/**
 Built testing seam for the quick-checks command.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the command runs from source, and nothing imports this seam but the tests beside it.

 @module
 */

export {
  runQuickChecks,
} from './quick-checks-run.ts';
export {
  rustToolchainVersionChangedOf,
  selectQuickChecks,
} from './quick-checks-selection.ts';
export {
  workflowFolderUnitTestFiles,
} from './quick-checks-workflow-test-files.ts';
export type {
  ChangeView,
  QuickCheck,
  QuickCheckProgramResult,
  RunProgramRequest,
} from './quick-checks-types.ts';
export type { DependencyGraph, } from './ci-push-checks-manifests.ts';
