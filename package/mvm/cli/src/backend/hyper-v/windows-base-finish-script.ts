/**
 PowerShell that removes the temporary Windows base installation machine and
 moves the installed disk to its final base path.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';

/**
 PowerShell that removes the temporary installation machine, its folder and
 the answer ISO, moves the installed disk to its final base path and prints
 `BASE_READY <bytes>`.

 @param answerIsoPath - path of the answer ISO to remove

 @param diskPath - installation disk inside the attempt folder

 @param finalPath - path the base takes once the machine is gone

 @param folder - attempt folder holding the temporary machine's files

 @returns PowerShell statements

 @example
 ```ts
 const script = finishWindowsBaseScript({
   answerIsoPath: 'C:\\ProgramData\\mvm\\base\\mvm-answer.iso',
   diskPath: 'C:\\ProgramData\\mvm\\base\\mvm-windows-install\\disk.vhdx',
   finalPath: 'C:\\ProgramData\\mvm\\base\\windows-server-2025-eval-20260102T030405Z.vhdx',
   folder: 'C:\\ProgramData\\mvm\\base\\mvm-windows-install',
 });
 ```
 */
export function finishWindowsBaseScript({
  answerIsoPath,
  diskPath,
  finalPath,
  folder,
}: {
  readonly answerIsoPath: string;
  readonly diskPath: string;
  readonly finalPath: string;
  readonly folder: string;
},): string {
  /**
   Quoted attempt folder.
   */
  const quotedFolder = powerShellSingleQuoted(folder,);
  return [
    '# mvm-windows-finish',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmFolder = ${quotedFolder}`,
    String.raw`$mvmOld = @(Get-VM -ErrorAction SilentlyContinue | Where-Object { ($_.Path -eq $mvmFolder) -or $_.Path.StartsWith($mvmFolder + "\", [StringComparison]::OrdinalIgnoreCase) })`,
    'foreach ($mvmOne in $mvmOld) {',
    '  Stop-VM -VM $mvmOne -Force -TurnOff -ErrorAction SilentlyContinue',
    '  Remove-VM -VM $mvmOne -Force -ErrorAction SilentlyContinue',
    '}',
    `if (Test-Path -LiteralPath ${powerShellSingleQuoted(answerIsoPath,)}) { Remove-Item -LiteralPath ${powerShellSingleQuoted(answerIsoPath,)} -Force }`,
    `if (Test-Path -LiteralPath ${powerShellSingleQuoted(finalPath,)}) { Remove-Item -LiteralPath ${powerShellSingleQuoted(finalPath,)} -Force }`,
    'for ($mvmTry = 0; $mvmTry -lt 30; $mvmTry += 1) {',
    '  try {',
    `    Move-Item -LiteralPath ${powerShellSingleQuoted(diskPath,)} -Destination ${powerShellSingleQuoted(finalPath,)} -ErrorAction Stop`,
    '    break',
    '  } catch {',
    '    Start-Sleep -Milliseconds 1000',
    '  }',
    '}',
    `if (-not (Test-Path -LiteralPath ${powerShellSingleQuoted(finalPath,)})) { throw 'the installed Windows base disk could not be moved out of the attempt folder' }`,
    'if (Test-Path -LiteralPath $mvmFolder) {',
    '  for ($mvmTry = 0; $mvmTry -lt 40; $mvmTry += 1) {',
    '    Remove-Item -LiteralPath $mvmFolder -Recurse -Force -ErrorAction SilentlyContinue',
    '    if (-not (Test-Path -LiteralPath $mvmFolder)) { break }',
    '    Start-Sleep -Milliseconds 500',
    '  }',
    '}',
    `$mvmSize = (Get-Item -LiteralPath ${powerShellSingleQuoted(finalPath,)}).Length`,
    'Write-Output ("BASE_READY " + $mvmSize)',
    '',
  ]
    .join('\n',);
}
