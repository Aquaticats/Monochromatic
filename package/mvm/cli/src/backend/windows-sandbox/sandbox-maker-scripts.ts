/**
 PowerShell scripts that end a cut-off create's maker task and process, and
 remove its attempt folder.

 @module
 */

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  hostPathJoin,
  MAKER_FILE,
  SANDBOX_END_MAKER_MARKER,
  SANDBOX_REMOVE_FOLDER_MARKER,
} from './power-shell.ts';

//region Constants

/**
 Longest clean-up waits for the maker task's process to end, in milliseconds.
 */
const MAKER_WAIT_MS = 10_000;

//endregion Constants

//region Ending the maker task

/**
 PowerShell that stops and unregisters the attempt's task, then ends the maker
 process named by `maker.json` or waits until it is gone, matching its start
 time so a reused process number is left alone.

 @param folder - attempt folder on the host

 @param taskName - temporary task name of the attempt

 @returns PowerShell script text

 @example
 ```ts
 endMakerScript({
   folder: String.raw`C:\ProgramData\mvm\sb-1`,
   taskName: 'mvm-sbx-attempt-1',
 });
 ```
 */
export function endMakerScript({
  folder,
  taskName,
}: {
  readonly folder: string;
  readonly taskName: string;
},): string {
  /**
   Quoted task name.
   */
  const name = powerShellQuote(taskName,);
  /**
   Payload line the stand-in connection reads.
   */
  const payload = Buffer.from(JSON.stringify({
    folder,
    taskName,
  },),)
    .toString('base64',);
  return [
    `${SANDBOX_END_MAKER_MARKER}${payload}`,
    "$ProgressPreference = 'SilentlyContinue'",
    `Stop-ScheduledTask -TaskName ${name} -ErrorAction SilentlyContinue`,
    `Unregister-ScheduledTask -TaskName ${name} -Confirm:$false -ErrorAction SilentlyContinue | Out-Null`,
    `$mvmMakerFile = ${powerShellQuote(hostPathJoin({
      child: MAKER_FILE,
      folder,
    },),)}`,
    'if (Test-Path -LiteralPath $mvmMakerFile) {',
    '  $mvmMaker = Get-Content -LiteralPath $mvmMakerFile -Raw | ConvertFrom-Json',
    `  $mvmDeadline = (Get-Date).AddMilliseconds(${String(MAKER_WAIT_MS,)})`,
    '  while ($true) {',
    '    $mvmProcess = Get-Process -Id $mvmMaker.pid -ErrorAction SilentlyContinue',
    '    if ($null -eq $mvmProcess) { break }',
    `    $mvmStart = $mvmProcess.StartTime.ToUniversalTime().ToString('o')`,
    '    if ($mvmStart -ne $mvmMaker.startTime) { break }',
    '    Stop-Process -Id $mvmMaker.pid -Force -ErrorAction SilentlyContinue',
    "    if ((Get-Date) -ge $mvmDeadline) { Write-Output 'MAKER_LEFT'; exit 0 }",
    '    Start-Sleep -Milliseconds 200',
    '  }',
    '}',
    "Write-Output 'MAKER_GONE'",
  ]
    .join('\n',);
}

//endregion Ending the maker task

//region Removing the attempt folder

/**
 PowerShell that removes one attempt folder and reports whether it is gone.

 @param folder - folder to remove

 @returns PowerShell script text

 @example
 ```ts
 removeFolderScript(String.raw`C:\ProgramData\mvm\sb-1`);
 ```
 */
export function removeFolderScript(folder: string,): string {
  /**
   Payload line the stand-in connection reads.
   */
  const payload = Buffer.from(JSON.stringify({ folder, },),)
    .toString('base64',);
  /**
   Quoted folder.
   */
  const quoted = powerShellQuote(folder,);
  return [
    `${SANDBOX_REMOVE_FOLDER_MARKER}${payload}`,
    "$ProgressPreference = 'SilentlyContinue'",
    `if (Test-Path -LiteralPath ${quoted}) { Remove-Item -LiteralPath ${quoted} -Recurse -Force -ErrorAction SilentlyContinue }`,
    `if (Test-Path -LiteralPath ${quoted}) { Write-Output 'FOLDER_LEFT' } else { Write-Output 'FOLDER_GONE' }`,
  ]
    .join('\n',);
}

//endregion Removing the attempt folder
