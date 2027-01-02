/**
 PowerShell programs the Windows base maker asks the Hyper-V host to run:
 keeping the evaluation ISO, checking the SSH session's rights to mount and
 apply images, and keeping the base's password.

 Every script whose work needs the base's password reads it from standard
 input, so the password never appears on a command line or in a process list.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import { windowsNativeProgramFunctionLines, } from '@monochromatic-dev/mvm-dev-tools-recipe/ts/windows-native-program-lines.ts';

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
    ...windowsNativeProgramFunctionLines(),
    `$mvmIso = ${powerShellSingleQuoted(isoPath,)}`,
    `$mvmWant = ${powerShellSingleQuoted(sha256.toLowerCase(),)}`,
    'function Get-MvmHash([string]$Path) { (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLower() }',
    'if (Test-Path -LiteralPath $mvmIso) {',
    '  if ((Get-MvmHash $mvmIso) -eq $mvmWant) { Write-Output \'ISO_PRESENT\'; exit 0 }',
    '  Remove-Item -LiteralPath $mvmIso -Force',
    '}',
    '$mvmPart = "$mvmIso.partial"',
    'if (Test-Path -LiteralPath $mvmPart) { Remove-Item -LiteralPath $mvmPart -Force }',
    `Invoke-MvmNative -Name 'download' -FilePath 'curl.exe' -Arguments @('--location', '--fail', '--silent', '--show-error', '--output', $mvmPart, ${powerShellSingleQuoted(url,)})`,
    'if ((Get-MvmHash $mvmPart) -ne $mvmWant) { Remove-Item -LiteralPath $mvmPart -Force; throw \'the evaluation ISO did not match the digest mvm records\' }',
    'Move-Item -LiteralPath $mvmPart -Destination $mvmIso -Force',
    'Write-Output \'ISO_DOWNLOADED\'',
    '',
  ]
    .join('\n',);
}

//endregion Keeping the evaluation ISO

//region Checking rights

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
    ...windowsNativeProgramFunctionLines(),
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
    String.raw`  $mvmWim = $mvmVol.Path + 'sources\install.wim'`,
    String.raw`  if (-not (Test-Path -LiteralPath $mvmWim)) { throw ("the evaluation ISO has no sources\install.wim at " + $mvmWim) }`,
    '  Invoke-MvmNative -Name \'dism\' -FilePath \'dism.exe\' -Arguments @(\'/Get-ImageInfo\', (\'/ImageFile:\' + $mvmWim), \'/English\')',
    '  Write-Output \'RIGHTS_OK\'',
    '} finally {',
    '  if ($mvmMounted) { Write-Output ("MVM_ABOUT: dismount ISO " + $mvmIso); Dismount-DiskImage -ImagePath $mvmIso -ErrorAction SilentlyContinue | Out-Null }',
    '}',
    '',
  ]
    .join('\n',);
}

//endregion Checking rights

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
    ...windowsNativeProgramFunctionLines(),
    '$mvmPw = [Console]::In.ReadLine()',
    `$mvmPath = ${powerShellSingleQuoted(path,)}`,
    'New-Item -ItemType Directory -Force -Path (Split-Path -Parent $mvmPath) | Out-Null',
    '$mvmJson = @{ password = $mvmPw } | ConvertTo-Json -Compress',
    '[System.IO.File]::WriteAllText($mvmPath, $mvmJson)',
    '$mvmMe = [System.Security.Principal.WindowsIdentity]::GetCurrent().Name',
    'Invoke-MvmNative -Name \'icacls\' -FilePath \'icacls.exe\' -Arguments @($mvmPath, \'/inheritance:r\', \'/grant:r\', ($mvmMe + \':F\'), \'/grant:r\', \'SYSTEM:F\')',
    'Write-Output \'CREDENTIALS_STORED\'',
    '',
  ]
    .join('\n',);
}

//endregion Credentials
