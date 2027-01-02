/**
 PowerShell that answers with one finished sandbox task's exit status and both
 streams and removes its files, and the prefixes of its answer lines.

 @module
 */

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import type {
  TaskOutputPaths,
} from './sandbox-operation.ts';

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

/**
 Looks at a status file that stands and says nothing yet, before it counts as
 no answer. The write that follows its making takes no measurable time, so the
 looks only bridge a computer that stops the task between the two.
 */
const STATUS_LOOKS = 50;

/**
 Milliseconds between two of those looks.
 */
const STATUS_LOOK_PAUSE_MS = 100;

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
  const status = powerShellQuote(paths.statusPath,);
  /**
   Quoted standard output file path.
   */
  const stdout = powerShellQuote(paths.stdoutPath,);
  /**
   Quoted standard error file path.
   */
  const stderr = powerShellQuote(paths.stderrPath,);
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
      return powerShellQuote(path,);
    },);
  return [
    `$mvmStatus = ''`,
    '# The task makes the file and then writes into it, so for a moment it stands empty or is held by the writer.',
    `for ($mvmLook = 0; ($mvmLook -lt ${String(STATUS_LOOKS,)}) -and ($mvmStatus -eq '') -and (Test-Path -LiteralPath ${status}); $mvmLook++) {`,
    `  if ($mvmLook -gt 0) { Start-Sleep -Milliseconds ${String(STATUS_LOOK_PAUSE_MS,)} }`,
    `  try { $mvmStatus = ([System.IO.File]::ReadAllText(${status})).Trim() } catch { $mvmStatus = '' }`,
    `}`,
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
    '# A file that could not be removed changes nothing about the answer.',
    'exit 0',
  ]
    .join('\n',);
}

//endregion Host script
