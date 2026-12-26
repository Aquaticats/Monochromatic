/**
 PowerShell programs the Windows base maker asks the Hyper-V host to run:
 keeping the evaluation ISO, checking the SSH session's rights to mount and
 apply images, building the base disk offline from the ISO with DISM and
 bcdboot, starting a machine on that disk, shutting the guest down, finishing
 the disk and keeping the base's password.

 Every script whose work needs the base's password reads it from standard
 input, so the password never appears on a command line or in a process list.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import {
  HYPERV_WINDOWS_BASE_IMAGE_INDEX,
  HYPERV_WINDOWS_GUEST_USER,
} from './windows-base-facts.ts';

//region Constants

/**
 Size of the base's VHDX disk in gibibytes, the size the evidence page's kept
 Windows base disk was made at.
 */
export const WINDOWS_BASE_DISK_GIB = 40;

/**
 Free space on C: the maker must leave on the host, in gibibytes.
 */
export const WINDOWS_BASE_MIN_FREE_GIB = 40;

/**
 GPT type of an EFI system partition.
 */
const GPT_EFI = '{c12a7328-f81f-11d2-ba4b-00a0c93ec93b}';

/**
 GPT type of a Microsoft reserved partition.
 */
const GPT_MSR = '{e3c9e316-0b5c-4db8-817d-f92df00215ae}';

/**
 GPT type of a basic data partition.
 */
const GPT_BASIC = '{ebd0a0a2-b9e5-4433-87c0-68b6b72699c7}';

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

//region Checking rights and building the disk

/**
 PowerShell that first proves the SSH session can mount the evaluation ISO
 read-only and read its image with DISM, printing `RIGHTS_OK`.

 @param isoPath - path of the kept evaluation ISO on the host

 @returns PowerShell statements

 @example
 ```ts
 const script = probeWindowsBaseRightsScript({ isoPath: 'C:\\ProgramData\\mvm\\base\\windows-server-2025-eval.iso' });
 ```
 */
