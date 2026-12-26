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
 PowerShell that writes the base64 file content read from standard input into
 the guest through PowerShell Direct in chunks, then prints the guest file's
 SHA-256 hash and byte count.

 @param machineId - Hyper-V identifier of the machine

 @param guestPath - destination path in the guest

 @returns PowerShell statements

 @example
 ```ts
 windowsMachinePushScript({ machineId: 'abc', guestPath: 'C:\\Temp\\in.bin' });
 ```
 */
export function windowsMachinePushScript({
  machineId,
  guestPath,
}: {
  readonly machineId: string;
  readonly guestPath: string;
},): string {
  return [
    '# mvm-windows-push',
    '$ErrorActionPreference = \'Stop\'',
    ...sessionOpen({ machineId, },),
    '$mvmForwarded = [Console]::In.ReadToEnd().Trim()',
    `$mvmPath = ${powerShellSingleQuoted(guestPath,)}`,
    'try {',
    '  Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock {',
    '    param($Path)',
    '    $parent = Split-Path -Parent $Path',
    '    if ($parent) { if (-not (Test-Path -LiteralPath $parent)) { New-Item -ItemType Directory -Force -Path $parent | Out-Null } }',
    '  }',
    '$mvmFirst = $true',
    '$mvmStart = 0',
    'do {',
    '  $mvmChunk = \'\'',
    '  if ($mvmStart -lt $mvmForwarded.Length) { $mvmChunk = $mvmForwarded.Substring($mvmStart, [Math]::Min(24000, $mvmForwarded.Length - $mvmStart)) }',
    '  Invoke-Command -Session $mvmSession -ArgumentList $mvmPath, $mvmChunk, $mvmFirst -ScriptBlock {',
    '    param($Path, $Chunk, $First)',
    '    $bytes = [Convert]::FromBase64String($Chunk)',
    '    $mode = [System.IO.FileMode]::Create',
    '    if (-not $First) { $mode = [System.IO.FileMode]::Append }',
    '    $stream = New-Object System.IO.FileStream($Path, $mode, [System.IO.FileAccess]::Write, [System.IO.FileShare]::None)',
    '    try { $stream.Write($bytes, 0, $bytes.Length) } finally { $stream.Dispose() }',
    '  }',
    '  $mvmFirst = $false',
    '  $mvmStart += 24000',
    '} while ($mvmStart -lt $mvmForwarded.Length)',
    '  $mvmHash = Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock { param($Path) (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash }',
    '  $mvmSize = Invoke-Command -Session $mvmSession -ArgumentList $mvmPath -ScriptBlock { param($Path) (Get-Item -LiteralPath $Path).Length }',
    '  Write-Output ("GUEST_SHA256 " + $mvmHash)',
    '  Write-Output ("GUEST_SIZE " + $mvmSize)',
    '} finally {',
    '  Remove-PSSession $mvmSession -ErrorAction SilentlyContinue | Out-Null',
    '}',
    '',
  ]
    .join('\n',);
}

/**
 PowerShell that reads one guest file through PowerShell Direct in chunks and
 prints its SHA-256 hash, byte count and base64 content lines.

 @param machineId - Hyper-V identifier of the machine

 @param guestPath - source path in the guest

 @returns PowerShell statements

 @example
 ```ts
 windowsMachinePullScript({ machineId: 'abc', guestPath: 'C:\\Temp\\out.bin' });
 ```
 */
export function windowsMachinePullScript({
  machineId,
  guestPath,
}: {
  readonly machineId: string;
  readonly guestPath: string;
},): string {
  return [
    '# mvm-windows-pull',
    '$ErrorActionPreference = \'Stop\'',
    ...sessionOpen({ machineId, },),
    `$mvmPath = ${powerShellSingleQuoted(guestPath,)}`,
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
    '  $mvmSize = [long]$mvmParts[1]',
    '  $mvmOffset = 0',
    '  while ($mvmOffset -lt $mvmSize) {',
    '    $mvmChunkText = Invoke-Command -Session $mvmSession -ArgumentList $mvmPath, $mvmOffset, 18000 -ScriptBlock {',
    '      param($Path, $Offset, $Length)',
    '      $stream = New-Object System.IO.FileStream($Path, [System.IO.FileMode]::Open, [System.IO.FileAccess]::Read, [System.IO.FileShare]::ReadWrite)',
    '      try {',
    '        $stream.Seek($Offset, [System.IO.SeekOrigin]::Begin) | Out-Null',
    '        $buffer = New-Object byte[] $Length',
    '        $read = $stream.Read($buffer, 0, $Length)',
    '        if ($read -le 0) { return \'\' }',
    '        if ($read -lt $Length) { $buffer = $buffer[0..($read - 1)] }',
    '        return [Convert]::ToBase64String($buffer)',
    '      } finally { $stream.Dispose() }',
    '    }',
    '    Write-Output ("DATA " + $mvmChunkText)',
    '    $mvmOffset += 18000',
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
