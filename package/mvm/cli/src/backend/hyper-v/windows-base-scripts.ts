/**
 PowerShell programs the Windows base maker asks the Hyper-V host to run:
 keeping the evaluation ISO, installing Windows into a temporary machine,
 pressing the boot key, asking PowerShell Direct for an answer, shutting the
 guest down, finishing the base disk and keeping the base's password.

 Every script whose work needs the base's password reads it from standard
 input, so the password never appears on a command line or in a process list.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import { HYPERV_WINDOWS_GUEST_USER, } from './windows-base-facts.ts';

//region Constants

/**
 Size of the base's VHDX disk in gibibytes, the size the evidence page's kept
 Windows base disk was made at.
 */
const WINDOWS_BASE_DISK_GIB = 40;

/**
 Windows key code of Enter, the key Setup's boot prompt waits for.
 */
const ENTER_KEY_CODE = '0x0D';

//endregion Constants

//region Keeping the evaluation ISO

/**
 PowerShell that keeps Microsoft's evaluation ISO on the host: downloads it
 once when absent, checks it against the digest mvm records, and answers
 `ISO_PRESENT` or `ISO_DOWNLOADED`.

 @param isoPath - path on the host where the ISO is kept

 @param sha256 - lower-case SHA-256 the ISO must have

 @param url - address Microsoft publishes the ISO at

 @returns PowerShell statements

 @example
 ```ts
 const script = downloadWindowsIsoScript({
   isoPath: 'C:\\ProgramData\\mvm\\base\\windows-server-2025-eval.iso',
   sha256: 'ab'.repeat(32),
   url: 'https://example.invalid/eval.iso',
 });
 ```
 */
