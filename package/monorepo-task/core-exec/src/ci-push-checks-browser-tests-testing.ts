/**
 The testing seam of the browser tests check: the readers and rules its unit tests import from the build.

 @module
 */

export {
  BROWSER_SUITE_MILLISECONDS,
  DEFAULT_BROWSER_SUITE_MILLISECONDS,
} from './ci-push-checks-browser-tests-times.data.ts';
export {
  browserRunRedReasonOf,
  browserRunReportOf,
} from './ci-push-checks-browser-tests-report.ts';
export {
  BROWSER_TEST_KIND,
  END_TO_END_TEST_KIND,
  PLAYWRIGHT_TEST_KINDS,
  playwrightTestRunsOf,
} from './ci-push-checks-browser-tests-kinds.ts';
export {
  BROWSER_TESTS_CHECK_ID,
  BROWSER_TESTS_SHARED_INPUT_PATTERNS,
  decideBrowserTestsCheck,
} from './ci-push-checks-browser-tests-check.ts';
export {
  browserSuiteOf,
  browserTestWordsOf,
} from './ci-push-checks-browser-tests-task.ts';
export { testBrowserSuites, } from './ci-push-checks-browser-tests-run.ts';
export {
  BROWSER_TESTS_SHARD_TARGET_MILLISECONDS,
  browserTestsShardCountOf,
  browserTestsShardFoldersOf,
  browserTestsShardMatrixOf,
} from './ci-push-checks-browser-tests-shards.ts';
export {
  browserSuitesOf,
  harnessRoutesOf,
  pageFoldersOf,
} from './ci-push-checks-browser-tests-suite-needs.ts';
export { packageInputsOf, } from './ci-push-checks-chooser-package-inputs.ts';
