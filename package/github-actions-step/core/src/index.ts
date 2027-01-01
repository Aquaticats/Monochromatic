/**
 The support every workflow step program shares: the runner files a step appends to, running a program with the exit
 status the shell would have given, the lines a step prints, and the Windows program lookup and `cmd.exe` quoting a
 step starts a batch shim through.

 Imports only `node:` modules and sibling files that do, because a step runs right after checkout, before any dependency
 is installed, with the Node the runner provides.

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
} from './github-actions-step-support.ts';
export {
  COMMAND_NOT_FOUND_STATUS,
  runProgram,
  runProgramOrEnd,
  StepExitError,
  type ProgramRequest,
  type ProgramResult,
} from './github-actions-step-support-program.ts';
export {
  escapeWindowsBatchArgument,
  escapeWindowsBatchFile,
} from './github-actions-step-support-windows-quoting.ts';
export {
  windowsProgramLaunch,
  type ProgramLaunch,
} from './github-actions-step-support-windows-program.ts';