export function downloadWindowsIsoScript({
  isoPath,
  sha256,
  url,
}: {
  readonly isoPath: string;
  readonly sha256: string;
  readonly url: string;
},): string {
  return [
    '# mvm-windows-iso',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmIso = ${powerShellSingleQuoted(isoPath,)}`,
    `$mvmWant = ${powerShellSingleQuoted(sha256.toLowerCase(),)}`,
    'function Get-MvmHash([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLower() }',
    'if (Test-Path -LiteralPath $mvmIso) {',
    '  if ((Get-MvmHash $mvmIso) -eq $mvmWant) { Write-Output \'ISO_PRESENT\'; exit 0 }',
    '  Remove-Item -LiteralPath $mvmIso -Force',
    '}',
    '$mvmPart = "$mvmIso.partial"',
    'if (Test-Path -LiteralPath $mvmPart) { Remove-Item -LiteralPath $mvmPart -Force }',
    `& curl.exe --location --fail --silent --show-error --output $mvmPart ${powerShellSingleQuoted(url,)}`,
    'if ($LASTEXITCODE -ne 0) { Remove-Item -LiteralPath $mvmPart -Force -ErrorAction SilentlyContinue; throw "downloading the evaluation ISO failed with curl status $LASTEXITCODE" }',
    'if ((Get-MvmHash $mvmPart) -ne $mvmWant) { Remove-Item -LiteralPath $mvmPart -Force; throw \'the evaluation ISO did not match the digest mvm records\' }',
    'Move-Item -LiteralPath $mvmPart -Destination $mvmIso -Force',
    'Write-Output \'ISO_DOWNLOADED\'',
    '',
  ]
    .join('\n',);
}

//endregion Keeping the evaluation ISO

//region Installing the base

/**
 PowerShell that makes and starts the temporary Hyper-V machine Windows
 installs into, then prints `MACHINE_ID <identifier>`.

 @param answerIsoPath - path of the answer ISO on the host

 @param diskPath - path of the installation disk on the host

 @param folder - attempt folder on the host

 @param isoPath - path of the evaluation ISO on the host

 @param machineName - name Hyper-V shows for the temporary machine

 @param memoryGiB - memory in gibibytes

 @param vcpus - processor count

 @returns PowerShell statements

 @example
 ```ts
 const script = installWindowsBaseScript({
   answerIsoPath: 'C:\\ProgramData\\mvm\\base\\mvm-answer.iso',
   diskPath: 'C:\\ProgramData\\mvm\\base\\mvm-windows-install\\disk.vhdx',
   folder: 'C:\\ProgramData\\mvm\\base\\mvm-windows-install',
   isoPath: 'C:\\ProgramData\\mvm\\base\\windows-server-2025-eval.iso',
   machineName: 'mvm-windows-base-install',
   memoryGiB: 4,
   vcpus: 4,
 });
 ```
 */
export function installWindowsBaseScript({
  answerIsoPath,
  diskPath,
  folder,
  isoPath,
  machineName,
  memoryGiB,
  vcpus,
}: {
  readonly answerIsoPath: string;
  readonly diskPath: string;
  readonly folder: string;
  readonly isoPath: string;
  readonly machineName: string;
  readonly memoryGiB: number;
  readonly vcpus: number;
},): string {
  /**
   Quoted attempt folder.
   */
  const quotedFolder = powerShellSingleQuoted(folder,);
  /**
   Memory word Hyper-V takes.
   */
  const memory = `${String(memoryGiB,)}GB`;
  return [
    '# mvm-windows-install',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmFolder = ${quotedFolder}`,
    `$mvmOld = @(Get-VM -ErrorAction SilentlyContinue | Where-Object { ($_.Path -eq $mvmFolder) -or $_.Path.StartsWith($mvmFolder + "\\", [StringComparison]::OrdinalIgnoreCase) })`,
    'foreach ($mvmOne in $mvmOld) {',
    '  Stop-VM -VM $mvmOne -Force -TurnOff -ErrorAction SilentlyContinue',
    '  Remove-VM -VM $mvmOne -Force -ErrorAction SilentlyContinue',
    '}',
    'if (Test-Path -LiteralPath $mvmFolder) { Remove-Item -LiteralPath $mvmFolder -Recurse -Force }',
    'New-Item -ItemType Directory -Force -Path $mvmFolder | Out-Null',
    `New-VHD -Path ${powerShellSingleQuoted(diskPath,)} -SizeBytes ${String(WINDOWS_BASE_DISK_GIB,)}GB -Dynamic | Out-Null`,
    `$mvmVm = New-VM -Name ${powerShellSingleQuoted(machineName,)} -Generation 2 -MemoryStartupBytes ${memory} -Path $mvmFolder -VHDPath ${powerShellSingleQuoted(diskPath,)}`,
    `Set-VMProcessor -VMName $mvmVm.Name -Count ${String(vcpus,)}`,
    `Set-VMMemory -VMName $mvmVm.Name -DynamicMemoryEnabled $false -StartupBytes ${memory}`,
    'Set-VM -VMName $mvmVm.Name -AutomaticCheckpointsEnabled $false',
    'Set-VMFirmware -VMName $mvmVm.Name -EnableSecureBoot Off',
    `Add-VMDvdDrive -VMName $mvmVm.Name -Path ${powerShellSingleQuoted(isoPath,)}`,
    `Add-VMDvdDrive -VMName $mvmVm.Name -Path ${powerShellSingleQuoted(answerIsoPath,)}`,
    '$mvmDvds = @(Get-VMDvdDrive -VMName $mvmVm.Name | Sort-Object ControllerNumber, ControllerLocation)',
    'Set-VMFirmware -VMName $mvmVm.Name -BootOrder ($mvmDvds + (Get-VMHardDiskDrive -VMName $mvmVm.Name))',
    'Start-VM -VM $mvmVm',
    'Write-Output ("MACHINE_ID " + $mvmVm.Id.ToString())',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that presses Enter through the virtual keyboard for a while, so
 the evaluation ISO's boot prompt takes the DVD Windows Setup is on.

 @param machineId - Hyper-V identifier of the machine

 @param seconds - how long to keep pressing

 @returns PowerShell statements

 @example
 ```ts
 const script = pressWindowsBootKeyScript({ machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123', seconds: 20 });
 ```
 */
export function pressWindowsBootKeyScript({
  machineId,
  seconds,
}: {
  readonly machineId: string;
  readonly seconds: number;
},): string {
  return [
    '# mvm-windows-bootkey',
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
    `$mvmUntil = (Get-Date).AddSeconds(${String(seconds,)})`,
    'while ((Get-Date) -lt $mvmUntil) {',
    '  $mvmCs = Get-WmiObject -Namespace root\\virtualization\\v2 -Class Msvm_ComputerSystem -Filter ("Name=\'" + $mvmId + "\'") -ErrorAction SilentlyContinue',
    '  if ($null -ne $mvmCs) {',
    '    $mvmKbd = $mvmCs.GetRelated(\'Msvm_Keyboard\')',
    '    if ($null -ne $mvmKbd) {',
    `      [void]$mvmKbd.PressKey(${ENTER_KEY_CODE})`,
    '      Start-Sleep -Milliseconds 50',
    `      [void]$mvmKbd.ReleaseKey(${ENTER_KEY_CODE})`,
    '    }',
    '  }',
    '  Start-Sleep -Milliseconds 400',
    '}',
    'Write-Output \'BOOTKEY_DONE\'',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that asks PowerShell Direct for an answer until a deadline, with
 the base's password read from standard input's first line, and answers
 `DIRECT_READY <computer name>`, `DIRECT_WAITING` or `VM_GONE`.

 @param machineId - Hyper-V identifier of the machine

 @param waitSeconds - how long this call may ask

 @returns PowerShell statements

 @example
 ```ts
 const script = waitWindowsDirectScript({ machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123', waitSeconds: 300 });
 ```
 */
export function waitWindowsDirectScript({
  machineId,
  waitSeconds,
}: {
  readonly machineId: string;
  readonly waitSeconds: number;
},): string {
  return [
    '# mvm-windows-direct',
    '$ErrorActionPreference = \'Stop\'',
    '$mvmPw = [Console]::In.ReadLine()',
    '$mvmSec = ConvertTo-SecureString $mvmPw -AsPlainText -Force',
    `$mvmCred = New-Object System.Management.Automation.PSCredential(${powerShellSingleQuoted(HYPERV_WINDOWS_GUEST_USER,)}, $mvmSec)`,
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
    `$mvmDeadline = (Get-Date).AddSeconds(${String(waitSeconds,)})`,
    'while ((Get-Date) -lt $mvmDeadline) {',
    '  $mvmVm = Get-VM -Id $mvmId -ErrorAction SilentlyContinue',
    '  if ($null -eq $mvmVm) { Write-Output \'VM_GONE\'; exit 3 }',
    '  if ($mvmVm.State -ne \'Running\') { Start-Sleep -Milliseconds 1000; continue }',
    '  try {',
    '    $mvmSession = New-PSSession -VMId $mvmId -Credential $mvmCred -ErrorAction Stop',
    '    $mvmName = Invoke-Command -Session $mvmSession -ScriptBlock { $env:COMPUTERNAME } -ErrorAction Stop',
    '    Remove-PSSession $mvmSession',
    '    Write-Output ("DIRECT_READY " + $mvmName)',
    '    exit 0',
    '  } catch {',
    '    Start-Sleep -Milliseconds 2000',
    '  }',
    '}',
    'Write-Output \'DIRECT_WAITING\'',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that shuts the installed guest down through PowerShell Direct, with
 the base's password read from standard input's first line, and waits until
 Hyper-V shows the machine off.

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
    '$mvmOld = @(Get-VM -ErrorAction SilentlyContinue | Where-Object { ($_.Path -eq $mvmFolder) -or $_.Path.StartsWith($mvmFolder + "\\", [StringComparison]::OrdinalIgnoreCase) })',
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

/**
 PowerShell that writes the base's password into its credentials file, read
 from standard input's first line, and restricts the file to the account that
 runs mvm and SYSTEM.

 @param path - credentials file path on the host

 @returns PowerShell statements

 @example
 ```ts
 const script = storeWindowsBaseCredentialsScript({ path: 'C:\\ProgramData\\mvm\\base\\windows-credentials.json' });
 ```
 */
export function storeWindowsBaseCredentialsScript({ path, }: { readonly path: string; },): string {
  return [
    '# mvm-windows-credentials',
    '$ErrorActionPreference = \'Stop\'',
    '$mvmPw = [Console]::In.ReadLine()',
    `$mvmPath = ${powerShellSingleQuoted(path,)}`,
    'New-Item -ItemType Directory -Force -Path (Split-Path -Parent $mvmPath) | Out-Null',
    '$mvmJson = @{ password = $mvmPw } | ConvertTo-Json -Compress',
    '[System.IO.File]::WriteAllText($mvmPath, $mvmJson)',
    '$mvmMe = [System.Security.Principal.WindowsIdentity]::GetCurrent().Name',
    '& icacls.exe $mvmPath /inheritance:r /grant:r ($mvmMe + ":F") /grant:r "SYSTEM:F" | Out-Null',
    'Write-Output \'CREDENTIALS_STORED\'',
    '',
  ]
    .join('\n',);
}

/**
 Reads the identifier an install script printed.

 @param stdout - script output

 @returns identifier

 @throws Error when the output names no identifier

 @example
 ```ts
 parseWindowsInstallMachineId('MACHINE_ID 7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123\n');
 ```
 */
export function parseWindowsInstallMachineId(stdout: string,): string {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('MACHINE_ID ',))
      continue;
    /**
     Identifier after the marker.
     */
    const id = trimmed.slice('MACHINE_ID '.length,)
      .trim();
    if (id !== '')
      return id;
  }
  throw new Error(`installing the Windows base printed no machine identifier: ${stdout.trim()}`,);
}

/**
 Reads the byte count the finish script printed.

 @param stdout - finish script output

 @returns byte count

 @throws Error when the output names no byte count

 @example
 ```ts
 parseWindowsBaseReadySize('BASE_READY 4096\n'); // 4096
 ```
 */
export function parseWindowsBaseReadySize(stdout: string,): number {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (!trimmed.startsWith('BASE_READY ',))
      continue;
    /**
     Count after the marker.
     */
    const size = Number(trimmed.slice('BASE_READY '.length,)
      .trim(),);
    if (Number.isInteger(size,) && (size > 0))
      return size;
  }
  throw new Error(`finishing the Windows base printed no byte count: ${stdout.trim()}`,);
}
