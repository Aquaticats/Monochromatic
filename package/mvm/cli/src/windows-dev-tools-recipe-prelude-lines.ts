/**
 The shared functions and settings at the start of the Windows dev-tools install
 script: the dry-run marker check, verified downloads, archive extraction, the
 machine Path update and Windows long paths.

 @module
 */

import {
  WINDOWS_DEV_TOOLS_MANIFEST_PATH,
  WINDOWS_DEV_TOOLS_ROOT,
  WINDOWS_DEV_TOOLS_WORK_DIR,
} from './windows-dev-tools-pins.ts';
import {
  psQuoted,
  WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,
} from './windows-dev-tools-recipe-helpers.ts';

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
    `$Root = ${psQuoted(WINDOWS_DEV_TOOLS_ROOT,)}`,
    `$Marker = ${psQuoted(WINDOWS_DEV_TOOLS_MANIFEST_PATH,)}`,
    `$Digest = ${psQuoted(WINDOWS_DEV_TOOLS_DIGEST_PLACEHOLDER,)}`,
    `$Workspace = ${psQuoted(WINDOWS_DEV_TOOLS_WORK_DIR,)}`,
    `$Downloads = ${psQuoted(WINDOWS_DEV_TOOLS_DOWNLOADS_DIR,)}`,
    '$script:BakeStart = Get-Date',
    'if ((Test-Path -LiteralPath $Marker) -and ((Get-Content -LiteralPath $Marker -Raw) -match (\'(?m)^digest=\' + [regex]::Escape($Digest) + \'$\'))) {',
    '  Write-Output "mvm dev tools: digest $Digest is already installed"',
    '  exit 0',
    '}',
    'New-Item -ItemType Directory -Force -Path $Root, $Workspace, $Downloads | Out-Null',
    'function Get-VerifiedDownload {',
    '  param([string]$Url, [string]$Destination, [string]$Sha256)',
    '  if (-not (Test-Path -LiteralPath $Destination)) {',
    '    $mvmCurlEap = $ErrorActionPreference',
    '    $ErrorActionPreference = \'Continue\'',
    '    & curl.exe --fail --silent --show-error --location --retry 5 --retry-all-errors --output $Destination $Url 2>&1 | ForEach-Object { Write-Output ([string]$_) }',
    '    $mvmCurlCode = $LASTEXITCODE',
    '    $ErrorActionPreference = $mvmCurlEap',
    '    if ($mvmCurlCode -ne 0) { throw "mvm dev tools: download failed ($mvmCurlCode) from $Url" }',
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
    'if (-not (Get-Command tar.exe -ErrorAction SilentlyContinue)) { throw \'mvm dev tools: tar.exe is missing in the guest\' }',
    'function Expand-ArchiveTo {',
    '  param([string]$Archive, [string]$Destination, [int]$StripComponents)',
    '  if (Test-Path -LiteralPath $Destination) { Remove-Item -LiteralPath $Destination -Recurse -Force }',
    '  New-Item -ItemType Directory -Force -Path $Destination | Out-Null',
    '  if ($StripComponents -gt 0) {',
    '    & tar.exe -xf $Archive -C $Destination --strip-components=$StripComponents',
    '  } else {',
    '    & tar.exe -xf $Archive -C $Destination',
    '  }',
    '  if ($LASTEXITCODE -ne 0) { throw "mvm dev tools: could not extract $Archive" }',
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
    String.raw`& reg.exe add 'HKLM\SYSTEM\CurrentControlSet\Control\FileSystem' /v LongPathsEnabled /t REG_DWORD /d 1 /f | Out-Null`,
    'if ($LASTEXITCODE -ne 0) { throw \'mvm dev tools: could not enable Windows long paths\' }',
  ];
}

//endregion Prelude
