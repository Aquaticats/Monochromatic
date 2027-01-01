/**
 Passes on the exports of `@monochromatic-dev/github-actions-step-test-fixture`'s shapes.

 The files of `core-exec` that name the shapes of the disposable runner import this file under its old name. The shapes
 live in a package of their own so that a change to them starts only the tests of the part that uses them.

 @module
 */

export type {
  ArchiveRequest,
  ArchiveResult,
  CurlRule,
  ProgramFile,
  RunRequest,
  StepFixture,
  StepRun,
} from '../../../github-actions-step/test-fixture/src/github-actions-step-fixture-types.ts';
