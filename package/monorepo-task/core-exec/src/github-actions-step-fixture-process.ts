/**
 Passes on the exports of `@monochromatic-dev/github-actions-step-test-fixture`'s process helpers.

 The files of `core-exec` that run processes and write files for the disposable runner import this file under its old
 name. The helpers live in a package of their own so that a change to them starts only the tests of the part that uses
 them.

 @module
 */

export {
  collect,
  interpreterLine,
  readIfPresent,
  writeScript,
} from '../../../github-actions-step/test-fixture/src/github-actions-step-fixture-process.ts';
