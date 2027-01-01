/**
 PowerShell programs that start a generation 2 machine on the built disk,
 shut its first-start guest down through PowerShell Direct and finish the base
 disk.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import { HYPERV_WINDOWS_GUEST_USER, } from './windows-base-facts.ts';

/**
 PowerShell that makes and starts a generation 2 Hyper-V machine on the built
 disk alone, then prints `MACHINE_ID <identifier>`.

 @param diskPath - path of the built disk on the host

 @param folder - attempt folder for the machine's files

 @param machineName - name Hyper-V shows for the temporary machine

 @param memoryGiB - memory in gibibytes

 @param vcpus - processor count

 @returns PowerShell statements

 @example
 ```ts
 const script = startWindowsBaseMachineScript({
   diskPath: 'C:\\b\\mvm-windows-work-1\\disk.vhdx',
   folder: 'C:\\b\\mvm-windows-work-1\\machine',
   machineName: 'mvm-windows-base-machine',
   memoryGiB: 4,
   vcpus: 4,
 });
 ```
 */
export function startWindowsBaseMachineScript({
  diskPath,
  folder,
  machineName,
  memoryGiB,
  vcpus,
}: {
  readonly diskPath: string;
  readonly folder: string;
  readonly machineName: string;
  readonly memoryGiB: number;
  readonly vcpus: number;
},): string {
  /**
   Memory word Hyper-V takes.
   */
  const memory = `${String(memoryGiB,)}GB`;
  /**
   Quoted attempt folder.
   */
  const quotedFolder = powerShellSingleQuoted(folder,);
  return [
    '# mvm-windows-machine',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmFolder = ${quotedFolder}`,
    `$mvmOld = @(Get-VM -ErrorAction SilentlyContinue | Where-Object { ($_.Path -eq $mvmFolder) -or $_.Path.StartsWith($mvmFolder + "\\", [StringComparison]::OrdinalIgnoreCase) })`,
    'foreach ($mvmOne in $mvmOld) {',
    '  Write-Output ("MVM_ABOUT: remove machine " + $mvmOne.Name)',
    '  Stop-VM -VM $mvmOne -Force -TurnOff -ErrorAction SilentlyContinue',
    '  Remove-VM -VM $mvmOne -Force -ErrorAction SilentlyContinue',
    '}',
    `if (Test-Path -LiteralPath ${quotedFolder}) { Write-Output ("MVM_ABOUT: delete folder " + ${quotedFolder}); Remove-Item -LiteralPath ${quotedFolder} -Recurse -Force }`,
    'New-Item -ItemType Directory -Force -Path $mvmFolder | Out-Null',
    `$mvmVm = New-VM -Name ${powerShellSingleQuoted(machineName,)} -Generation 2 -MemoryStartupBytes ${memory} -Path $mvmFolder -VHDPath ${powerShellSingleQuoted(diskPath,)}`,
    `Set-VMProcessor -VMName $mvmVm.Name -Count ${String(vcpus,)}`,
    `Set-VMMemory -VMName $mvmVm.Name -DynamicMemoryEnabled $false -StartupBytes ${memory}`,
    'Set-VM -VMName $mvmVm.Name -AutomaticCheckpointsEnabled $false',
    'Set-VMFirmware -VMName $mvmVm.Name -EnableSecureBoot Off',
    'Start-VM -VM $mvmVm',
    'Write-Output ("MACHINE_ID " + $mvmVm.Id.ToString())',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that shuts the first-start guest down through PowerShell Direct,
 with the base's password read from standard input's first line, and waits
 until Hyper-V shows the machine off.

 @param machineId - Hyper-V identifier of the machine

 @param waitSeconds - how long to wait for it to be off

 @returns PowerShell statements

 @example
 ```ts
 const script = shutdownWindowsGuestScript({ machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123', waitSeconds: 180 });
 ```
 */
export function shutdownWindowsGuestScript({
  machineId,
  waitSeconds,
}: {
  readonly machineId: string;
  readonly waitSeconds: number;
},): string {
  return [
    '# mvm-windows-shutdown',
    '$ErrorActionPreference = \'Stop\'',
    '$mvmPw = [Console]::In.ReadLine()',
    '$mvmSec = ConvertTo-SecureString $mvmPw -AsPlainText -Force',
    `$mvmCred = New-Object System.Management.Automation.PSCredential(${powerShellSingleQuoted(HYPERV_WINDOWS_GUEST_USER,)}, $mvmSec)`,
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
    '$mvmSession = New-PSSession -VMId $mvmId -Credential $mvmCred -ErrorAction Stop',
    'try {',
    '  Invoke-Command -Session $mvmSession -ScriptBlock { & shutdown.exe /s /t 0 } -ErrorAction SilentlyContinue | Out-Null',
    '} catch {',
    '}',
    'Remove-PSSession $mvmSession -ErrorAction SilentlyContinue | Out-Null',
    `$mvmDeadline = (Get-Date).AddSeconds(${String(waitSeconds,)})`,
    'while ((Get-Date) -lt $mvmDeadline) {',
    '  $mvmVm = Get-VM -Id $mvmId -ErrorAction SilentlyContinue',
    '  if (($null -eq $mvmVm) -or ($mvmVm.State -eq \'Off\')) { Write-Output \'GUEST_OFF\'; exit 0 }',
    '  Start-Sleep -Milliseconds 1000',
    '}',
    'Write-Output \'SHUTDOWN_WAITING\'',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that removes the temporary machine, moves the built disk to its
 final base path and removes the work folder, printing `BASE_READY <bytes>`.

 @param diskPath - built disk inside the work folder

 @param finalPath - path the base takes once the machine is gone

 @param machineFolder - folder holding the temporary machine's files

 @param workFolder - work folder holding the disk, mounts and answer file

 @returns PowerShell statements

 @example
 ```ts
 const script = finishWindowsBaseScript({
   diskPath: 'C:\\b\\mvm-windows-work-1\\disk.vhdx',
   finalPath: 'C:\\b\\windows-server-2025-eval-20260102T030405Z.vhdx',
   machineFolder: 'C:\\b\\mvm-windows-work-1\\machine',
   workFolder: 'C:\\b\\mvm-windows-work-1',
 });
 ```
 */
export function finishWindowsBaseScript({
  diskPath,
  finalPath,
  machineFolder,
  workFolder,
}: {
  readonly diskPath: string;
  readonly finalPath: string;
  readonly machineFolder: string;
  readonly workFolder: string;
},): string {
  /**
   Quoted machine folder.
   */
  const quotedMachine = powerShellSingleQuoted(machineFolder,);
  return [
    '# mvm-windows-finish',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmFolder = ${quotedMachine}`,
    `$mvmOld = @(Get-VM -ErrorAction SilentlyContinue | Where-Object { ($_.Path -eq $mvmFolder) -or $_.Path.StartsWith($mvmFolder + "\\", [StringComparison]::OrdinalIgnoreCase) })`,
    'foreach ($mvmOne in $mvmOld) {',
    '  Write-Output ("MVM_ABOUT: remove machine " + $mvmOne.Name)',
    '  Stop-VM -VM $mvmOne -Force -TurnOff -ErrorAction SilentlyContinue',
    '  Remove-VM -VM $mvmOne -Force -ErrorAction SilentlyContinue',
    '}',
    `if (Test-Path -LiteralPath ${quotedMachine}) { Write-Output ("MVM_ABOUT: delete folder " + ${quotedMachine}); for ($mvmTry = 0; $mvmTry -lt 40; $mvmTry += 1) { Remove-Item -LiteralPath ${quotedMachine} -Recurse -Force -ErrorAction SilentlyContinue; if (-not (Test-Path -LiteralPath ${quotedMachine})) { break }; Start-Sleep -Milliseconds 500 } }`,
    `if (Test-Path -LiteralPath ${powerShellSingleQuoted(finalPath,)}) { Write-Output ("MVM_ABOUT: delete base disk " + ${powerShellSingleQuoted(finalPath,)}); Remove-Item -LiteralPath ${powerShellSingleQuoted(finalPath,)} -Force }`,
    'for ($mvmTry = 0; $mvmTry -lt 30; $mvmTry += 1) {',
    '  try {',
    `    Move-Item -LiteralPath ${powerShellSingleQuoted(diskPath,)} -Destination ${powerShellSingleQuoted(finalPath,)} -ErrorAction Stop`,
    '    break',
    '  } catch {',
    '    Start-Sleep -Milliseconds 1000',
    '  }',
    '}',
    `if (-not (Test-Path -LiteralPath ${powerShellSingleQuoted(finalPath,)})) { throw 'the built Windows base disk could not be moved out of the work folder' }`,
    `$mvmWork = ${powerShellSingleQuoted(workFolder,)}`,
    'if (Test-Path -LiteralPath $mvmWork) {',
    '  Write-Output ("MVM_ABOUT: delete work folder " + $mvmWork)',
    '  for ($mvmTry = 0; $mvmTry -lt 40; $mvmTry += 1) {',
    '    Remove-Item -LiteralPath $mvmWork -Recurse -Force -ErrorAction SilentlyContinue',
    '    if (-not (Test-Path -LiteralPath $mvmWork)) { break }',
    '    Start-Sleep -Milliseconds 500',
    '  }',
    '}',
    `$mvmSize = (Get-Item -LiteralPath ${powerShellSingleQuoted(finalPath,)}).Length`,
    'Write-Output ("BASE_READY " + $mvmSize)',
    '',
  ]
    .join('\n',);
}
