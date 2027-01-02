/**
 The shared functions and settings at the start of the Windows dev-tools install
 script: the dry-run marker check, verified downloads, archive extraction, the
 machine Path update and Windows long paths.

 @module
 */

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  WINDOWS_DEV_TOOLS_MANIFEST_PATH,
  WINDOWS_DEV_TOOLS_ROOT,
  WINDOWS_DEV_TOOLS_WORK_DIR,
} from './windows-dev-tools-pins.ts';
import {
  WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,
} from './windows-dev-tools-recipe-helpers.ts';
import { windowsNativeProgramFunctionLines, } from './windows-native-program-lines.ts';

//region Constants

/**
 Downloads folder inside the guest's bake workspace.
 */
const WINDOWS_DEV_TOOLS_DOWNLOADS_DIR = `${WINDOWS_DEV_TOOLS_WORK_DIR}\\downloads`;

//endregion Constants

//region Prelude

/**
 The shared functions every part of the script uses.

 @returns PowerShell lines

 @example
 ```ts
 const lines = preludeLinesOf();
 ```
 */
export function preludeLinesOf(): readonly string[] {
  return [
    '$ErrorActionPreference = \'Stop\'',
    '$ProgressPreference = \'SilentlyContinue\'',
    `$Root = ${powerShellQuote(WINDOWS_DEV_TOOLS_ROOT,)}`,
    `$Marker = ${powerShellQuote(WINDOWS_DEV_TOOLS_MANIFEST_PATH,)}`,
    `$Digest = ${powerShellQuote(WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,)}`,
    `$Workspace = ${powerShellQuote(WINDOWS_DEV_TOOLS_WORK_DIR,)}`,
    `$Downloads = ${powerShellQuote(WINDOWS_DEV_TOOLS_DOWNLOADS_DIR,)}`,
    '$script:BakeStart = Get-Date',
    'if ((Test-Path -LiteralPath $Marker) -and ((Get-Content -LiteralPath $Marker -Raw) -match (\'(?m)^digest=\' + [regex]::Escape($Digest) + \'$\'))) {',
    '  Write-Output "mvm dev tools: digest $Digest is already installed"',
    '  exit 0',
    '}',
    'New-Item -ItemType Directory -Force -Path $Root, $Workspace, $Downloads | Out-Null',
    ...windowsNativeProgramFunctionLines(),
    'function Get-VerifiedDownload {',
    '  param([string]$Url, [string]$Destination, [string]$Sha256)',
    '  if (-not (Test-Path -LiteralPath $Destination)) {',
    '    Invoke-MvmNative -Name \'download\' -FilePath \'curl.exe\' -Arguments @(\'--fail\', \'--silent\', \'--show-error\', \'--location\', \'--retry\', \'5\', \'--retry-all-errors\', \'--output\', $Destination, $Url)',
    '  }',
    '  $actual = (Get-FileHash -LiteralPath $Destination -Algorithm SHA256).Hash.ToLowerInvariant()',
    '  if ($actual -ne $Sha256.ToLowerInvariant()) {',
    '    Remove-Item -LiteralPath $Destination -Force -ErrorAction SilentlyContinue',
    [
      '    throw "mvm dev tools: SHA-256 mismatch for $',
      '{Url}: expected $',
      '{Sha256}, got $',
      '{actual}"',
    ].join('',),
    '  }',
    '}',
    'function Get-PublishedDigest {',
    '  param([string]$Text, [string]$Archive)',
    String.raw`  foreach ($line in ($Text -split '\r?\n')) {`,
    String.raw`    $parts = @($line.Trim() -split '\s+' | Where-Object { $_ -ne '' })`,
    '    if (($parts.Length -ge 2) -and (($parts[1] -eq $Archive) -or ($parts[1] -eq (\'*\' + $Archive)))) {',
    '      return $parts[0]',
    '    }',
    '  }',
    '  throw ("mvm dev tools: the checksum file records no SHA-256 for " + $Archive)',
    '}',
    'function Get-GitHubAssetDigest {',
    '  param([string]$Text, [string]$Archive, [string]$Tool, [string]$Release)',
    '  $page = ConvertFrom-Json -InputObject $Text',
    '  $asset = @($page.assets | Where-Object { $_.name -eq $Archive })',
    '  if ($asset.Count -eq 0) {',
    '    throw ("mvm dev tools: the GitHub release answer for " + $Tool + " " + $Release + " lists no " + $Archive + " asset")',
    '  }',
    '  $digest = [string]$asset[0].digest',
    '  if ($digest -notmatch \'^sha256:[0-9a-fA-F]{64}$\') {',
    '    throw ("mvm dev tools: the GitHub release answer for " + $Tool + " " + $Release + " records no sha256 digest for " + $Archive)',
    '  }',
    '  return $digest.Substring(7)',
    '}',
    'if (-not (Get-Command tar.exe -ErrorAction SilentlyContinue)) { throw \'mvm dev tools: tar.exe is missing in the guest\' }',
    'function Expand-ArchiveTo {',
    '  param([string]$Archive, [string]$Destination, [int]$StripComponents)',
    '  if (Test-Path -LiteralPath $Destination) { Remove-Item -LiteralPath $Destination -Recurse -Force }',
    '  New-Item -ItemType Directory -Force -Path $Destination | Out-Null',
    '  if ($StripComponents -gt 0) {',
    '    Invoke-MvmNative -Name \'extract\' -FilePath \'tar.exe\' -Arguments @(\'-xf\', $Archive, \'-C\', $Destination, (\'--strip-components=\' + $StripComponents))',
    '  } else {',
    '    Invoke-MvmNative -Name \'extract\' -FilePath \'tar.exe\' -Arguments @(\'-xf\', $Archive, \'-C\', $Destination)',
    '  }',
    '}',
    'function Use-ToolPath {',
    '  param([string]$Directory)',
    '  $parts = @([Environment]::GetEnvironmentVariable(\'Path\', \'Machine\') -split \';\' | Where-Object { $_ -ne \'\' })',
    '  if (-not ($parts -contains $Directory)) {',
    '    [Environment]::SetEnvironmentVariable(\'Path\', (($parts + $Directory) -join \';\'), \'Machine\')',
    '  }',
    '  if (-not (($env:Path -split \';\') -contains $Directory)) {',
    '    $env:Path = "$Directory;$env:Path"',
    '  }',
    '}',
    String.raw`Invoke-MvmNative -Name 'long-paths' -FilePath 'reg.exe' -Arguments @('add', 'HKLM\SYSTEM\CurrentControlSet\Control\FileSystem', '/v', 'LongPathsEnabled', '/t', 'REG_DWORD', '/d', '1', '/f')`,
  ];
}

//endregion Prelude
