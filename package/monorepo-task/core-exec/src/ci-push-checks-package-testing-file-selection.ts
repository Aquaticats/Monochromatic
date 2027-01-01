/**
 Built testing seam for the unit test file selection of the package tests check.

 This sub-entry exists only so package tests exercise bundled code. Every re-exported declaration is internal and carries
 no compatibility promise: the workflow runs the programs from source, and nothing imports this seam but the tests beside
 it.

 @module
 */

export {
  builtEntrySourcesOfPackage,
  ROLLDOWN_BROWSER_CONFIG_NAME,
  ROLLDOWN_NODE_CONFIG_NAME,
} from './ci-push-checks-package-tests-built-entries.ts';
export {
  basenameIndexOf,
  builtEntriesByFolderOf,
  mentionedFilesOf,
} from './ci-push-checks-package-tests-mentioned-files.ts';
export {
  decodeTestFileSelections,
  encodeTestFileSelections,
} from './ci-push-checks-package-tests-file-selection-text.ts';
export {
  testFileReachOf,
  testFilesReachingChanged,
  unitTestFilesAmongPaths,
  type PackageTestFileSelection,
  type PackageTestFileSelections,
  type SelectedUnitTestFile,
} from './ci-push-checks-package-tests-file-selection.ts';
export { outcomeOf, } from './ci-push-checks-package-tests-one-package.ts';
