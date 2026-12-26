/**
 PowerShell that builds a Windows base disk offline: mounts the evaluation ISO
 read-only, makes GPT partitions with access paths under mvm's folder and no
 drive letter, applies the image with `Expand-WindowsImage`, writes the boot
 files with `bcdboot` and copies the answer file into the Windows partition.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import { HYPERV_WINDOWS_BASE_IMAGE_INDEX, } from './windows-base-facts.ts';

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

 @param answerPath - staged answer file path on the host

 @param diskPath - built disk path inside the work folder

 @param efiFolder - access folder the EFI partition is mounted at

 @param isoPath - kept evaluation ISO path on the host

 @param windowsFolder - access folder the Windows partition is mounted at

 @param workFolder - work folder holding the disk, mounts and scripts

 @returns PowerShell statements

 @example
 ```ts
 const script = buildWindowsBaseScript({ answerPath: 'C:\\b\\unattend.xml', diskPath: 'C:\\b\\disk.vhdx', efiFolder: 'C:\\b\\efi', isoPath: 'C:\\b\\windows.iso', windowsFolder: 'C:\\b\\windows', workFolder: 'C:\\b' });
 ```
 */
export function buildWindowsBaseScript({
  answerPath,
  diskPath,
  efiFolder,
  isoPath,
  windowsFolder,
  workFolder,
}: WindowsBaseBuild,): string {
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
    String.raw`  $mvmWim = $mvmVol.Path + 'sources\\install.wim'`,
    String.raw`  if (-not (Test-Path -LiteralPath $mvmWim)) { throw ("the evaluation ISO has no sources\\install.wim at " + $mvmWim) }`,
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
    String.raw`  Write-Output ("MVM_ABOUT: write boot files from " + ($mvmWin + '\Windows') + " to " + $mvmEfi)`,
    String.raw`  & bcdboot.exe ($mvmWin + '\Windows') /s $mvmEfi /f UEFI | Out-Null`,
    '  if ($LASTEXITCODE -ne 0) { throw ("bcdboot failed with status " + $LASTEXITCODE) }',
    '  Write-MvmStep \'bcdboot\' $mvmWatch',
    '  $mvmWatch.Restart()',
    String.raw`  $mvmPanther = $mvmWin + '\Windows\Panther'`,
    '  New-Item -ItemType Directory -Force -Path $mvmPanther | Out-Null',
    String.raw`  Copy-Item -LiteralPath $mvmAnswer -Destination ($mvmPanther + '\unattend.xml') -Force`,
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
