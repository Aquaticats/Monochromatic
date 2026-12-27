/**
 PowerShell that moves files into and out of one Windows machine under Hyper-V
 through PowerShell Direct, keeping every byte and reporting the guest file's
 SHA-256 hash and byte count for the caller's comparison.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';
import { HYPERV_WINDOWS_GUEST_USER, } from './windows-base-facts.ts';

/**
 PowerShell statements opening a credential from the password line and one
 PowerShell Direct session to the named machine.

 @param machineId - Hyper-V identifier of the machine

 @returns PowerShell statements defining `$mvmPw`, `$mvmCred`, `$mvmId` and `$mvmSession`

 @example
 ```ts
 sessionOpen({ machineId: 'abc' });
 ```
 */
function sessionOpen({ machineId, }: { readonly machineId: string; },): readonly string[] {
  return [
    '$mvmPw = [Console]::In.ReadLine()',
    '$mvmSec = ConvertTo-SecureString $mvmPw -AsPlainText -Force',
    `$mvmCred = New-Object System.Management.Automation.PSCredential(${powerShellSingleQuoted(HYPERV_WINDOWS_GUEST_USER,)}, $mvmSec)`,
    `$mvmId = ${powerShellSingleQuoted(machineId,)}`,
    '$mvmSession = New-PSSession -VMId $mvmId -Credential $mvmCred -ErrorAction Stop',
  ];
}

/**
 PowerShell that copies a file already uploaded to the host into the guest
 through PowerShell Direct, then prints the guest file's SHA-256 hash and byte
 count.

 @param machineId - Hyper-V identifier of the machine

 @param guestPath - destination path in the guest

 @param hostPath - source file path on the host

 @returns PowerShell statements

 @example
 ```ts
 windowsMachinePushScript({ machineId: 'abc', guestPath: 'C:\\Temp\\in.bin', hostPath: 'C:\\b\\in.bin' });
 ```
 */
export function windowsMachinePushScript({
  machineId,
  guestPath,
  hostPath,
}: {
  readonly machineId: string;
  readonly guestPath: string;
  readonly hostPath: string;
},): string {
  return [
    '# mvm-windows-push',
    '$ErrorActionPreference = \'Stop\'',
    ...sessionOpen({ machineId, },),
    `$mvmPath = ${powerShellSingleQuoted(guestPath,)}`,
    `$mvmHost = ${powerShellSingleQuoted(hostPath,)}`,
    'try {',
    '  Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock {',
    '    param($Path)',
    '    $parent = Split-Path -Parent $Path',
    '    if ($parent) { if (-not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Force -Path $parent | Out-Null } }',
    '  }',
    '  Copy-Item -LiteralPath $mvmHost -Destination $mvmPath -ToSession $mvmSession -Force -ErrorAction Stop',
    '  $mvmFacts = Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock {',
    '    param($Path)',
    '    $h = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash',
    '    $s = (Get-Item -LiteralPath $Path).Length',
    '    return ($h + \' \' + $s)',
    '  }',
    '  $mvmParts = ([string]$mvmFacts).Split(\' \')',
    '  Write-Output ("GUEST_SHA256 " + $mvmParts[0])',
    '  Write-Output ("GUEST_SIZE " + $mvmParts[1])',
    '} finally {',
    '  Remove-PSSession $mvmSession -ErrorAction SilentlyContinue | Out-Null',
    '}',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that copies one guest file to a host file through PowerShell
 Direct, prints its SHA-256 hash, byte count and base64 content lines.

 @param machineId - Hyper-V identifier of the machine

 @param guestPath - source path in the guest

 @param hostPath - destination file path on the host

 @returns PowerShell statements

 @example
 ```ts
 windowsMachinePullScript({ machineId: 'abc', guestPath: 'C:\\Temp\\out.bin', hostPath: 'C:\\b\\out.bin' });
 ```
 */
export function windowsMachinePullScript({
  machineId,
  guestPath,
  hostPath,
}: {
  readonly machineId: string;
  readonly guestPath: string;
  readonly hostPath: string;
},): string {
  return [
    '# mvm-windows-pull',
    '$ErrorActionPreference = \'Stop\'',
    ...sessionOpen({ machineId, },),
    `$mvmPath = ${powerShellSingleQuoted(guestPath,)}`,
    `$mvmHost = ${powerShellSingleQuoted(hostPath,)}`,
    'try {',
    '  $mvmInfo = Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock {',
    '    param($Path)',
    '    if (-not (Test-Path -LiteralPath $Path)) { return \'MISSING\' }',
    '    $h = (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash',
    '    $s = (Get-Item -LiteralPath $Path).Length',
    '    return ($h + \' \' + $s)',
    '  }',
    '  if ($mvmInfo -eq \'MISSING\') { Write-Output \'GUEST_MISSING\'; exit 2 }',
    '  $mvmParts = ([string]$mvmInfo).Split(\' \')',
    '  Write-Output ("GUEST_SHA256 " + $mvmParts[0])',
    '  Write-Output ("GUEST_SIZE " + $mvmParts[1])',
    '  Copy-Item -LiteralPath $mvmPath -Destination $mvmHost -FromSession $mvmSession -Force -ErrorAction Stop',
    '  $mvmBase64 = [Convert]::ToBase64String([System.IO.File]::ReadAllBytes($mvmHost))',
    '  $mvmOffset = 0',
    '  while ($mvmOffset -lt $mvmBase64.Length) {',
    '    $mvmLength = [Math]::Min(18000, $mvmBase64.Length - $mvmOffset)',
    '    Write-Output ("DATA " + $mvmBase64.Substring($mvmOffset, $mvmLength))',
    '    $mvmOffset += $mvmLength',
    '  }',
    '} finally {',
    '  Remove-PSSession $mvmSession -ErrorAction SilentlyContinue | Out-Null',
    '}',
    '',
  ]
    .join('\n',);
}

/**
 Reads the base64 chunks a pull script printed into base64 text.

 @param stdout - host script output

 @returns concatenated base64 text

 @example
 ```ts
 dataLinesText('DATA aGk=\n'); // 'aGk='
 ```
 */
export function dataLinesText(stdout: string,): string {
  /**
   Pieces collected in output order.
   */
  const pieces: string[] = [];
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed.startsWith('DATA '))
      pieces.push(trimmed.slice('DATA '.length,),);
  }
  return pieces.join('',);
}
