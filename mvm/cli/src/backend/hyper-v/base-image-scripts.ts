/**
 PowerShell scripts the Hyper-V base image asks the Windows host to run:
 inspect, hash, mark read-only, remove, and read child disks' parent paths.

 @module
 */

import { powerShellSingleQuoted, } from './maker-identity.ts';

//region Constants

/**
 Output word the inspect script prints when the disk file stands without its
 record.
 */
export const BASE_WITHOUT_RECORD_WORD = 'BASE_WITHOUT_META';

/**
 Output word the inspect script prints when the disk file stands not there.
 */
export const BASE_ABSENT_WORD = 'ABSENT';

/**
 Prefix of the length line the inspect script prints before the record text.
 */
export const BASE_LENGTH_PREFIX = 'LENGTH ';

/**
 Prefix of each `ParentPath` line the child disk script prints.
 */
export const CHILD_PARENT_PREFIX = 'PARENT ';

//endregion Constants

//region Scripts

/**
 PowerShell that inspects one base disk and its record, printing the disk's
 length line and the record text, or one word when either stands not there.

 @param file - base disk path

 @param recordPath - record path

 @returns PowerShell statements

 @example
 ```ts
 inspectBaseScript({ file: 'C:\\ProgramData\\mvm\\base\\b.vhdx', recordPath: 'C:\\ProgramData\\mvm\\base\\b.vhdx.json' });
 ```
 */
export function inspectBaseScript({
  file,
  recordPath,
}: {
  readonly file: string;
  readonly recordPath: string;
},): string {
  return [
    '# mvm-base-inspect',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    `$mvmBaseMeta = ${powerShellSingleQuoted(recordPath,)}`,
    'if ((Test-Path -LiteralPath $mvmBaseFile) -and (Test-Path -LiteralPath $mvmBaseMeta)) {',
    `  Write-Output ("${BASE_LENGTH_PREFIX}" + (Get-Item -LiteralPath $mvmBaseFile).Length)`,
    '  [Console]::Out.Write([IO.File]::ReadAllText($mvmBaseMeta))',
    '} elseif (Test-Path -LiteralPath $mvmBaseFile) {',
    `  Write-Output '${BASE_WITHOUT_RECORD_WORD}'`,
    '} else {',
    `  Write-Output '${BASE_ABSENT_WORD}'`,
    '}',
  ]
    .join('\n',);
}

/**
 PowerShell that prints the SHA-256 of one uploaded base disk.

 @param file - base disk path

 @returns PowerShell statements

 @example
 ```ts
 hashBaseScript({ file: 'C:\\ProgramData\\mvm\\base\\b.vhdx' });
 ```
 */
export function hashBaseScript({ file, }: { readonly file: string; },): string {
  return [
    '# mvm-base-hash',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    'Write-Output ((Get-FileHash -LiteralPath $mvmBaseFile -Algorithm SHA256).Hash)',
  ]
    .join('\n',);
}

/**
 PowerShell that sets the read-only attribute on a finished base disk.

 @param file - base disk path

 @returns PowerShell statements

 @example
 ```ts
 markBaseReadOnlyScript({ file: 'C:\\ProgramData\\mvm\\base\\b.vhdx' });
 ```
 */
export function markBaseReadOnlyScript({ file, }: { readonly file: string; },): string {
  return [
    '# mvm-base-readonly',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    '$mvmBaseItem = Get-Item -LiteralPath $mvmBaseFile',
    '$mvmBaseItem.IsReadOnly = $true',
  ]
    .join('\n',);
}

/**
 PowerShell that removes one base disk and its record, force included so a
 read-only disk goes too, and prints whether the disk is gone.

 @param file - base disk path

 @param recordPath - record path

 @returns PowerShell statements

 @example
 ```ts
 removeBaseScript({ file: 'C:\\ProgramData\\mvm\\base\\b.vhdx', recordPath: 'C:\\ProgramData\\mvm\\base\\b.vhdx.json' });
 ```
 */
export function removeBaseScript({
  file,
  recordPath,
}: {
  readonly file: string;
  readonly recordPath: string;
},): string {
  return [
    '# mvm-base-remove',
    `$mvmBaseFile = ${powerShellSingleQuoted(file,)}`,
    `$mvmBaseMeta = ${powerShellSingleQuoted(recordPath,)}`,
    '$mvmItem = Get-Item -LiteralPath $mvmBaseFile -ErrorAction SilentlyContinue',
    'if ($null -ne $mvmItem) { $mvmItem.IsReadOnly = $false }',
    'Remove-Item -LiteralPath $mvmBaseFile -Force -ErrorAction SilentlyContinue',
    'Remove-Item -LiteralPath $mvmBaseMeta -Force -ErrorAction SilentlyContinue',
    'if (Test-Path -LiteralPath $mvmBaseFile) { Write-Output \'BASE_LEFT\' } else { Write-Output \'BASE_GONE\' }',
  ]
    .join('\n',);
}

/**
 PowerShell that prints the `ParentPath` of every VHDX disk under mvm's folder
 that has one, so a renewal can tell which old bases children still stand on.

 @param root - mvm's folder on the host

 @returns PowerShell statements

 @example
 ```ts
 childParentPathsScript({ root: 'C:\\ProgramData\\mvm' });
 ```
 */
export function childParentPathsScript({ root, }: { readonly root: string; },): string {
  return [
    '# mvm-base-child-parents',
    `$mvmBaseRoot = ${powerShellSingleQuoted(root,)}`,
    'Get-ChildItem -LiteralPath $mvmBaseRoot -Recurse -Filter *.vhdx -ErrorAction SilentlyContinue | ForEach-Object {',
    '  $mvmDisk = Get-VHD -Path $_.FullName -ErrorAction SilentlyContinue',
    `  if (($null -ne $mvmDisk) -and $mvmDisk.ParentPath) { Write-Output ("${CHILD_PARENT_PREFIX}" + $mvmDisk.ParentPath) }`,
    '}',
  ]
    .join('\n',);
}

//endregion Scripts
