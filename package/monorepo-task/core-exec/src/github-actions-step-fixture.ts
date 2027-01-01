/**
 Passes on the exports of `@monochromatic-dev/github-actions-step-test-fixture`.

 The files of `core-exec` that use the disposable runner for tests of the workflow step programs import this file under
 its old name. The runner lives in a package of its own so that a change to it starts only the tests of the part that
 uses it.

 @module
 */

export {
  binstallSource,
  createStepFixture,
  npmSource,
  policyCliSource,
  releaseProgramSource,
  type ArchiveRequest,
  type ArchiveResult,
  type CurlRule,
  type ProgramFile,
  type RunRequest,
  type StepFixture,
  type StepRun,
} from '../../../github-actions-step/test-fixture/src/github-actions-step-fixture.ts';
