/**
 Built testing seam for the harness-first import-order check.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the check runs from source, and nothing imports this seam but the test beside it.

 @module
 */

export { unitTestFilesViolatingTheHarnessFirstRuleIn, } from './unit-test-files-load-the-harness-first.ts';
