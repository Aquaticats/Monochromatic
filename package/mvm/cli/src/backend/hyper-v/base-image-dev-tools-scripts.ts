/**
 PowerShell programs the Hyper-V dev-tools base bake runs on the Windows host:
 making a temporary machine directly on the copied new base disk, reading its
 state, measuring the finished base disk, and watching the guest's serial
 console for the bake's result.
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

/**
 Milliseconds one serial read waits before looking at the clock again.
 */
const SERIAL_POLL_MILLISECONDS = 2_000;

/**
 Characters of the log prefix before a line's text.
 */
const LOG_PREFIX_LENGTH = 4;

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

/**
 PowerShell that attaches the bake machine's serial port to a named pipe,
 starts the machine, reads lines until the guest says the bake succeeded or
 failed, and prints the log lines and the result.

 @param machineId - Hyper-V identifier of the machine

 @param pipeName - named pipe the serial port writes to

 @param timeoutMs - longest wait for the guest's result

 @returns PowerShell statements

 @example
 ```ts
 bakeMachineWatchScript({ machineId: 'id', pipeName: 'mvm-bake-id', timeoutMs: 60000 });
 ```
 */
export function bakeMachineWatchScript({
  machineId,
  pipeName,
  timeoutMs,
}: {
  readonly machineId: string;
  readonly pipeName: string;
  readonly timeoutMs: number;
},): string {
  /**
   Windows named pipe address the Hyper-V serial port opens.
   */
  const pipePath = `\\\\.\\pipe\\${pipeName}`;
  return [
    '# mvm-hyper-v-bake-watch',
    "$ErrorActionPreference = 'Stop'",
    `$mvmVm = Get-VM -Id ${powerShellSingleQuoted(machineId,)}`,
    `$mvmPipeName = ${powerShellSingleQuoted(pipePath,)}`,
    `$mvmPipe = New-Object System.IO.Pipes.NamedPipeServerStream(${powerShellSingleQuoted(pipeName,)}, [System.IO.Pipes.PipeDirection]::In)`,
    'Set-VMComPort -VM $mvmVm -Number 1 -Path $mvmPipeName',
    'Start-VM -VM $mvmVm',
    `$mvmEnd = [DateTime]::UtcNow.AddMilliseconds(${String(timeoutMs,)})`,
    "$mvmResult = 'TIMEOUT'",
    'try {',
    '  $mvmConnect = $mvmPipe.WaitForConnectionAsync()',
    '  while ([DateTime]::UtcNow -lt $mvmEnd) {',
    '    if ($mvmConnect.Wait(500)) { break }',
    '  }',
    '  if ($mvmConnect.IsCompleted -and $mvmPipe.IsConnected) {',
    '    $mvmReader = New-Object System.IO.StreamReader($mvmPipe)',
    '    $mvmTask = $mvmReader.ReadLineAsync()',
    '    while ([DateTime]::UtcNow -lt $mvmEnd) {',
    `      if (-not $mvmTask.Wait(${String(SERIAL_POLL_MILLISECONDS,)})) { continue }`,
    '      $mvmLine = $mvmTask.Result',
    '      if ($null -eq $mvmLine) { break }',
    "      if ($mvmLine -eq 'MVM_BAKE_OK') { $mvmResult = 'OK'; break }",
    "      if ($mvmLine -eq 'MVM_BAKE_FAILED') { $mvmResult = 'FAILED'; continue }",
    "      if ($mvmLine.StartsWith('MVM_BAKE_LOG ')) { Write-Output ('LOG ' + $mvmLine.Substring(13)) }",
    '      $mvmTask = $mvmReader.ReadLineAsync()',
    '    }',
    '    $mvmReader.Dispose()',
    '  }',
    '} catch {',
    "  Write-Output ('RESULT ERROR ' + $_.Exception.Message)",
    '} finally {',
    '  $mvmPipe.Dispose()',
    '}',
    "Write-Output ('RESULT ' + $mvmResult)",
  ]
    .join('\n',);
}


