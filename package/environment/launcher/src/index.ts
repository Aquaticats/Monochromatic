/**
 Computes this repository's environment and runs a program with it or renders
 shell assignments that carry the same environment.

 @module
 */

export {
  EnvironmentDeclarationError,
  findRepositoryRoot,
  PACKAGE_BIN_DIRS_RELATIVE,
  readPackageBinDirs,
  readRepositoryDeclaration,
  readToolEnvironment,
  REPOSITORY_DECLARATION_RELATIVE,
  TOOL_ENVIRONMENT_RELATIVE,
} from './declaration.ts';
export type {
  RepositoryDeclaration,
} from './declaration.ts';
export {
  computeEnvironment,
} from './environment.ts';
export type {
  ComputedEnvironment,
} from './environment.ts';
export {
  runProgram,
} from './exec.ts';
export {
  renderShellOutput,
} from './shell-output.ts';
export type {
  ShellName,
} from './shell-output.ts';
export {
  LauncherUsageError,
  parseLauncherArguments,
  USAGE,
  USAGE_EXIT_CODE,
} from './cli-arguments.ts';
export type {
  LauncherCommand,
} from './cli-arguments.ts';
