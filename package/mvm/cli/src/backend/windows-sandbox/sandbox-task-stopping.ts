/**
 Stopping one sandbox task's own process and the children it left behind, and
 finding and ending every task identity file one machine folder holds.

 @module
 */

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { runHostPowerShell, } from '../hosts/host-powershell.ts';
import {
  SANDBOX_LIST_TASKS_MARKER,
  SANDBOX_STOP_TASK_MARKER,
} from './power-shell.ts';

//region Constants

/**
 Extra time the host call gets for registration and reading files back, in
 milliseconds.
 */
export const TASK_CALL_EXTRA_MS = 30_000;

//endregion Constants

//region Host script

/**
 PowerShell that ends one task's own process and its children when the
 process is the one its identity file names, and ends the children of a gone
 process that began after it and before a reused process number.

 @param identityPath - file the task wrote its process number and start time into

 @returns PowerShell statements
 */
function stopTaskScript(identityPath: string,): string {
  /**
   Quoted identity file path.
   */
  const file = powerShellQuote(identityPath,);
  return [
    SANDBOX_STOP_TASK_MARKER,
    `$mvmTaskFile = ${file}`,
    `if (Test-Path -LiteralPath ${file}) {`,
    `  $mvmTask = Get-Content -LiteralPath ${file} -Raw | ConvertFrom-Json`,
    '  if ($null -ne $mvmTask.pid) {',
    '    $mvmTaskProcess = Get-Process -Id $mvmTask.pid -ErrorAction SilentlyContinue',
    "    if ($null -ne $mvmTaskProcess -and $mvmTaskProcess.StartTime.ToUniversalTime().ToString('o') -eq $mvmTask.startTime) { & taskkill.exe /PID $mvmTask.pid /T /F 2>$null | Out-Null }",
    '    else {',
    '      $mvmTaskStart = [DateTime]::Parse($mvmTask.startTime).ToUniversalTime()',
    '      if ($null -eq $mvmTaskProcess) { $mvmBefore = [DateTime]::MaxValue } else { $mvmBefore = $mvmTaskProcess.StartTime.ToUniversalTime() }',
    '      Get-CimInstance Win32_Process -Filter "ParentProcessId = $($mvmTask.pid)" | ForEach-Object {',
    '        if (($_.CreationDate.ToUniversalTime() -gt $mvmTaskStart) -and ($_.CreationDate.ToUniversalTime() -lt $mvmBefore)) { & taskkill.exe /PID $_.ProcessId /T /F 2>$null | Out-Null }',
    '      }',
    '    }',
    '  }',
    '}',
  ].join('\n',);
}

/**
 PowerShell that lists the task identity files in one machine folder.

 @param folder - machine folder to look in

 @returns PowerShell statements
 */
function listTaskIdentitiesScript(folder: string,): string {
  /**
   Payload line the stand-in connection reads.
   */
  const payload = Buffer.from(JSON.stringify({ folder, },),)
    .toString('base64',);
  return [
    `${SANDBOX_LIST_TASKS_MARKER}${payload}`,
    `if (Test-Path -LiteralPath ${powerShellQuote(folder,)}) { Get-ChildItem -LiteralPath ${powerShellQuote(folder,)} -Filter 'task-*.json' -File -ErrorAction SilentlyContinue | ForEach-Object { $_.FullName } }`,
  ].join('\n',);
}

//endregion Host script

//region Stopping one task

/**
 Stops one task and its children when its process still matches its identity.

 @param alias - SSH alias of the host

 @param identityPath - file the task wrote its process number and start time into

 @returns whether the host ended the task's programs

 @example
 ```ts
 await stopTask({ alias: 'a-host', identityPath: String.raw`C:\ProgramData\mvm\sb-1\task-id.json` });
 ```
 */
export async function stopTask({
  alias,
  identityPath,
}: {
  readonly alias: string;
  readonly identityPath: string;
},): Promise<boolean> {
  /**
   What the stop host call answered.
   */
  const [outcome,] = await Promise.allSettled([
    runHostPowerShell({
      alias,
      deadlineMs: TASK_CALL_EXTRA_MS,
      script: stopTaskScript(identityPath,),
    },),
  ],);
  if (outcome.status !== 'fulfilled')
    return false;
  /**
   Host answer stopping the task.
   */
  const answer = outcome.value;
  return answer.status === 0;
}

/**
 Ends every task whose identity file stands in one machine folder.

 @param alias - SSH alias of the host

 @param folder - machine folder whose task identity files are ended

 @returns whether the folder's tasks could be listed and ended

 @example
 ```ts
 await endSandboxTasks({ alias: 'a-host', folder: String.raw`C:\ProgramData\mvm\sb-1` });
 ```
 */
export async function endSandboxTasks({
  alias,
  folder,
}: {
  readonly alias: string;
  readonly folder: string;
},): Promise<boolean> {
  /**
   What listing the task identity files answered.
   */
  const [listed,] = await Promise.allSettled([
    runHostPowerShell({
      alias,
      deadlineMs: TASK_CALL_EXTRA_MS,
      script: listTaskIdentitiesScript(folder,),
    },),
  ],);
  if (listed.status === 'rejected')
    return false;
  /**
   Host answer listing the identity files.
   */
  const answer = listed.value;
  if (answer.status !== 0)
    return false;
  /**
   Output lines listing the identity files.
   */
  const lines = answer.stdout
    .split('\n',);
  /**
   Trimmed identity path lines.
   */
  const trimmed = lines.map(function trimmedLine(line,) {
    return line.trim();
  },);
  /**
   Identity paths the folder holds.
   */
  const identityPaths = trimmed.filter(function named(line,) {
    return line !== '';
  },);
  /**
   Whether each task in the folder ended.
   */
  const ended = await Promise.all(identityPaths.map(async function endOne(identityPath,) {
    return await stopTask({
      alias,
      identityPath,
    },);
  },),);
  return ended.every(function stoppedTask(ok,) {
    return ok;
  },);
}

//endregion Stopping one task