export function probeWindowsBaseRightsScript({ isoPath, }: { readonly isoPath: string; },): string {
  return [
    '# mvm-windows-rights',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmIso = ${powerShellSingleQuoted(isoPath,)}`,
    'if (-not (New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw \'the SSH session lacks the administrator rights Mount-VHD and DISM need\' }',
    'foreach ($mvmCmd in @(\'Mount-VHD\', \'Dismount-VHD\', \'Get-VHD\', \'Mount-DiskImage\', \'Dismount-DiskImage\', \'New-VHD\', \'Expand-WindowsImage\', \'bcdboot.exe\')) { if ($null -eq (Get-Command $mvmCmd -ErrorAction SilentlyContinue)) { throw ("the host offers no " + $mvmCmd + ", which making the Windows base needs") } }',
    '$mvmMounted = $false',
    'try {',
    '  Write-Output ("MVM_ABOUT: mount ISO read-only " + $mvmIso)',
    '  Mount-DiskImage -ImagePath $mvmIso -Access ReadOnly -NoDriveLetter | Out-Null',
    '  $mvmMounted = $true',
    '  Start-Sleep -Milliseconds 500',
    '  $mvmVol = Get-Volume | Where-Object { ($_.DriveType -eq \'CD-ROM\') -and ($_.FileSystem -eq \'UDF\') } | Select-Object -First 1',
    '  if ($null -eq $mvmVol) { throw \'the evaluation ISO volume did not appear after mounting\' }',
    '  $mvmWim = $mvmVol.Path + \'sources\\install.wim\'',
    '  if (-not (Test-Path -LiteralPath $mvmWim)) { throw ("the evaluation ISO has no sources\\install.wim at " + $mvmWim) }',
    '  & dism.exe /Get-ImageInfo /ImageFile:$mvmWim /English | Out-Null',
    '  if ($LASTEXITCODE -ne 0) { throw ("DISM could not read the evaluation image: status " + $LASTEXITCODE) }',
    '  Write-Output \'RIGHTS_OK\'',
    '} finally {',
    '  if ($mvmMounted) { Write-Output ("MVM_ABOUT: dismount ISO " + $mvmIso); Dismount-DiskImage -ImagePath $mvmIso -ErrorAction SilentlyContinue | Out-Null }',
    '}',
    '',
  ]
    .join('\n',);
}

/**
 Parameters of the PowerShell script that builds a Windows base disk offline.

 @example
 ```ts
 const params = {
   answerPath: 'C:\\b\\mvm-windows-work-1\\unattend.xml',
   diskPath: 'C:\\b\\mvm-windows-work-1\\disk.vhdx',
   efiFolder: 'C:\\b\\mvm-windows-work-1\\efi',
   isoPath: 'C:\\b\\windows-server-2025-eval.iso',
   windowsFolder: 'C:\\b\\mvm-windows-work-1\\windows',
   workFolder: 'C:\\b\\mvm-windows-work-1',
 };
 ```
 */
export type WindowsBaseBuild = {
  readonly answerPath: string;
  readonly diskPath: string;
  readonly efiFolder: string;
  readonly isoPath: string;
  readonly windowsFolder: string;
  readonly workFolder: string;
};

/**
 PowerShell that builds a Windows base disk offline: mounts the evaluation ISO
 read-only, creates and mounts a dynamic VHDX, makes GPT partitions for EFI,
 reserved and Windows with access paths under mvm's folder and no drive
 letters, applies the image with `Expand-WindowsImage`, writes the boot files
 with `bcdboot`, and copies the answer file into `Windows\\Panther\\unattend.xml`.
 Everything mounted is given back in its own `finally`, and a failed build
 removes its work folder. Each step prints `MVM_STEP <name> <seconds>` and
 every mount and delete prints `MVM_ABOUT: ...` first.

 @param build - paths of the ISO, disk, work folder, access folders and answer file

 @returns PowerShell statements

 @example
 ```ts
 const script = buildWindowsBaseScript({ answerPath: 'C:\\b\\unattend.xml', diskPath: 'C:\\b\\disk.vhdx', efiFolder: 'C:\\b\\efi', isoPath: 'C:\\b\\windows.iso', windowsFolder: 'C:\\b\\windows', workFolder: 'C:\\b' });
 ```
 */
export function buildWindowsBaseScript({ answerPath, diskPath, efiFolder, isoPath, windowsFolder, workFolder, }: WindowsBaseBuild,): string {
  return [
    '# mvm-windows-build',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmIso = ${powerShellSingleQuoted(isoPath,)}`,
    `$mvmDisk = ${powerShellSingleQuoted(diskPath,)}`,
    `$mvmWork = ${powerShellSingleQuoted(workFolder,)}`,
    `$mvmEfi = ${powerShellSingleQuoted(efiFolder,)}`,
    `$mvmWin = ${powerShellSingleQuoted(windowsFolder,)}`,
    `$mvmAnswer = ${powerShellSingleQuoted(answerPath,)}`,
    `$mvmIndex = ${String(HYPERV_WINDOWS_BASE_IMAGE_INDEX,)}`,
    `$mvmSizeBytes = ${String(WINDOWS_BASE_DISK_GIB,)}GB`,
    'function Write-MvmStep([string]$Name, $Watch) { Write-Output ("MVM_STEP " + $Name + " " + [math]::Round($Watch.Elapsed.TotalSeconds, 1)) }',
    '$mvmOk = $false',
    '$mvmIsoMounted = $false',
    '$mvmVhdMounted = $false',
    '$mvmEfiPart = $null',
    '$mvmWinPart = $null',
    '$mvmWatch = [System.Diagnostics.Stopwatch]::StartNew()',
    'if (-not (New-Object Security.Principal.WindowsPrincipal([Security.Principal.WindowsIdentity]::GetCurrent())).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) { throw \'the SSH session lacks the administrator rights Mount-VHD and DISM need\' }',
    '$mvmFree = (Get-PSDrive C).Free',
    'Write-Output ("MVM_FREE_GB " + [math]::Round($mvmFree / 1GB, 1))',
    `if ($mvmFree -lt (${String(WINDOWS_BASE_MIN_FREE_GIB,)}GB)) { throw ("less than ${String(WINDOWS_BASE_MIN_FREE_GIB,)} GB free on C: (" + [math]::Round($mvmFree / 1GB, 1) + " GB)") }`,
    'try {',
    '  New-Item -ItemType Directory -Force -Path $mvmWork | Out-Null',
    '  New-Item -ItemType Directory -Force -Path $mvmEfi | Out-Null',
    '  New-Item -ItemType Directory -Force -Path $mvmWin | Out-Null',
    '  Write-MvmStep \'prepare\' $mvmWatch',
    '  $mvmWatch.Restart()',
    '  Write-Output ("MVM_ABOUT: mount ISO read-only " + $mvmIso)',
    '  Mount-DiskImage -ImagePath $mvmIso -Access ReadOnly -NoDriveLetter | Out-Null',
    '  $mvmIsoMounted = $true',
    '  Start-Sleep -Milliseconds 500',
    '  $mvmVol = Get-Volume | Where-Object { ($_.DriveType -eq \'CD-ROM\') -and ($_.FileSystem -eq \'UDF\') } | Select-Object -First 1',
    '  if ($null -eq $mvmVol) { throw \'the evaluation ISO volume did not appear after mounting\' }',
    '  $mvmWim = $mvmVol.Path + \'sources\\install.wim\'',
    '  if (-not (Test-Path -LiteralPath $mvmWim)) { throw ("the evaluation ISO has no sources\\install.wim at " + $mvmWim) }',
    '  Write-MvmStep \'mount-iso\' $mvmWatch',
    '  $mvmWatch.Restart()',
    '  Write-Output ("MVM_ABOUT: create disk " + $mvmDisk)',
    '  New-VHD -Path $mvmDisk -SizeBytes $mvmSizeBytes -Dynamic | Out-Null',
    '  Write-MvmStep \'new-vhd\' $mvmWatch',
    '  $mvmWatch.Restart()',
    '  Write-Output ("MVM_ABOUT: mount VHD " + $mvmDisk)',
    '  Mount-VHD -Path $mvmDisk',
    '  $mvmVhdMounted = $true',
    '  $mvmDiskNumber = (Get-VHD -Path $mvmDisk).DiskNumber',
    '  if ((Get-Disk -Number $mvmDiskNumber).PartitionStyle -eq \'RAW\') { Initialize-Disk -Number $mvmDiskNumber -PartitionStyle GPT -Confirm:$false | Out-Null }',
    `  $mvmEfiPart = New-Partition -DiskNumber $mvmDiskNumber -Size 100MB -GptType '${GPT_EFI}'`,
    `  $mvmMsrPart = New-Partition -DiskNumber $mvmDiskNumber -Size 16MB -GptType '${GPT_MSR}'`,
    `  $mvmWinPart = New-Partition -DiskNumber $mvmDiskNumber -UseMaximumSize -GptType '${GPT_BASIC}'`,
    '  Format-Volume -Partition $mvmEfiPart -FileSystem FAT32 -NewFileSystemLabel System -Confirm:$false | Out-Null',
    '  Format-Volume -Partition $mvmWinPart -FileSystem NTFS -NewFileSystemLabel Windows -Confirm:$false | Out-Null',
    '  Write-Output ("MVM_ABOUT: add partition access path " + $mvmEfi)',
    '  Add-PartitionAccessPath -InputObject $mvmEfiPart -AccessPath $mvmEfi',
    '  Write-Output ("MVM_ABOUT: add partition access path " + $mvmWin)',
    '  Add-PartitionAccessPath -InputObject $mvmWinPart -AccessPath $mvmWin',
    '  Write-MvmStep \'partitions\' $mvmWatch',
    '  $mvmWatch.Restart()',
    '  Write-Output ("MVM_ABOUT: apply image index " + $mvmIndex + " from " + $mvmWim + " to " + $mvmWin)',
    '  Expand-WindowsImage -ImagePath $mvmWim -Index $mvmIndex -ApplyPath $mvmWin -ScratchDirectory $mvmWork | Out-Null',
    '  Write-MvmStep \'apply-image\' $mvmWatch',
    '  $mvmWatch.Restart()',
    '  Write-Output ("MVM_ABOUT: write boot files from " + ($mvmWin + \'\\Windows\') + " to " + $mvmEfi)',
    '  & bcdboot.exe ($mvmWin + \'\\Windows\') /s $mvmEfi /f UEFI | Out-Null',
    '  if ($LASTEXITCODE -ne 0) { throw ("bcdboot failed with status " + $LASTEXITCODE) }',
    '  Write-MvmStep \'bcdboot\' $mvmWatch',
    '  $mvmWatch.Restart()',
    '  $mvmPanther = $mvmWin + \'\\Windows\\Panther\'',
    '  New-Item -ItemType Directory -Force -Path $mvmPanther | Out-Null',
    '  Copy-Item -LiteralPath $mvmAnswer -Destination ($mvmPanther + \'\\unattend.xml\') -Force',
    '  Write-MvmStep \'answer-file\' $mvmWatch',
    '  Write-Output \'BUILD_OK\'',
    '  $mvmOk = $true',
    '} finally {',
    '  if ($null -ne $mvmEfiPart) { Write-Output ("MVM_ABOUT: remove partition access path " + $mvmEfi); Remove-PartitionAccessPath -InputObject $mvmEfiPart -AccessPath $mvmEfi -ErrorAction SilentlyContinue }',
    '  if ($null -ne $mvmWinPart) { Write-Output ("MVM_ABOUT: remove partition access path " + $mvmWin); Remove-PartitionAccessPath -InputObject $mvmWinPart -AccessPath $mvmWin -ErrorAction SilentlyContinue }',
    '  if ($mvmVhdMounted) { Write-Output ("MVM_ABOUT: dismount VHD " + $mvmDisk); Dismount-VHD -Path $mvmDisk -ErrorAction SilentlyContinue }',
    '  if ($mvmIsoMounted) { Write-Output ("MVM_ABOUT: dismount ISO " + $mvmIso); Dismount-DiskImage -ImagePath $mvmIso -ErrorAction SilentlyContinue | Out-Null }',
    '  if (-not $mvmOk) { Write-Output ("MVM_ABOUT: delete work folder " + $mvmWork); Remove-Item -LiteralPath $mvmWork -Recurse -Force -ErrorAction SilentlyContinue }',
    '}',
    '',
  ]
    .join('\n',);
}

