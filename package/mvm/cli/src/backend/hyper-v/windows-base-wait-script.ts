/**
 PowerShell programs the Windows base maker asks the Hyper-V host to run for
 the install machine's start and progress: the boot key press that stops once
 Setup writes to the disk, and the wait script that watches the disk, releases
 the discs, restarts the machine and takes a thumbnail picture at a stall.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import { HYPERV_WINDOWS_GUEST_USER, } from './windows-base-facts.ts';

//region Constants

/**
 Windows key code of Enter, the key Setup's boot prompt waits for.
 */
const ENTER_KEY_CODE = '0x0D';

/**
 Boot disk bytes past which the boot key loop stops pressing: a fresh dynamic
 VHDX of the base is 4 MiB and Setup writes past 64 MiB only after WinPE has
 loaded and the disc boot prompt has passed.
 */
const BOOTKEY_DISK_STOP_BYTES = 67_108_864;

//endregion Constants

/**
 PowerShell that presses Enter once a second for a short while, so the
 evaluation ISO's boot prompt takes Setup, and stops as soon as the install
 disk has grown past 64 MiB or the seconds ran out. Measured on 2026-12-26:
 pressing for 20 seconds after the boot prompt had passed activated Windows
 Setup's Cancel button and left the machine at its quit confirmation dialog.

 @param diskPath - installation disk path on the host

 @param machineId - Hyper-V identifier of the machine

 @param seconds - how long to keep pressing while the disk has not grown

 @returns PowerShell statements

 @example
 ```ts
 const script = pressWindowsBootKeyScript({
   diskPath: 'C:\\ProgramData\\mvm\\base\\mvm-windows-install\\disk.vhdx',
   machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123',
   seconds: 10,
 });
 ```
 */
