/**
 PowerShell programs the Hyper-V dev-tools base bake runs on the Windows host:
 making a temporary machine directly on the copied new base disk, reading its
 state, and measuring the finished base disk.
 */

import { DEFAULT_LINUX_DISK_GIB, } from '../size-request.ts';
import {
  makerIdentityFirstActScript,
  powerShellSingleQuoted,
} from './maker-identity.ts';

//region Constants

/**
 Memory a base bake machine gets, in gibibytes.
 */
export const BASE_BAKE_MEMORY_GIB = 4;

/**
 Processors a base bake machine gets.
 */
export const BASE_BAKE_VCPUS = 4;

//endregion Constants

//region Scripts

/**
 PowerShell that makes the temporary bake machine directly on the new base disk
 copied from an existing base.

 @param sourceBase - existing base disk to copy

 @param basePath - final new base disk path

 @param folder - temporary bake folder

 @param machineName - name Hyper-V shows

 @param seedPath - cloud-init seed ISO path

 @returns PowerShell statements

 @example
 ```ts
 bakeMachineCreateScript({ basePath: 'C:\\b\\new.vhdx', folder: 'C:\\b\\bake', machineName: 'mvm-hv-bake', seedPath: 'C:\\b\\seed.iso', sourceBase: 'C:\\b\\old.vhdx' });
 ```
 */
export function bakeMachineCreateScript({
  basePath,
  folder,
  machineName,
  seedPath,
  sourceBase,
}: {
  readonly basePath: string;
  readonly folder: string;
  readonly machineName: string;
  readonly seedPath: string;
  readonly sourceBase: string;
},): string {
  /**
   Memory size word PowerShell's Hyper-V cmdlets take.
   */
  const memory = `${String(BASE_BAKE_MEMORY_GIB,)}GB`;
  /**
   Disk size word the bake base gets.
   */
  const diskSize = `${String(DEFAULT_LINUX_DISK_GIB,)}GB`;
  return [
    '# mvm-hyper-v-bake-create',
    makerIdentityFirstActScript({ folder, },),
    '$ErrorActionPreference = \'Stop\'',
    `Copy-Item -LiteralPath ${powerShellSingleQuoted(sourceBase,)} -Destination ${powerShellSingleQuoted(basePath,)} -Force`,
    `$mvmDisk = Get-Item -LiteralPath ${powerShellSingleQuoted(basePath,)}`,
    '$mvmDisk.IsReadOnly = $false',
    `Resize-VHD -Path ${powerShellSingleQuoted(basePath,)} -SizeBytes ${diskSize}`,
    `$mvmVm = New-VM -Name ${powerShellSingleQuoted(machineName,)} -MemoryStartupBytes ${memory} -Generation 2 -Path ${powerShellSingleQuoted(folder,)} -VHDPath ${powerShellSingleQuoted(basePath,)} -SwitchName 'Default Switch'`,
    `Set-VMProcessor -VMName $mvmVm.Name -Count ${String(BASE_BAKE_VCPUS,)}`,
    'Set-VMFirmware -VMName $mvmVm.Name -EnableSecureBoot Off',
    `Add-VMDvdDrive -VMName $mvmVm.Name -Path ${powerShellSingleQuoted(seedPath,)}`,
    'Set-VMFirmware -VMName $mvmVm.Name -BootOrder (Get-VMHardDiskDrive -VMName $mvmVm.Name)',
    'Set-VM -VMName $mvmVm.Name -AutomaticCheckpointsEnabled $false',
    `Set-VMMemory -VMName $mvmVm.Name -DynamicMemoryEnabled $false -StartupBytes ${memory}`,
    'Write-Output ("MACHINE_ID " + $mvmVm.Id.ToString())',
  ]
    .join('\n',);
}

/**
 PowerShell that prints one bake machine's state, `OFF` once the guest powered
 off and `GONE` when no such machine stands.

 @param machineId - Hyper-V identifier of the machine

 @returns PowerShell statements

 @example
 ```ts
 bakeMachineStateScript({ machineId: 'id' });
 ```
 */
export function bakeMachineStateScript({ machineId, }: { readonly machineId: string; },): string {
  return [
    '# mvm-hyper-v-bake-state',
    `$mvmVm = Get-VM -Id ${powerShellSingleQuoted(machineId,)} -ErrorAction SilentlyContinue`,
    'if ($null -eq $mvmVm) { Write-Output \'GONE\' } elseif ($mvmVm.State -eq \'Off\') { Write-Output \'OFF\' } else { Write-Output ("STATE " + $mvmVm.State) }',
  ]
    .join('\n',);
}

/**
 PowerShell that prints the length of one base disk on the host.

 @param file - base disk path

 @returns PowerShell statements

 @example
 ```ts
 baseLengthScript({ file: 'C:\\b\\a.vhdx' });
 ```
 */
export function baseLengthScript({ file, }: { readonly file: string; },): string {
  return [
    '# mvm-base-length',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    'Write-Output ((Get-Item -LiteralPath $mvmBaseFile).Length)',
  ]
    .join('\n',);
}

//endregion Scripts
