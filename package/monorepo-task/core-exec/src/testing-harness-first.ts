/**
 Built testing seam for the two checks that a package's tests start with an empty home: the import order of TypeScript
 tests, and the line of each Rust test binary.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the checks run from source, and nothing imports this seam but the tests beside it.

 @module
 */

export { rustTestFilesWithoutTheEmptyHomeIn, } from './rust-test-files-take-the-empty-home.ts';
export { unitTestFilesViolatingTheHarnessFirstRuleIn, } from './unit-test-files-load-the-harness-first.ts';