export function pressWindowsBootKeyScript({
  diskPath,
  machineId,
  seconds,
}: {
  readonly diskPath: string;
  readonly machineId: string;
  readonly seconds: number;
},): string {
  return [
    '# mvm-windows-bootkey',
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
    `$mvmDisk = ${powerShellSingleQuoted(diskPath,)}`,
    `$mvmUntil = (Get-Date).AddSeconds(${String(seconds,)})`,
    'while ((Get-Date) -lt $mvmUntil) {',
    '  $mvmSize = 0',
    '  try { $mvmSize = (Get-Item -LiteralPath $mvmDisk -ErrorAction Stop).Length } catch { }',
    `  if ($mvmSize -gt ${String(BOOTKEY_DISK_STOP_BYTES,)}) { break }`,
    '  $mvmCs = Get-WmiObject -Namespace root\\virtualization\\v2 -Class Msvm_ComputerSystem -Filter ("Name=\'" + $mvmId + "\'") -ErrorAction SilentlyContinue',
    '  if ($null -ne $mvmCs) {',
    '    $mvmKbd = $mvmCs.GetRelated(\'Msvm_Keyboard\')',
    '    if ($null -ne $mvmKbd) {',
    `      [void]$mvmKbd.PressKey(${ENTER_KEY_CODE})`,
    '      Start-Sleep -Milliseconds 50',
    `      [void]$mvmKbd.ReleaseKey(${ENTER_KEY_CODE})`,
    '    }',
    '  }',
    '  Start-Sleep -Milliseconds 500',
    '}',
    'Write-Output \'BOOTKEY_DONE\'',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that asks PowerShell Direct for an answer until a deadline, with
 the base's password read from standard input's first line. It watches the
 installation disk grow; once the disk passes the release threshold it empties
 both disc drives and boots the hard disk first, so Setup's first reboot
 cannot wait at a disc. When neither the disk grows nor PowerShell Direct
 answers for the stall span, it saves a thumbnail picture of the machine and
 says so, then answers so the maker can report what it waits for.

 It prints one of `DIRECT_READY <computer name>`, `DIRECT_WAITING <disk bytes>`
 or `VM_GONE`, and beside those `DISCS_RELEASED <disk bytes> <order>` or
 `DISCS_FAILED <disk bytes>`, and `STALL_WAITING <seconds> <disk bytes>` with
 `PICTURE <path>` or `PICTURE_FAILED <reason>`.

 @param machineId - Hyper-V identifier of the machine

 @param diskPath - installation disk path on the host

 @param picturePath - path the stall picture is saved at on the host

 @param releaseAfterBytes - install disk bytes a stall must reach before the
 discs are emptied, the disk boots first and the machine restarts, zero to
 never touch the discs

 @param stallSeconds - seconds without disk growth or an answer before a
 picture is taken, zero to never take one

 @param waitSeconds - how long this call may ask

 @returns PowerShell statements

 @example
 ```ts
 const script = waitWindowsDirectScript({
   diskPath: 'C:\\ProgramData\\mvm\\base\\mvm-windows-install\\disk.vhdx',
   machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123',
   picturePath: 'C:\\ProgramData\\mvm\\base\\mvm-windows-stall-1.png',
   releaseAfterBytes: 1073741824,
   stallSeconds: 90,
   waitSeconds: 240,
 });
 ```
 */
export function waitWindowsDirectScript({
  diskPath,
  machineId,
  picturePath,
  releaseAfterBytes,
  stallSeconds,
  waitSeconds,
}: {
  readonly diskPath: string;
  readonly machineId: string;
  readonly picturePath: string;
  readonly releaseAfterBytes: number;
  readonly stallSeconds: number;
  readonly waitSeconds: number;
},): string {
  return [
    '# mvm-windows-direct',
    '$ErrorActionPreference = \'Stop\'',
    '$mvmPw = [Console]::In.ReadLine()',
    '$mvmSec = ConvertTo-SecureString $mvmPw -AsPlainText -Force',
    `$mvmCred = New-Object System.Management.Automation.PSCredential(${powerShellSingleQuoted(HYPERV_WINDOWS_GUEST_USER,)}, $mvmSec)`,
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
    `$mvmDisk = ${powerShellSingleQuoted(diskPath,)}`,
    `$mvmPicture = ${powerShellSingleQuoted(picturePath,)}`,
    `$mvmReleaseAfter = ${String(releaseAfterBytes,)}`,
    `$mvmStallSeconds = ${String(stallSeconds,)}`,
    `$mvmDeadline = (Get-Date).AddSeconds(${String(waitSeconds,)})`,
    '$mvmLastSize = -1',
    '$mvmLastChange = Get-Date',
    '$mvmReleased = $false',
    '$mvmPictured = $false',
    'while ((Get-Date) -lt $mvmDeadline) {',
    '  $mvmVm = Get-VM -Id $mvmId -ErrorAction SilentlyContinue',
    '  if ($null -eq $mvmVm) { Write-Output \'VM_GONE\'; exit 3 }',
    '  if ($mvmVm.State -eq \'Running\') {',
    '    $mvmJob = $null',
    '    try {',
    '      $mvmJob = Start-Job -ScriptBlock { param($mvmArgId, $mvmArgCred) New-PSSession -VMId $mvmArgId -Credential $mvmArgCred -ErrorAction Stop } -ArgumentList $mvmId, $mvmCred',
    '      if (Wait-Job -Job $mvmJob -Timeout 8) {',
    '        $mvmSession = Receive-Job -Job $mvmJob -ErrorAction Stop',
    '        Remove-Job -Job $mvmJob -Force',
    '        $mvmJob = $null',
    '        if ($null -ne $mvmSession) {',
    '          $mvmName = Invoke-Command -Session $mvmSession -ScriptBlock { $env:COMPUTERNAME } -ErrorAction Stop',
    '          Remove-PSSession $mvmSession -ErrorAction SilentlyContinue',
    '          Write-Output ("DIRECT_READY " + $mvmName)',
    '          exit 0',
    '        }',
    '      } else {',
    '        Stop-Job -Job $mvmJob -ErrorAction SilentlyContinue',
    '        Remove-Job -Job $mvmJob -Force -ErrorAction SilentlyContinue',
    '        $mvmJob = $null',
    '      }',
    '    } catch {',
    '      if ($null -ne $mvmJob) { Stop-Job -Job $mvmJob -ErrorAction SilentlyContinue; Remove-Job -Job $mvmJob -Force -ErrorAction SilentlyContinue }',
    '    }',
    '  }',
    '  $mvmSize = -1',
    '  try { $mvmSize = (Get-Item -LiteralPath $mvmDisk -ErrorAction Stop).Length } catch { }',
    '  if ($mvmSize -ne $mvmLastSize) { $mvmLastSize = $mvmSize; $mvmLastChange = Get-Date }',
    '  if ((-not $mvmReleased) -and ($mvmReleaseAfter -gt 0) -and ($mvmSize -ge $mvmReleaseAfter)) {',
    '    $mvmReleased = $true',
    '    try {',
    '      $mvmDvds = @(Get-VMDvdDrive -VM $mvmVm -ErrorAction Stop)',
    '      foreach ($mvmDvd in $mvmDvds) {',
    '        Set-VMDvdDrive -VMDvdDrive $mvmDvd -Path $null -ErrorAction Stop',
    '      }',
    '      $mvmOrder = \'discs-empty\'',
    '      try { Set-VMFirmware -VM $mvmVm -BootOrder (Get-VMHardDiskDrive -VM $mvmVm) -ErrorAction Stop; $mvmOrder = \'discs-empty-disk-first\' } catch { }',
    '      Write-Output ("DISCS_RELEASED " + $mvmSize + " " + $mvmOrder)',
    '      Write-Output ("DIRECT_WAITING " + $mvmSize)',
    '    } catch {',
    '      Write-Output ("DISCS_FAILED " + $mvmSize)',
    '    }',
    '  }',
    '  if ((-not $mvmPictured) -and ($mvmStallSeconds -gt 0)) {',
    '    $mvmIdle = ((Get-Date) - $mvmLastChange).TotalSeconds',
    '    if ($mvmIdle -ge $mvmStallSeconds) {',
    '      $mvmPictured = $true',
    '      Write-Output ("STALL_WAITING " + [int]$mvmIdle + " " + $mvmSize)',
    '      try {',
    '        $mvmCs = Get-WmiObject -Namespace root\\virtualization\\v2 -Class Msvm_ComputerSystem -Filter ("Name=\'" + $mvmId + "\'") -ErrorAction Stop',
    '        $mvmVsms = Get-WmiObject -Namespace root\\virtualization\\v2 -Class Msvm_VirtualSystemManagementService -ErrorAction Stop',
    '        $mvmThumb = $mvmVsms.GetVirtualSystemThumbnailImage($mvmCs, 1024, 768)',
    '        $mvmBytes = $null',
    '        if ($mvmThumb -is [byte[]]) { $mvmBytes = $mvmThumb } elseif ($null -ne $mvmThumb.ThumbnailImage) { $mvmBytes = $mvmThumb.ThumbnailImage }',
    '        if ($null -eq $mvmBytes) { throw \'the thumbnail call returned no picture\' }',
    '        Add-Type -AssemblyName System.Drawing',
    '        $mvmBmp = New-Object System.Drawing.Bitmap(1024, 768, [System.Drawing.Imaging.PixelFormat]::Format16bppRgb565)',
    '        $mvmRect = New-Object System.Drawing.Rectangle(0, 0, 1024, 768)',
    '        $mvmData = $mvmBmp.LockBits($mvmRect, [System.Drawing.Imaging.ImageLockMode]::WriteOnly, $mvmBmp.PixelFormat)',
    '        [System.Runtime.InteropServices.Marshal]::Copy($mvmBytes, 4, $mvmData.Scan0, 1024 * 768 * 2)',
    '        $mvmBmp.UnlockBits($mvmData)',
    '        $mvmBmp.Save($mvmPicture, [System.Drawing.Imaging.ImageFormat]::Png)',
    '        $mvmBmp.Dispose()',
    '        Write-Output ("PICTURE " + $mvmPicture)',
    '      } catch {',
    '        Write-Output ("PICTURE_FAILED " + $_.Exception.Message)',
    '      }',
    '      if (($mvmReleaseAfter -gt 0) -and ($mvmSize -ge $mvmReleaseAfter)) {',
    '        try {',
    '          Restart-VM -VM $mvmVm -Force -ErrorAction Stop',
    '          Write-Output ("RESTARTED " + $mvmSize)',
    '        } catch {',
    '        }',
    '      }',
    '      Write-Output ("DIRECT_WAITING " + $mvmSize)',
    '      exit 0',
    '    }',
    '  }',
    '  Start-Sleep -Milliseconds 2000',
    '}',
    'Write-Output ("DIRECT_WAITING " + $mvmLastSize)',
    '',
  ]
    .join('\n',);
}
