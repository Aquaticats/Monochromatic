/**
 PowerShell programs that make and start one Hyper-V machine, read their output,
 and end a machine at its deadline.
 */

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { DEFAULT_LINUX_DISK_GIB, } from '../size-request.ts';
import {
  makerIdentityFirstActScript,
} from './maker-identity.ts';
import { removeDeadlineTaskScript, } from './scheduled-task.ts';

/**
 PowerShell that makes one Linux machine from the read-only base and prints its
 Hyper-V identifier. It writes the maker's own process number and start time
 into the attempt folder as its first act, then makes the child disk with the
 default Linux disk size (Hyper-V takes the parent base's size unless
 `-SizeBytes` names a larger one, and the Ubuntu base is 3.5 GB), the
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
 const script = createMachineScript({
   baseDiskPath: 'C:\\ProgramData\\mvm\\base\\ubuntu-26.04-amd64.vhdx',
   diskPath: 'C:\\ProgramData\\mvm\\web-1\\disk.vhdx',
   folder: 'C:\\ProgramData\\mvm\\web-1',
   machineName: 'mvm-web-1',
   memoryGiB: 2,
   seedPath: 'C:\\ProgramData\\mvm\\web-1\\seed.iso',
   vcpus: 2,
 });
 ```
 */
export function createMachineScript({
  baseDiskPath,
  diskPath,
  diskSizeGb = DEFAULT_LINUX_DISK_GIB,
  folder,
  machineName,
  memoryGiB,
  seedPath,
  vcpus,
}: {
  readonly baseDiskPath: string;
  readonly diskPath: string;
  readonly diskSizeGb?: number;
  readonly folder: string;
  readonly machineName: string;
  readonly memoryGiB: number;
  readonly seedPath: string;
  readonly vcpus: number;
},): string {
  /**
   Quoted machine name Hyper-V shows, never used to find or end it.
   */
  const quotedName = powerShellQuote(machineName,);
  /**
   Memory size word PowerShell's Hyper-V cmdlets take.
   */
  const memory = `${String(memoryGiB,)}GB`;
  /**
   Default Linux disk size word Hyper-V's New-VHD takes, read from the shared
   default so every backend gives a machine without a wish the same disk.
   */
  const diskSize = `${String(diskSizeGb,)}GB`;
  return [
    '# mvm-hyper-v-create',
    makerIdentityFirstActScript({ folder, },),
    '$ErrorActionPreference = \'Stop\'',
    `New-VHD -Path ${powerShellQuote(diskPath,)} -Differencing -ParentPath ${powerShellQuote(baseDiskPath,)} -SizeBytes ${diskSize} | Out-Null`,
    `$mvmVm = New-VM -Name ${quotedName} -MemoryStartupBytes ${memory} -Generation 2 -Path ${powerShellQuote(folder,)} -VHDPath ${powerShellQuote(diskPath,)} -SwitchName 'Default Switch'`,
    `Set-VMProcessor -VMName $mvmVm.Name -Count ${  String(vcpus,)}`,
    'Set-VMFirmware -VMName $mvmVm.Name -EnableSecureBoot Off',
    `Add-VMDvdDrive -VMName $mvmVm.Name -Path ${powerShellQuote(seedPath,)}`,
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
 parseCreatedMachineId('MACHINE_ID 7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123\n');
 // '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123'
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
 startMachineScript({ machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123' });
 ```
 */
export function startMachineScript({ machineId, }: { readonly machineId: string; },): string {
  return [
    '# mvm-hyper-v-start',
    `$mvmVm = Get-VM -Id ${powerShellQuote(machineId,)}`,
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
 parseStartedMachineMac('STARTED 00155D0A1B2C\n'); // '00155D0A1B2C'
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
 deadlineDestroyScript({
   folder: 'C:\\ProgramData\\mvm\\web-1',
   machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123',
 });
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
    `param([string]$MachineId = ${powerShellQuote(machineId,)})`,
    `$mvmFolder = ${powerShellQuote(folder,)}`,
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
