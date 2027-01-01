/**
 Passes on the exports of `@monochromatic-dev/github-actions-step-test-fixture`'s recording stand-ins.

 The files of `core-exec` that write and read recording stand-ins and run a step program import this file under its old
 name. The stand-ins live in a package of their own so that a change to them starts only the tests of the part that uses
 them.

 @module
 */

export {
  callsOf,
  runStepProgram,
  writeRecorder,
} from '../../../github-actions-step/test-fixture/src/recording-stand-in-programs-fixture.ts';
