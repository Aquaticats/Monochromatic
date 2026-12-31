/**
 PowerShell that answers with one finished sandbox task's exit status and both
 streams and removes its files, and the prefixes of its answer lines.

 @module
 */

import type {
  TaskOutputPaths,
} from './sandbox-operation.ts';
import { powerShellSingleQuoted, } from './power-shell.ts';

//region Constants

/**
 Prefix of the host answer line carrying a finished task's exit status.
 */
export const TASK_STATUS_PREFIX = 'MVM_SBX_STATUS ';

/**
 Prefix of the host answer line carrying a finished task's standard output as base64.
 */
export const TASK_STDOUT_PREFIX = 'MVM_SBX_STDOUT ';

/**
 Prefix of the host answer line carrying a finished task's standard error as base64.
 */
export const TASK_STDERR_PREFIX = 'MVM_SBX_STDERR ';

//endregion Constants

//region Host script

/**
 PowerShell that prints one finished task's exit status and both streams as
 base64 answer lines and then removes its files, when a status file stands.

 @param keepsIdentity - whether the identity file stays, as it does for a start

 @param paths - files the task wrote

 @param scriptPath - task script the host wrote

 @returns PowerShell statements

 @example
 ```ts
 taskAnswerScript({
   keepsIdentity: false,
   paths: {
     identityPath: 'id',
     stderrPath: 'e',
     statusPath: 's',
     stdoutPath: 'o',
   },
   scriptPath: 'task.ps1',
 });
 ```
 */
export function taskAnswerScript({
  keepsIdentity,
  paths,
  scriptPath,
}: {
  readonly keepsIdentity: boolean;
  readonly paths: TaskOutputPaths;
  readonly scriptPath: string;
},): string {
  /**
   Quoted status file path.
   */
  const status = powerShellSingleQuoted(paths.statusPath,);
  /**
   Quoted standard output file path.
   */
  const stdout = powerShellSingleQuoted(paths.stdoutPath,);
  /**
   Quoted standard error file path.
   */
  const stderr = powerShellSingleQuoted(paths.stderrPath,);
  /**
   Quoted paths this script removes after printing the answer.
   */
  const removed = [
    paths.statusPath,
    paths.stderrPath,
    paths.stdoutPath,
    ...(keepsIdentity ? [] : [paths.identityPath,]),
    scriptPath,
  ]
    .map(function quoted(path,) {
      return powerShellSingleQuoted(path,);
    },);
  return [
    `$mvmStatus = ''`,
    `if (Test-Path -LiteralPath ${status}) { $mvmStatus = ([System.IO.File]::ReadAllText(${status})).Trim() }`,
    `if ($mvmStatus -ne '') {`,
    `  $mvmOut = ''`,
    `  if (Test-Path -LiteralPath ${stdout}) { $mvmOut = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${stdout})) }`,
    `  $mvmErr = ''`,
    `  if (Test-Path -LiteralPath ${stderr}) { $mvmErr = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes(${stderr})) }`,
    `  [Console]::Out.WriteLine('${TASK_STATUS_PREFIX}' + $mvmStatus)`,
    `  [Console]::Out.WriteLine('${TASK_STDOUT_PREFIX}' + $mvmOut)`,
    `  [Console]::Out.WriteLine('${TASK_STDERR_PREFIX}' + $mvmErr)`,
    `  foreach ($mvmFile in @(${removed.join(', ',)})) {`,
    `    if (Test-Path -LiteralPath $mvmFile) { Remove-Item -LiteralPath $mvmFile -Force -ErrorAction SilentlyContinue }`,
    `  }`,
    `}`,
  ]
    .join('\n',);
}

//endregion Host script
