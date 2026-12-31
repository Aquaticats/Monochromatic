import { isolateTestFileEnvironment, } from './isolated-home-of-a-test-file.ts';
import { redirectLogScratch, } from './log-scratch.ts';
import { markTheProcessOfATestFile, } from './mark-the-process-of-a-test-file.ts';

// First statement of the entry: the test file's later imports and the logger see the isolated environment.
isolateTestFileEnvironment();
// The logger resolves its file sink destination only on the first record, so redirecting here still lands every
// record in per-run scratch even though the imports above evaluated first.
redirectLogScratch();
// Marked as the entry loads, so a process the file starts before its first suite runs stays quiet too.
markTheProcessOfATestFile();

export {
  realHomePath,
  realRuntimeDirectory,
  realSearchPath,
} from './isolated-home-of-a-test-file.ts';

export { RUNTIME_KEY, } from './async-failure-runtime-key.ts';

export { caught, } from './caught.ts';
export {
  extractAssertionExpression,
  extractLocationSubstring,
  isIntegerString,
  readAssertionSites,
  formatErrorDeep,
  formatFailure,
} from '@monochromatic-dev/test-harness-core-diagnostic/ts';
export type { AssertionSite, } from '@monochromatic-dev/test-harness-core-diagnostic/ts';

export {
  NeedAbsentError,
  testWithItsNeeds,
} from './fail-or-skip-a-test-whose-need-is-absent.ts';
export type {
  Lack,
  NeedProbe,
} from './fail-or-skip-a-test-whose-need-is-absent.ts';

export { describe, } from './describe.ts';
export type {
  DescribeChild,
  DescribeOptions,
  DescribeResult,
} from './describe.ts';

/**
 Cases a suite runs at once when neither it nor any suite around it sets
 `concurrency`. Exported so a file that gathers its suites under one
 sequential root can hand each suite back the width it ran at alone.
 */
export { DEFAULT_CONCURRENCY, } from './descriptor.ts';
export type { TestDescriptor, } from './descriptor.ts';

export { it, } from './it.ts';
export type {
  ItOptions,
  ItResult,
  TestContext,
} from './it.ts';

export {
  createScopedExpect,
  expect,
  expectTypeOf,
} from '@monochromatic-dev/test-harness-core-expect/ts';
export type {
  AssertionTracker,
  AsyncMatcherSet,
  ExpectResult,
  MatcherSet,
  ScopedExpect,
} from '@monochromatic-dev/test-harness-core-expect/ts';

export {
  TimeAgainstControlError,
  TimeAgainstControlInputError,
} from '@monochromatic-dev/test-harness-core-expect/ts';
export type {
  TimeAgainstControl,
  TimeAgainstControlRequest,
  TurnOfASide,
} from '@monochromatic-dev/test-harness-core-expect/ts';
export { expectWithinTimesOfControl, } from './time-against-control-with-report.ts';

export {
  diskWorkLines,
  DiskWorkError,
  DiskWorkInputError,
  expectDiskWorkWithin,
} from '@monochromatic-dev/test-harness-core-expect/ts';
export type {
  DiskWork,
  DiskWorkRequest,
  KindOfWork,
  WorkAllowed,
  WorkOnAPath,
} from '@monochromatic-dev/test-harness-core-expect/ts';

export type { DisposableSandbox, } from '@monochromatic-dev/test-harness-core-sandbox/ts';