/**
 PowerShell that mounts the finished base disk, reads the EFI status file the
 guest wrote, removes that file and dismounts the disk.

 @param file - base disk path

 @param accessFolder - empty host folder used as the partition mount point

 @returns PowerShell statements

 @example
 ```ts
 bakeStatusScript({ accessFolder: 'C:\\m\\result', file: 'C:\\m\\base.vhdx' });
 ```
 */
export function bakeStatusScript({
  accessFolder,
  file,
}: {
  readonly accessFolder: string;
  readonly file: string;
},): string {
  return [
    '# mvm-hyper-v-bake-result',
    "$ErrorActionPreference = 'Stop'",
    `$mvmDisk = Mount-VHD -Path ${powerShellSingleQuoted(file,)} -PassThru`,
    'try {',
    "  $mvmPart = Get-Partition -DiskNumber $mvmDisk.DiskNumber | Where-Object { $_.Type -eq 'System' } | Select-Object -First 1",
    `  $mvmAccess = ${powerShellSingleQuoted(accessFolder,)}`,
    '  New-Item -ItemType Directory -Force -Path $mvmAccess | Out-Null',
    '  Add-PartitionAccessPath -DiskNumber $mvmDisk.DiskNumber -PartitionNumber $mvmPart.PartitionNumber -AccessPath $mvmAccess',
    '  try {',
    "    $mvmFile = Join-Path $mvmAccess 'mvm-bake-status'",
    "    if (Test-Path -LiteralPath $mvmFile) { [Console]::Out.Write([IO.File]::ReadAllText($mvmFile)); Remove-Item -LiteralPath $mvmFile -Force } else { Write-Output 'MVM_BAKE_RESULT MISSING' }",
    '  } finally {',
    '    Remove-PartitionAccessPath -DiskNumber $mvmDisk.DiskNumber -PartitionNumber $mvmPart.PartitionNumber -AccessPath $mvmAccess -ErrorAction SilentlyContinue',
    '  }',
    '} finally {',
    '  Dismount-VHD -Path $mvmDisk.Path -ErrorAction SilentlyContinue',
    '  Remove-Item -LiteralPath $mvmAccess -Force -ErrorAction SilentlyContinue',
    '}',
  ]
    .join('\n',);
}

/**
 Parses what the bake status says.

 @param stdout - script output

 @returns result word and log lines

 @example
 ```ts
 parseBakeWatchAnswer('LOG last line\nRESULT FAILED\n');
 ```
 */
export function parseBakeWatchAnswer(stdout: string,): {
  readonly lines: readonly string[];
  readonly result: 'FAILED' | 'OK' | 'TIMEOUT';
} {
  /**
   Trimmed lines the serial console printed.
   */
  const trimmed = stdout.split('\n',)
    .map(function trim(line,) {
      return line.trimEnd();
    },);
  /**
   Log lines collected from the serial console.
   */
  const lines = trimmed
    .map(function logLine(line,) {
      if (line.startsWith('LOG '))
        return line.slice(LOG_PREFIX_LENGTH,);
      if (line.startsWith('MVM_BAKE_LOG '))
        return line.slice('MVM_BAKE_LOG '.length,);
      return '';
    },)
    .filter(function hasText(line,) {
      return line !== '';
    },);
  /**
   Result word, timeout when none printed.
   */
  const result: 'FAILED' | 'OK' | 'TIMEOUT' = trimmed.includes('RESULT OK',)
    || trimmed.includes('MVM_BAKE_RESULT OK',)
    ? 'OK'
    : ((trimmed.includes('RESULT FAILED',) || trimmed.includes('MVM_BAKE_RESULT FAILED',))
      ? 'FAILED'
      : 'TIMEOUT');
  return {
    lines,
    result,
  };
}

//endregion Scripts
