/**
 PowerShell program the Windows base maker asks the Hyper-V host to run while
 the built base disk boots its first start: a bounded PowerShell Direct look
 that saves a thumbnail picture of the screen when the wait lasts too long.

 @module
 */

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { HYPERV_WINDOWS_GUEST_USER, } from './windows-base-facts.ts';

/**
 PowerShell that asks PowerShell Direct for an answer until a deadline, with
 the base's password read from standard input's first line. Each attempt runs
 in a background job bounded to 8 seconds so a machine that is not ready cannot
 hold the look. When no answer comes within the stall span, it saves a
 thumbnail picture of the machine, says so and answers so the maker can report
 what it waits for.

 It prints one of `DIRECT_READY <computer name>`, `DIRECT_WAITING <seconds>` or
 `VM_GONE`, and beside a stall `STALL_WAITING <seconds>` with `PICTURE <path>`
 or `PICTURE_FAILED <reason>`.

 @param machineId - Hyper-V identifier of the machine

 @param picturePath - path the stall picture is saved at on the host

 @param stallSeconds - seconds without an answer before a picture is taken,
 zero to never take one

 @param waitSeconds - how long this call may ask

 @returns PowerShell statements

 @example
 ```ts
 const script = waitWindowsDirectScript({
   machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123',
   picturePath: 'C:\\ProgramData\\mvm\\base\\mvm-windows-stall-1.png',
   stallSeconds: 90,
   waitSeconds: 240,
 });
 ```
 */
export function waitWindowsDirectScript({
  machineId,
  picturePath,
  stallSeconds,
  waitSeconds,
}: {
  readonly machineId: string;
  readonly picturePath: string;
  readonly stallSeconds: number;
  readonly waitSeconds: number;
},): string {
  return [
    '# mvm-windows-direct',
    '$ErrorActionPreference = \'Stop\'',
    '$mvmPw = [Console]::In.ReadLine()',
    '$mvmSec = ConvertTo-SecureString $mvmPw -AsPlainText -Force',
    `$mvmCred = New-Object System.Management.Automation.PSCredential(${powerShellQuote(HYPERV_WINDOWS_GUEST_USER,)}, $mvmSec)`,
    `$mvmId = ${powerShellQuote(machineId,)}`,
    `$mvmPicture = ${powerShellQuote(picturePath,)}`,
    `$mvmStallSeconds = ${String(stallSeconds,)}`,
    `$mvmDeadline = (Get-Date).AddSeconds(${String(waitSeconds,)})`,
    '$mvmStart = Get-Date',
    '$mvmPictured = $false',
    'while ((Get-Date) -lt $mvmDeadline) {',
    '  $mvmVm = Get-VM -Id $mvmId -ErrorAction SilentlyContinue',
    '  if ($null -eq $mvmVm) { Write-Output \'VM_GONE\'; exit 3 }',
    '  if ($mvmVm.State -eq \'Running\') {',
    '    $mvmJob = $null',
    '    try {',
    '      $mvmJob = Start-Job -ScriptBlock { param($mvmArgId, $mvmArgCred) $mvmArgSession = New-PSSession -VMId $mvmArgId -Credential $mvmArgCred -ErrorAction Stop; try { Invoke-Command -Session $mvmArgSession -ScriptBlock { $env:COMPUTERNAME } -ErrorAction Stop } finally { Remove-PSSession $mvmArgSession -ErrorAction SilentlyContinue } } -ArgumentList $mvmId, $mvmCred',
    '      if (Wait-Job -Job $mvmJob -Timeout 8) {',
    '        $mvmName = Receive-Job -Job $mvmJob -ErrorAction Stop',
    '        Remove-Job -Job $mvmJob -Force',
    '        $mvmJob = $null',
    '        if ($null -ne $mvmName) {',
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
    '  if ((-not $mvmPictured) -and ($mvmStallSeconds -gt 0)) {',
    '    $mvmIdle = ((Get-Date) - $mvmStart).TotalSeconds',
    '    if ($mvmIdle -ge $mvmStallSeconds) {',
    '      $mvmPictured = $true',
    '      Write-Output ("STALL_WAITING " + [int]$mvmIdle)',
    '      try {',
    String.raw`        $mvmCs = Get-WmiObject -Namespace root\virtualization\v2 -Class Msvm_ComputerSystem -Filter ("Name='" + $mvmId + "'") -ErrorAction Stop`,
    String.raw`        $mvmVsms = Get-WmiObject -Namespace root\virtualization\v2 -Class Msvm_VirtualSystemManagementService -ErrorAction Stop`,
    '        $mvmThumb = $mvmVsms.GetVirtualSystemThumbnailImage($mvmCs, 1024, 768)',
    '        $mvmBytes = $null',
    '        if ($mvmThumb -is [byte[]]) { $mvmBytes = $mvmThumb } elseif ($null -ne $mvmThumb.ImageData) { $mvmBytes = $mvmThumb.ImageData } elseif ($null -ne $mvmThumb.ThumbnailImage) { $mvmBytes = $mvmThumb.ThumbnailImage }',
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
    '      Write-Output ("DIRECT_WAITING " + [int]$mvmIdle)',
    '      exit 0',
    '    }',
    '  }',
    '  Start-Sleep -Milliseconds 2000',
    '}',
    'Write-Output ("DIRECT_WAITING " + [int]((Get-Date) - $mvmStart).TotalSeconds)',
    '',
  ]
    .join('\n',);
}
