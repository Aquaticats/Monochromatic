/**
 PowerShell that waits for PowerShell Direct, renames a Windows machine and runs
 one command in it under Hyper-V through PowerShell Direct.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import { HYPERV_WINDOWS_GUEST_USER, } from './windows-base-facts.ts';
import {
  sessionCloseStatement,
  windowsCredentialStatements,
  windowsMachineCommandBody,
  windowsSessionOpenStatements,
} from './windows-machine-scripts.ts';

//region Waiting and renaming

/**
 PowerShell that waits for PowerShell Direct to answer, prints
 `DIRECT_READY <computer name>`, `DIRECT_WAITING`, or `VM_GONE`, and saves a
 thumbnail of the machine when the wait ends unanswered.

 @param machineId - Hyper-V identifier of the machine

 @param name - mvm machine name, for the failure sentence beside a missing picture

 @param picturePath - file path the thumbnail is saved at on the host

 @param waitSeconds - how long this look may wait

 @returns PowerShell statements

 @example
 ```ts
 windowsMachineDirectScript({ machineId: 'abc', name: 'win-1', picturePath: 'C:\\a.png', waitSeconds: 30 });
 ```
 */
export function windowsMachineDirectScript({
  machineId,
  name,
  picturePath,
  waitSeconds,
}: {
  readonly machineId: string;
  readonly name: string;
  readonly picturePath: string;
  readonly waitSeconds: number;
},): string {
  return [
    `# mvm-windows-machine-direct ${name}`,
    '$ErrorActionPreference = \'Stop\'',
    ...windowsCredentialStatements({ machineId, },),
    `$mvmPicture = ${powerShellSingleQuoted(picturePath,)}`,
    `$mvmDeadline = (Get-Date).AddSeconds(${String(waitSeconds,)})`,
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
    '  Start-Sleep -Milliseconds 2000',
    '}',
    'if ($mvmPicture -ne \'\') {',
    '  try {',
    String.raw`    $mvmCs = Get-WmiObject -Namespace root\virtualization\v2 -Class Msvm_ComputerSystem -Filter ("Name='" + $mvmId + "'") -ErrorAction Stop`,
    String.raw`    $mvmVsms = Get-WmiObject -Namespace root\virtualization\v2 -Class Msvm_VirtualSystemManagementService -ErrorAction Stop`,
    '    $mvmThumb = $mvmVsms.GetVirtualSystemThumbnailImage($mvmCs, 1024, 768)',
    '    $mvmBytes = $null',
    '    if ($mvmThumb -is [byte[]]) { $mvmBytes = $mvmThumb } elseif ($null -ne $mvmThumb.ImageData) { $mvmBytes = $mvmThumb.ImageData } elseif ($null -ne $mvmThumb.ThumbnailImage) { $mvmBytes = $mvmThumb.ThumbnailImage }',
    '    if ($null -eq $mvmBytes) { throw \'the thumbnail call returned no picture\' }',
    '    Add-Type -AssemblyName System.Drawing',
    '    $mvmBmp = New-Object System.Drawing.Bitmap(1024, 768, [System.Drawing.Imaging.PixelFormat]::Format16bppRgb565)',
    '    $mvmRect = New-Object System.Drawing.Rectangle(0, 0, 1024, 768)',
    '    $mvmData = $mvmBmp.LockBits($mvmRect, [System.Drawing.Imaging.ImageLockMode]::WriteOnly, $mvmBmp.PixelFormat)',
    '    [System.Runtime.InteropServices.Marshal]::Copy($mvmBytes, 4, $mvmData.Scan0, 1024 * 768 * 2)',
    '    $mvmBmp.UnlockBits($mvmData)',
    '    $mvmBmp.Save($mvmPicture, [System.Drawing.Imaging.ImageFormat]::Png)',
    '    $mvmBmp.Dispose()',
    '    Write-Output ("PICTURE " + $mvmPicture)',
    '  } catch {',
    '    Write-Output ("PICTURE_FAILED " + $_.Exception.Message)',
    '  }',
    '}',
    `Write-Output 'DIRECT_WAITING 0'`,
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that renames the Windows computer and restarts it, printing
 `RENAME_REQUESTED` once the request was sent.

 @param machineId - Hyper-V identifier of the machine

 @param newName - unique computer name to take

 @returns PowerShell statements

 @example
 ```ts
 windowsMachineRenameScript({ machineId: 'abc', newName: 'mvm-win-1' });
 ```
 */
export function windowsMachineRenameScript({
  machineId,
  newName,
}: {
  readonly machineId: string;
  readonly newName: string;
},): string {
  return [
    '# mvm-windows-machine-rename',
    '$ErrorActionPreference = \'Stop\'',
    ...windowsSessionOpenStatements({ machineId, },),
    'try {',
    `  Invoke-Command -Session $mvmSession -ScriptBlock { param($mvmNewName) Rename-Computer -NewName $mvmNewName -Force -ErrorAction Stop; Restart-Computer -Force -ErrorAction SilentlyContinue } -ArgumentList ${powerShellSingleQuoted(newName,)} -ErrorAction Stop`,
    '} catch {',
    '}',
    sessionCloseStatement(),
    'Write-Output \'RENAME_REQUESTED\'',
    '',
  ]
    .join('\n',);
}

//endregion Waiting and renaming

//region Commands

/**
 PowerShell that runs one command in the guest through PowerShell Direct and
 prints its exit code and both streams as base64 text, keeping every byte
 including the last newline.

 @param machineId - Hyper-V identifier of the machine

 @param words - words the caller gave after `--`

 @returns PowerShell statements

 @example
 ```ts
 windowsMachineExecScript({ machineId: 'abc', words: ['Write-Output', 'hi'] });
 ```
 */
export function windowsMachineExecScript({
  machineId,
  words,
}: {
  readonly machineId: string;
  readonly words: readonly string[];
},): string {
  /**
   Body script encoded UTF-16LE as PowerShell's encoded command takes.
   */
  const encodedBody = Buffer.from(
    windowsMachineCommandBody({ words, },),
    'utf16le',
  )
    .toString('base64',);
  return [
    '# mvm-windows-exec',
    '$ErrorActionPreference = \'Stop\'',
    ...windowsSessionOpenStatements({ machineId, },),
    '$mvmForwarded = [Console]::In.ReadToEnd().Trim()',
    `$mvmBody = ${powerShellSingleQuoted(encodedBody,)}`,
    'try {',
    '  $mvmResult = Invoke-Command -Session $mvmSession -ArgumentList $mvmBody, $mvmForwarded -ScriptBlock {',
    '    param($EncodedBody, $InputBase64)',
    '    $psi = New-Object System.Diagnostics.ProcessStartInfo',
    '    $psi.FileName = \'powershell.exe\'',
    '    $psi.Arguments = \'-NoProfile -NonInteractive -EncodedCommand \' + $EncodedBody',
    '    $psi.UseShellExecute = $false',
    '    $psi.RedirectStandardOutput = $true',
    '    $psi.RedirectStandardError = $true',
    '    $psi.RedirectStandardInput = $true',
    '    $psi.CreateNoWindow = $true',
    '    $p = [System.Diagnostics.Process]::Start($psi)',
    '    if ($InputBase64) { $inBytes = [Convert]::FromBase64String($InputBase64); $p.StandardInput.BaseStream.Write($inBytes, 0, $inBytes.Length); $p.StandardInput.BaseStream.Flush() }',
    '    $p.StandardInput.Close()',
    '    $out = New-Object System.IO.MemoryStream',
    '    $err = New-Object System.IO.MemoryStream',
    '    $outTask = $p.StandardOutput.BaseStream.CopyToAsync($out)',
    '    $errTask = $p.StandardError.BaseStream.CopyToAsync($err)',
    '    $p.WaitForExit()',
    '    $outTask.Wait()',
    '    $errTask.Wait()',
    '    return [pscustomobject]@{ Code = $p.ExitCode; Out = [Convert]::ToBase64String($out.ToArray()); Err = [Convert]::ToBase64String($err.ToArray()) }',
    '  }',
    '  Write-Output ("MVM_EXIT " + $mvmResult.Code)',
    '  Write-Output ("MVM_OUT " + $mvmResult.Out)',
    '  Write-Output ("MVM_ERR " + $mvmResult.Err)',
    '} finally {',
    `  ${sessionCloseStatement()}`,
    '}',
    '',
  ]
    .join('\n',);
}


//endregion Commands
