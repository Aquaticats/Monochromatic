/**
 Clean-up after a create whose connection or client was cut off.

 Hyper-V's `New-VM` goes on after the SSH connection is gone, so nothing may
 be looked for until the maker process on the host is ended or seen gone. The
 maker script wrote its process number and start time into the attempt folder
 as its first act; clean-up reads them there, ends that process or waits until
 it is gone, and only then looks for the machine by the attempt folder and,
 once the note is ready, by the machine's own identifier. Nothing is ever found
 or ended by name, and two quiet looks in a row are needed before the folder is
 removed, so a machine that appears seconds after the maker process ended is
 still found.

 @module
 */

import {
  powerShellQuote,
} from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import {
  endMakerProcessScript,
} from './maker-identity.ts';
import { removeDeadlineTaskScript, } from './scheduled-task.ts';

//region Constants

/**
 Default milliseconds clean-up waits for the maker process to end.
 */
export const DEFAULT_MAKER_WAIT_MILLISECONDS = 30_000;

/**
 How many settle gaps the whole loop may take: two quiet looks plus one round
 that found a machine, twice over, so a machine that appears late is still
 caught.
 */
const SETTLE_GAP_ALLOWANCE = 4;

/**
 Default milliseconds between two quiet looks for a machine the host was still
 making after the maker process ended.
 */
export const DEFAULT_SETTLE_MILLISECONDS = 2_000;

//endregion Constants

//region What clean-up answers

/**
 What clean-up of a cut-off create found.
 */
export type CutOffCreateOutcome = {
  /**
   Whether the maker process is gone.
   */
  readonly makerGone: boolean;
  /**
   Hyper-V identifiers of machines that lay in the attempt folder or stood
   under the note's identifier, and were ended.
   */
  readonly machines: readonly string[];
  /**
   Whether the attempt folder is gone.
   */
  readonly folderGone: boolean;
};

//endregion What clean-up answers

//region Script

/**
 PowerShell that reads the maker identity from the attempt folder, ends that
 maker process or waits until it is gone, looks for every machine whose files
 lie in the attempt folder or whose identifier the note names until two looks
 in a row find none, ends each with its deadline task, removes the folder, and
 prints one line per result.

 @param folder - attempt folder on the host

 @param machineId - machine's own identifier when the note is ready

 @param waitMilliseconds - longest wait for the maker process to end

 @param settleMilliseconds - gap between two quiet looks for a machine the
 host was still making after the maker process ended

 @returns PowerShell statements printing `MAKER_GONE` or `MAKER_LEFT`, a
 `MACHINE <id>` line per machine found, and `FOLDER_GONE` or `FOLDER_LEFT`

 @example
 ```ts
 const script = cutOffCreateCleanUpScript({ folder: 'C:\\ProgramData\\mvm\\m1-a1', waitMilliseconds: 10000 });
 ```
 */
