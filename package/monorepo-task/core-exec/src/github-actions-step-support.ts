/**
 Passes on the exports of `@monochromatic-dev/github-actions-step-core`.

 The files of `core-exec` that use the workflow step support import this file under its old name. The support lives in a
 package of its own so that a change to it starts only the tests of the part that uses it. Programs of `core-exec` run
 in a job before any dependency is installed, so the package is imported by path rather than by its name, and the
 package's sources import only `node:` modules.

 @module
 */

export {
  annotationDataOf,
  appendToRunnerFile,
  failWith,
  isExecutable,
  jsonAt,
  pathFacts,
  rawJsonText,
  rawJsonTextOrEmpty,
  readJsonFile,
  readTextIfPresent,
  refuseOnStandardOutput,
  requiredEnvironment,
  runStep,
  say,
  sayOnStandardError,
  withoutTrailingLineBreaks,
  type PathFacts,
} from '../../../github-actions-step/core/src/index.ts';
export {
  COMMAND_NOT_FOUND_STATUS,
  runProgram,
  runProgramOrEnd,
  StepExitError,
  type ProgramRequest,
  type ProgramResult,
} from '../../../github-actions-step/core/src/index.ts';
export {
  escapeWindowsBatchArgument,
  escapeWindowsBatchFile,
} from '../../../github-actions-step/core/src/index.ts';
export {
  windowsProgramLaunch,
  type ProgramLaunch,
} from '../../../github-actions-step/core/src/index.ts';