//endregion Checking rights and building the disk

//region Machine, finish and cleanup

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

/**
 Paths one Windows base attempt may leave behind, each named by the making
 record so cleanup touches nothing else.
 */
export type WindowsBaseAttemptPaths = {
  readonly answerPath?: string;
  readonly diskPath?: string;
  readonly efiFolder?: string;
  readonly finalPath?: string;
  readonly isoPath?: string;
  readonly machineFolder?: string;
  readonly recordPath?: string;
  readonly windowsFolder?: string;
  readonly workFolder?: string;
};

/**
 PowerShell that gives back everything one Windows base attempt may hold: any
 partition access path and mounted disk under its work folder, the evaluation
 ISO, its temporary machine, its work folder, its answer file and its unfinished
 base disk. Every path must lie under mvm's base folder; every mount and delete
 prints `MVM_ABOUT: ...` first. It answers `CLEAN_DONE`.

 @param root - mvm's base folder on the host; every path must lie under it

 @param paths - exact paths the making record or the failed maker names

 @returns PowerShell statements

 @example
 ```ts
 const script = cleanWindowsBaseAttemptScript({ root: 'C:\\ProgramData\\mvm\\base', paths: { workFolder: 'C:\\ProgramData\\mvm\\base\\mvm-windows-work-1' } });
 ```
 */