export function cutOffCreateCleanUpScript({
  folder,
  leaveFoundMachines = false,
  machineId,
  settleMilliseconds = DEFAULT_SETTLE_MILLISECONDS,
  waitMilliseconds = DEFAULT_MAKER_WAIT_MILLISECONDS,
}: {
  readonly folder: string;
  readonly leaveFoundMachines?: boolean;
  readonly machineId?: string;
  readonly settleMilliseconds?: number;
  readonly waitMilliseconds?: number;
},): string {
  /**
   Quoted attempt folder.
   */
  const quotedFolder = powerShellQuote(folder,);
  /**
   Lines looking for machines in the attempt folder and, when the note is
   ready, under the machine's own identifier.
   */
  const findMachines = [
    `  $mvmRound += Get-VM | Where-Object { ($_.Path -eq ${quotedFolder}) -or $_.Path.StartsWith(${quotedFolder} + "\\", [StringComparison]::OrdinalIgnoreCase) }`,
    ...(machineId === undefined
      ? []
      : [`  $mvmRound += Get-VM | Where-Object { $_.Id.ToString() -eq ${powerShellQuote(machineId,)} }`,]),
  ];
  if (leaveFoundMachines) {
    return [
      '$mvmRound = @()',
      ...findMachines,
      '  $mvmRound = @($mvmRound | Sort-Object Id -Unique)',
      'if ($mvmRound.Count -gt 0) {',
      '  foreach ($mvmMachine in $mvmRound) { Write-Output ("MACHINE " + $mvmMachine.Id.ToString()) }',
      "  Write-Output 'FOLDER_LEFT'",
      '  exit 0',
      '}',
      endMakerProcessScript({
        folder,
        waitMilliseconds,
      },),
      '$mvmQuiet = $false',
      `$mvmDeadline = (Get-Date).AddMilliseconds(${String(waitMilliseconds + (settleMilliseconds * SETTLE_GAP_ALLOWANCE),)})`,
      'while ((Get-Date) -lt $mvmDeadline) {',
      '  $mvmRound = @()',
      ...findMachines,
      '  $mvmRound = @($mvmRound | Sort-Object Id -Unique)',
      '  if ($mvmRound.Count -eq 0) {',
      '    if ($mvmQuiet) { break }',
      '    $mvmQuiet = $true',
      '  } else {',
      '    foreach ($mvmMachine in $mvmRound) { Write-Output ("MACHINE " + $mvmMachine.Id.ToString()) }',
      "    Write-Output 'FOLDER_LEFT'",
      '    exit 0',
      '  }',
      `  Start-Sleep -Milliseconds ${String(settleMilliseconds,)}`,
      '}',
      `if (Test-Path -LiteralPath ${quotedFolder}) { Remove-Item -LiteralPath ${quotedFolder} -Recurse -Force -ErrorAction SilentlyContinue }`,
      `if (Test-Path -LiteralPath ${quotedFolder}) { Write-Output 'FOLDER_LEFT' } else { Write-Output 'FOLDER_GONE' }`,
    ]
      .join('\n',);
  }
  return [
    endMakerProcessScript({
      folder,
      waitMilliseconds,
    },),
    '$mvmQuiet = $false',
    `$mvmDeadline = (Get-Date).AddMilliseconds(${String(waitMilliseconds + (settleMilliseconds * SETTLE_GAP_ALLOWANCE),)})`,
    'while ((Get-Date) -lt $mvmDeadline) {',
    '  $mvmRound = @()',
    ...findMachines,
    '  $mvmRound = @($mvmRound | Sort-Object Id -Unique)',
    '  if ($mvmRound.Count -eq 0) {',
    '    if ($mvmQuiet) { break }',
    '    $mvmQuiet = $true',
    '  } else {',
    '    $mvmQuiet = $false',
    '    foreach ($mvmMachine in $mvmRound) {',
    '      $mvmFoundId = $mvmMachine.Id.ToString()',
    '      Stop-VM -VM $mvmMachine -Force -TurnOff -ErrorAction SilentlyContinue',
    '      Remove-VM -VM $mvmMachine -Force -ErrorAction SilentlyContinue',
    '      if ($null -ne (Get-VM -Id $mvmFoundId -ErrorAction SilentlyContinue)) { Write-Output ("MACHINE " + $mvmFoundId) }',
    ...(machineId === undefined
      ? []
      : [`      ${removeDeadlineTaskScript({ machineId, },)}`,]),
    '    }',
    '  }',
    `  Start-Sleep -Milliseconds ${String(settleMilliseconds,)}`,
    '}',
    `if (Test-Path -LiteralPath ${quotedFolder}) { Remove-Item -LiteralPath ${quotedFolder} -Recurse -Force -ErrorAction SilentlyContinue }`,
    `if (Test-Path -LiteralPath ${quotedFolder}) { Write-Output 'FOLDER_LEFT' } else { Write-Output 'FOLDER_GONE' }`,
  ]
    .join('\n',);
}

//endregion Script

//region Parsing

/**
 Parses what {@link cutOffCreateCleanUpScript} printed.

 @param stdout - script output

 @returns what clean-up found

 @example
 ```ts
 parseCutOffCreateOutcome('MAKER_GONE\nMACHINE abc\nFOLDER_GONE\n');
 ```
 */
export function parseCutOffCreateOutcome(stdout: string,): CutOffCreateOutcome {
  /**
   Non-empty trimmed output lines.
   */
  const lines = stdout
    .split('\n',)
    .map(function trimmed(line,) {
      return line.trim();
    },)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },);
  return {
    folderGone: lines.includes('FOLDER_GONE',),
    machines: lines
      .filter(function machine(line,) {
        return line.startsWith('MACHINE ',);
      },)
      .map(function id(line,) {
        return line.slice('MACHINE '.length,)
          .trim();
      },),
    makerGone: lines.includes('MAKER_GONE',),
  };
}

//endregion Parsing

//region Deciding

/**
 Whether clean-up proved nothing of the attempt remains: the maker process is
 gone and no machine stands in the attempt folder or by its identifier. A
 folder left beside neither is not proof of a machine, but it stays named.

 @param outcome - what clean-up found

 @returns whether nothing remains

 @example
 ```ts
 cutOffCreateCleared({ folderGone: false, machines: [], makerGone: true }); // true
 ```
 */
export function cutOffCreateCleared(outcome: CutOffCreateOutcome,): boolean {
  if (!outcome.makerGone)
    return false;
  /**
   Machines clean-up still found, any one of which means something remains.
   */
  const { machines, } = outcome;
  if (machines.length > 0)
    return false;
  return true;
}

//endregion Deciding
