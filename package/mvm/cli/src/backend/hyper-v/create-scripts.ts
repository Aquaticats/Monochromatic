/**
 PowerShell programs that make and start one Hyper-V machine, read their output,
 and end a machine at its deadline.
 */

import {
  makerIdentityFirstActScript,
  powerShellSingleQuoted,
} from './maker-identity.ts';
import { removeDeadlineTaskScript, } from './scheduled-task.ts';

/**
 PowerShell that makes one Linux machine from the read-only base and prints its
 Hyper-V identifier. It writes the maker's own process number and start time
 into the attempt folder as its first act, then makes the child disk, the
 generation 2 machine, attaches the seed, turns checkpoints and Secure Boot off,
 starts the machine and prints `MACHINE_ID <identifier>`.

 @param baseDiskPath - read-only parent disk on the host

 @param diskPath - child disk path on the host

 @param folder - attempt folder on the host

 @param machineName - name Hyper-V shows

 @param memoryGiB - memory in gibibytes

 @param seedPath - cloud-init seed path on the host

 @param vcpus - processor count

 @returns PowerShell statements

 @example
 ```ts
 // Called as shown in the module tests.
 ```
 */
export function createMachineScript({
  baseDiskPath,
  diskPath,
  folder,
  machineName,
  memoryGiB,
  seedPath,
  vcpus,
}: {
  readonly baseDiskPath: string;
  readonly diskPath: string;
  readonly folder: string;
  readonly machineName: string;
  readonly memoryGiB: number;
  readonly seedPath: string;
  readonly vcpus: number;
},): string {
  /**
   Quoted machine name Hyper-V shows, never used to find or end it.
   */
  const quotedName = powerShellSingleQuoted(machineName,);
  /**
   Memory size word PowerShell's Hyper-V cmdlets take.
   */
  const memory = `${String(memoryGiB,)}GB`;
  return [
    makerIdentityFirstActScript({ folder, },),
    '$ErrorActionPreference = \'Stop\'',
    `New-VHD -Path ${powerShellSingleQuoted(diskPath,)} -Differencing -ParentPath ${powerShellSingleQuoted(baseDiskPath,)} | Out-Null`,
    `$mvmVm = New-VM -Name ${quotedName} -MemoryStartupBytes ${memory} -Generation 2 -Path ${powerShellSingleQuoted(folder,)} -VHDPath ${powerShellSingleQuoted(diskPath,)} -SwitchName 'Default Switch'`,
    `Set-VMProcessor -VMName $mvmVm.Name -Count ${  String(vcpus,)}`,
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
 Reads the Hyper-V identifier a create script printed.

 @param stdout - script output

 @returns identifier

 @throws Error when the output names no identifier

 @example
 ```ts
 // Called as shown in the module tests.
 ```
 */
export function parseCreatedMachineId(stdout: string,): string {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('MACHINE_ID ',)) {
      /**
       Identifier after the marker.
       */
      const id = trimmed.slice('MACHINE_ID '.length,)
        .trim();
      if (id !== '')
        return id;
    }
  }
  throw new Error(`the create script printed no machine identifier: ${stdout.trim()}`,);
}

/**
 PowerShell that starts one machine and prints `STARTED <hardware address>`
 once the network adapter has its own address.

 @param machineId - Hyper-V identifier of the machine

 @returns PowerShell statements

 @example
 ```ts
 // Called as shown in the module tests.
 ```
 */
export function startMachineScript({ machineId, }: { readonly machineId: string; },): string {
  return [
    `$mvmVm = Get-VM -Id ${powerShellSingleQuoted(machineId,)}`,
    'Start-VM -VM $mvmVm',
    '$mvmMac = \'\'',
    'for ($mvmTry = 0; $mvmTry -lt 50; $mvmTry += 1) {',
    '  $mvmMac = [string](Get-VMNetworkAdapter -VM $mvmVm).MacAddress',
    '  if (($mvmMac -ne \'\') -and ($mvmMac -ne \'000000000000\')) { break }',
    '  Start-Sleep -Milliseconds 200',
    '}',
    'Write-Output ("STARTED " + $mvmMac)',
  ]
    .join('\n',);
}

/**
 Reads the hardware address the start script printed.

 @param stdout - script output

 @returns hardware address

 @throws Error when the output names no hardware address

 @example
 ```ts
 // Called as shown in the module tests.
 ```
 */
export function parseStartedMachineMac(stdout: string,): string {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('STARTED ',)) {
      /**
       Hardware address after the marker.
       */
      const mac = trimmed.slice('STARTED '.length,)
        .trim();
      if ((mac !== '') && (mac !== '000000000000'))
        return mac;
    }
  }
  throw new Error(`starting the machine printed no hardware address: ${stdout.trim()}`,);
}

/**
 PowerShell a deadline task runs to end one machine by its identifier, remove
 the attempt folder and unregister itself.

 @param folder - attempt folder on the host

 @param machineId - Hyper-V identifier of the machine

 @returns script text

 @example
 ```ts
 // Called as shown in the module tests.
 ```
 */
export function deadlineDestroyScript({
  folder,
  machineId,
}: {
  readonly folder: string;
  readonly machineId: string;
},): string {
  return [
    `param([string]$MachineId = ${powerShellSingleQuoted(machineId,)})`,
    `$mvmFolder = ${powerShellSingleQuoted(folder,)}`,
    'Set-Location -LiteralPath (Split-Path -Parent $mvmFolder)',
    '$ErrorActionPreference = \'SilentlyContinue\'',
    'for ($mvmTry = 0; $mvmTry -lt 40; $mvmTry += 1) {',
    '  $mvmTaskVm = Get-VM -Id $MachineId -ErrorAction SilentlyContinue',
    '  if ($null -eq $mvmTaskVm) { break }',
    '  Stop-VM -VM $mvmTaskVm -Force -TurnOff -ErrorAction SilentlyContinue',
    '  Remove-VM -VM $mvmTaskVm -Force -ErrorAction SilentlyContinue',
    '  Start-Sleep -Milliseconds 500',
    '}',
    removeDeadlineTaskScript({ machineId, },),
    'for ($mvmTry = 0; $mvmTry -lt 40; $mvmTry += 1) {',
    '  if (-not (Test-Path -LiteralPath $mvmFolder)) { break }',
    '  Remove-Item -LiteralPath $mvmFolder -Recurse -Force -ErrorAction SilentlyContinue',
    '  if (Test-Path -LiteralPath $mvmFolder) { Start-Sleep -Milliseconds 500 }',
    '}',
    '',
  ]
    .join('\n',);
}