export function cleanWindowsBaseAttemptScript({
  paths,
  root,
}: {
  readonly paths: WindowsBaseAttemptPaths;
  readonly root: string;
},): string {
  /**
   Optional path parameters as PowerShell assignments.
   */
  const assignments: string[] = [];
  for (const [name, value,] of [
    ['$mvmDisk', paths.diskPath,],
    ['$mvmWork', paths.workFolder,],
    ['$mvmEfi', paths.efiFolder,],
    ['$mvmWin', paths.windowsFolder,],
    ['$mvmMachine', paths.machineFolder,],
    ['$mvmAnswer', paths.answerPath,],
    ['$mvmFinal', paths.finalPath,],
    ['$mvmRecord', paths.recordPath,],
    ['$mvmIso', paths.isoPath,],
  ] as const) {
    assignments.push(`${name} = ${value === undefined ? '\'\'' : powerShellSingleQuoted(value,)}`,);
  }
  return [
    '# mvm-windows-clean',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmRoot = ${powerShellSingleQuoted(root,)}`,
    ...assignments,
    'foreach ($mvmPath in @($mvmDisk, $mvmWork, $mvmEfi, $mvmWin, $mvmMachine, $mvmAnswer, $mvmFinal, $mvmRecord, $mvmIso)) {',
    '  if (($mvmPath -ne \'\') -and (-not $mvmPath.StartsWith(($mvmRoot.TrimEnd(\'\\\') + \'\\\'), [StringComparison]::OrdinalIgnoreCase))) { throw ("refusing to touch a path outside mvm\'s base folder: " + $mvmPath) }',
    '}',
    'if (($mvmEfi -ne \'\') -or ($mvmWin -ne \'\')) {',
    '  foreach ($mvmPart in @(Get-Partition -ErrorAction SilentlyContinue)) {',
    '    foreach ($mvmAccess in @($mvmPart.AccessPaths)) {',
    '      if (([string]$mvmAccess -eq $mvmEfi) -and ($mvmEfi -ne \'\')) { Write-Output ("MVM_ABOUT: remove partition access path " + $mvmEfi); Remove-PartitionAccessPath -InputObject $mvmPart -AccessPath $mvmEfi -ErrorAction SilentlyContinue }',
    '      if (([string]$mvmAccess -eq $mvmWin) -and ($mvmWin -ne \'\')) { Write-Output ("MVM_ABOUT: remove partition access path " + $mvmWin); Remove-PartitionAccessPath -InputObject $mvmPart -AccessPath $mvmWin -ErrorAction SilentlyContinue }',
    '    }',
    '  }',
    '}',
    'if (($mvmDisk -ne \'\') -and (Test-Path -LiteralPath $mvmDisk)) { $mvmVhd = Get-VHD -Path $mvmDisk -ErrorAction SilentlyContinue; if (($null -ne $mvmVhd) -and $mvmVhd.Attached) { Write-Output ("MVM_ABOUT: dismount VHD " + $mvmDisk); Dismount-VHD -Path $mvmDisk -ErrorAction SilentlyContinue } }',
    'if ($mvmIso -ne \'\') { $mvmIsoImage = Get-DiskImage -ImagePath $mvmIso -ErrorAction SilentlyContinue; if (($null -ne $mvmIsoImage) -and $mvmIsoImage.Attached) { Write-Output ("MVM_ABOUT: dismount ISO " + $mvmIso); Dismount-DiskImage -ImagePath $mvmIso -ErrorAction SilentlyContinue | Out-Null } }',
    'if ($mvmMachine -ne \'\') {',
    '  $mvmVmOld = @(Get-VM -ErrorAction SilentlyContinue | Where-Object { ($_.Path -eq $mvmMachine) -or $_.Path.StartsWith($mvmMachine + \'\\\', [StringComparison]::OrdinalIgnoreCase) })',
    '  foreach ($mvmOne in $mvmVmOld) { Write-Output ("MVM_ABOUT: remove machine " + $mvmOne.Name); Stop-VM -VM $mvmOne -Force -TurnOff -ErrorAction SilentlyContinue; Remove-VM -VM $mvmOne -Force -ErrorAction SilentlyContinue }',
    '  if (Test-Path -LiteralPath $mvmMachine) { Write-Output ("MVM_ABOUT: delete folder " + $mvmMachine); Remove-Item -LiteralPath $mvmMachine -Recurse -Force -ErrorAction SilentlyContinue }',
    '}',
    'if (($mvmAnswer -ne \'\') -and (Test-Path -LiteralPath $mvmAnswer)) { Write-Output ("MVM_ABOUT: delete file " + $mvmAnswer); Remove-Item -LiteralPath $mvmAnswer -Force -ErrorAction SilentlyContinue }',
    'if (($mvmWork -ne \'\') -and (Test-Path -LiteralPath $mvmWork)) { Write-Output ("MVM_ABOUT: delete folder " + $mvmWork); Remove-Item -LiteralPath $mvmWork -Recurse -Force -ErrorAction SilentlyContinue }',
    'if (($mvmFinal -ne \'\') -and (Test-Path -LiteralPath $mvmFinal)) { $mvmItem = Get-Item -LiteralPath $mvmFinal -ErrorAction SilentlyContinue; if ($null -ne $mvmItem) { $mvmItem.IsReadOnly = $false }; Write-Output ("MVM_ABOUT: delete base disk " + $mvmFinal); Remove-Item -LiteralPath $mvmFinal -Force -ErrorAction SilentlyContinue }',
    'if (($mvmRecord -ne \'\') -and (Test-Path -LiteralPath $mvmRecord)) { Write-Output ("MVM_ABOUT: delete record " + $mvmRecord); Remove-Item -LiteralPath $mvmRecord -Force -ErrorAction SilentlyContinue }',
    'Write-Output \'CLEAN_DONE\'',
    '',
  ]
    .join('\n',);
}

//endregion Machine, finish and cleanup

//region Credentials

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

//endregion Credentials
