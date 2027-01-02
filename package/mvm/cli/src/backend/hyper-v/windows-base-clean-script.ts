/**
 PowerShell that gives back everything one Windows base attempt may have
 mounted or created, from the exact paths the making record names.

 @module
 */


import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';

/**
 Paths one Windows base attempt may leave behind, each named by the making
 record so cleanup touches nothing else.
 */
export type WindowsBaseAttemptPaths = {
  readonly answerPath?: string;
  readonly diskPath?: string;
  readonly efiFolder?: string;
  readonly finalPath?: string;
  readonly isoPath?: string;
  readonly machineFolder?: string;
  readonly recordPath?: string;
  readonly windowsFolder?: string;
  readonly workFolder?: string;
};

/**
 PowerShell that gives back everything one Windows base attempt may hold: any
 partition access path and mounted disk under its work folder, the evaluation
 ISO, its temporary machine, its work folder, its answer file and its unfinished
 base disk. Every path must lie under mvm's base folder; every mount and delete
 prints `MVM_ABOUT: ...` first. It answers `CLEAN_DONE`.

 @param root - mvm's base folder on the host; every path must lie under it

 @param paths - exact paths the making record or the failed maker names

 @returns PowerShell statements

 @example
 ```ts
 const script = cleanWindowsBaseAttemptScript({ root: 'C:\\ProgramData\\mvm\\base', paths: { workFolder: 'C:\\ProgramData\\mvm\\base\\mvm-windows-work-1' } });
 ```
 */
export function cleanWindowsBaseAttemptScript({
  paths,
  root,
}: {
  readonly paths: WindowsBaseAttemptPaths;
  readonly root: string;
},): string {
  /**
   Optional path parameters as PowerShell assignments.
   */
  const assignments: string[] = [];
  for (const [name, value,] of [
    [
      '$mvmDisk',
      paths.diskPath,
    ],
    [
      '$mvmWork',
      paths.workFolder,
    ],
    [
      '$mvmEfi',
      paths.efiFolder,
    ],
    [
      '$mvmWin',
      paths.windowsFolder,
    ],
    [
      '$mvmMachine',
      paths.machineFolder,
    ],
    [
      '$mvmAnswer',
      paths.answerPath,
    ],
    [
      '$mvmFinal',
      paths.finalPath,
    ],
    [
      '$mvmRecord',
      paths.recordPath,
    ],
    [
      '$mvmIso',
      paths.isoPath,
    ],
  ] as const) {
    assignments.push(`${name} = ${value === undefined ? '\'\'' : powerShellQuote(value,)}`,);
  }
  return [
    '# mvm-windows-clean',
    '$ErrorActionPreference = \'Stop\'',
    `$mvmRoot = ${powerShellQuote(root,)}`,
    ...assignments,
    'foreach ($mvmPath in @($mvmDisk, $mvmWork, $mvmEfi, $mvmWin, $mvmMachine, $mvmAnswer, $mvmFinal, $mvmRecord, $mvmIso)) {',
    String.raw`  if (($mvmPath -ne '') -and (-not $mvmPath.StartsWith(($mvmRoot.TrimEnd('\') + '\'), [StringComparison]::OrdinalIgnoreCase))) { throw ("refusing to touch a path outside mvm's base folder: " + $mvmPath) }`,
    '}',
    'if (($mvmEfi -ne \'\') -or ($mvmWin -ne \'\')) {',
    '  foreach ($mvmPart in @(Get-Partition -ErrorAction SilentlyContinue)) {',
    '    foreach ($mvmAccess in @($mvmPart.AccessPaths)) {',
    '      if (([string]$mvmAccess -eq $mvmEfi) -and ($mvmEfi -ne \'\')) { Write-Output ("MVM_ABOUT: remove partition access path " + $mvmEfi); Remove-PartitionAccessPath -InputObject $mvmPart -AccessPath $mvmEfi -ErrorAction SilentlyContinue }',
    '      if (([string]$mvmAccess -eq $mvmWin) -and ($mvmWin -ne \'\')) { Write-Output ("MVM_ABOUT: remove partition access path " + $mvmWin); Remove-PartitionAccessPath -InputObject $mvmPart -AccessPath $mvmWin -ErrorAction SilentlyContinue }',
    '    }',
    '  }',
    '}',
    'if (($mvmDisk -ne \'\') -and (Test-Path -LiteralPath $mvmDisk)) { $mvmVhd = Get-VHD -Path $mvmDisk -ErrorAction SilentlyContinue; if (($null -ne $mvmVhd) -and $mvmVhd.Attached) { Write-Output ("MVM_ABOUT: dismount VHD " + $mvmDisk); Dismount-VHD -Path $mvmDisk -ErrorAction SilentlyContinue } }',
    'if ($mvmIso -ne \'\') { $mvmIsoImage = Get-DiskImage -ImagePath $mvmIso -ErrorAction SilentlyContinue; if (($null -ne $mvmIsoImage) -and $mvmIsoImage.Attached) { Write-Output ("MVM_ABOUT: dismount ISO " + $mvmIso); Dismount-DiskImage -ImagePath $mvmIso -ErrorAction SilentlyContinue | Out-Null } }',
    'if ($mvmMachine -ne \'\') {',
    String.raw`  $mvmVmOld = @(Get-VM -ErrorAction SilentlyContinue | Where-Object { ($_.Path -eq $mvmMachine) -or $_.Path.StartsWith($mvmMachine + '\', [StringComparison]::OrdinalIgnoreCase) })`,
    '  foreach ($mvmOne in $mvmVmOld) { Write-Output ("MVM_ABOUT: remove machine " + $mvmOne.Name); Stop-VM -VM $mvmOne -Force -TurnOff -ErrorAction SilentlyContinue; Remove-VM -VM $mvmOne -Force -ErrorAction SilentlyContinue }',
    '  if (Test-Path -LiteralPath $mvmMachine) { Write-Output ("MVM_ABOUT: delete folder " + $mvmMachine); Remove-Item -LiteralPath $mvmMachine -Recurse -Force -ErrorAction SilentlyContinue }',
    '}',
    'if (($mvmAnswer -ne \'\') -and (Test-Path -LiteralPath $mvmAnswer)) { Write-Output ("MVM_ABOUT: delete file " + $mvmAnswer); Remove-Item -LiteralPath $mvmAnswer -Force -ErrorAction SilentlyContinue }',
    'if (($mvmWork -ne \'\') -and (Test-Path -LiteralPath $mvmWork)) { Write-Output ("MVM_ABOUT: delete folder " + $mvmWork); Remove-Item -LiteralPath $mvmWork -Recurse -Force -ErrorAction SilentlyContinue }',
    'if (($mvmFinal -ne \'\') -and (Test-Path -LiteralPath $mvmFinal)) { $mvmItem = Get-Item -LiteralPath $mvmFinal -ErrorAction SilentlyContinue; if ($null -ne $mvmItem) { $mvmItem.IsReadOnly = $false }; Write-Output ("MVM_ABOUT: delete base disk " + $mvmFinal); Remove-Item -LiteralPath $mvmFinal -Force -ErrorAction SilentlyContinue }',
    'if (($mvmRecord -ne \'\') -and (Test-Path -LiteralPath $mvmRecord)) { Write-Output ("MVM_ABOUT: delete record " + $mvmRecord); Remove-Item -LiteralPath $mvmRecord -Force -ErrorAction SilentlyContinue }',
    'Write-Output \'CLEAN_DONE\'',
    '',
  ]
    .join('\n',);
}
