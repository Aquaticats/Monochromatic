/**
 Ending Hyper-V machines by the machine's own identifier and the attempt's
 folder, never by a name, and removing the note only once the host proves the
 machine and folder gone.

 @module
 */

import { powerShellQuote, } from '@monochromatic-dev/shell-argument-core/ts/shell-quote.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { computerMark, } from '../computer-mark.ts';
import {
  collectEveryMachine,
  endEveryMachine,
  throwForSweep,
} from '../destroy-every-machine.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import type { DestroyTarget, } from '../types.ts';
import {
  hostsForBackend,
} from '../hosts/config.ts';
import { removeHostNote, } from '../hosts/host-note.ts';
import type { HostNote, } from '../hosts/host-note-json.ts';
import {
  removeDeadlineTaskScript,
} from './scheduled-task.ts';
import {
  readHyperVNotes,
  runHostPowerShell,
} from './operations.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

//region Script

/**
 PowerShell that ends every Hyper-V machine standing under one note's identifier
 or in its attempt folder, unregisters its deadline task, removes the folder,
 and prints `GONE` only after checking that neither a machine nor the folder
 remains.

 @param folder - attempt folder on the host

 @param machineId - machine's own identifier when the note is ready

 @returns PowerShell statements

 @example
 ```ts
 destroyMachineScript({
   folder: 'C:\\ProgramData\\mvm\\web-1',
   machineId: '7c6e0f8a-8a52-4c40-9a0e-9d0e2f29b123',
 });
 ```
 */
export function destroyMachineScript({
  folder,
  machineId,
}: {
  readonly folder: string;
  readonly machineId?: string;
},): string {
  /**
   Quoted attempt folder.
   */
  const quotedFolder = powerShellQuote(folder,);
  /**
   Lines collecting and ending machine objects, never looked up by name.
   */
  const lines: string[] = [
    '$ErrorActionPreference = \'SilentlyContinue\'',
    '$mvmMachines = @()',
  ];
  if (machineId !== undefined) {
    lines.push(
      `$mvmById = Get-VM -Id ${powerShellQuote(machineId,)} -ErrorAction SilentlyContinue`,
      'if ($null -ne $mvmById) { $mvmMachines += $mvmById }',
    );
  }
  lines.push(
    `$mvmFolder = ${quotedFolder}`,
    `$mvmByFolder = @(Get-VM | Where-Object { ($_.Path -eq $mvmFolder) -or $_.Path.StartsWith($mvmFolder + "\\", [StringComparison]::OrdinalIgnoreCase) })`,
    '$mvmMachines += $mvmByFolder',
    '$mvmSeen = @{}',
    'foreach ($mvmMachine in $mvmMachines) {',
    '  $mvmKey = $mvmMachine.Id.ToString()',
    '  if ($mvmSeen.ContainsKey($mvmKey)) { continue }',
    '  $mvmSeen[$mvmKey] = $true',
    // The disk goes with the machine, so it is switched off: a shutdown in good order would be waited for,
    //  which took 53 s for a Windows machine still in its first start.
    '  Stop-VM -VM $mvmMachine -Force -TurnOff -ErrorAction SilentlyContinue',
    '  Remove-VM -VM $mvmMachine -Force -ErrorAction SilentlyContinue',
    '}',
    ...(machineId === undefined ? [] : [removeDeadlineTaskScript({ machineId, },),]),
    'if (Test-Path -LiteralPath $mvmFolder) { Remove-Item -LiteralPath $mvmFolder -Recurse -Force -ErrorAction SilentlyContinue }',
    '$mvmLeft = @()',
    'foreach ($mvmKey in $mvmSeen.Keys) {',
    '  if ($null -ne (Get-VM -Id $mvmKey -ErrorAction SilentlyContinue)) { $mvmLeft += ("machine " + $mvmKey) }',
    '}',
    'if (Test-Path -LiteralPath $mvmFolder) { $mvmLeft += ("folder " + $mvmFolder) }',
    'if ($mvmLeft.Count -eq 0) { Write-Output \'GONE\' } else { Write-Output ("LEFT " + ($mvmLeft -join "; ")) }',
  );
  return lines.join('\n',);
}

/**
 Marker when the destroy script proved nothing remains.
 */
export const NO_DESTROY_LEFTOVER: unique symbol = Symbol('the destroy script proved nothing remains');

/**
 Parses what {@link destroyMachineScript} printed.

 @param stdout - script output

 @returns absent marker when nothing remains, or what is left

 @example
 ```ts
 parseDestroyOutcome('GONE\n'); // NO_DESTROY_LEFTOVER
 parseDestroyOutcome('LEFT machine mvm-web-1\n'); // 'machine mvm-web-1'
 ```
 */
export function parseDestroyOutcome(stdout: string,): string | typeof NO_DESTROY_LEFTOVER {
  for (const line of stdout.split('\n',)) {
    /**
     Trimmed line.
     */
    const trimmed = line.trim();
    if (trimmed === 'GONE')
      return NO_DESTROY_LEFTOVER;
    if (trimmed.startsWith('LEFT ',)) {
      return trimmed.slice('LEFT '.length,)
        .trim();
    }
  }
  return `the destroy script printed no result: ${stdout.trim()}`;
}

//endregion Script

//region Ending one machine

/**
 Ends one noted machine on a host by its identifier and attempt folder, removes
 its deadline task and folder, and removes its note only after the host proved
 both gone.

 @param alias - SSH alias of the host

 @param note - note of the machine to end

 @throws Error when something of the machine or folder remains

 @example
 ```ts
 await endOneNotedMachine({ alias: 'x13-win', note: readyNote });
 ```
 */
export async function endOneNotedMachine({
  alias,
  note,
}: {
  readonly alias: string;
  readonly note: HostNote;
},): Promise<void> {
  /**
   Logger scoped to this destroy.
   */
  const rl = tagged({
    tag: endOneNotedMachine.name,
    l,
  },);
  /**
   What the destroy script printed.
   */
  const answer = await runHostPowerShell({
    alias,
    deadlineMs: 120_000,
    script: destroyMachineScript({
      folder: note.folder,
      ...(note.state === 'ready' ? { machineId: note.machineId, } : {}),
    },),
  },);
  if (answer.status !== 0) {
    throw new Error(`ending machine ${note.name} on host ${alias} failed with status ${String(answer.status,)}: ${answer.stderr
      .trim()}`,);
  }
  /**
   What the host still holds, absent when it proved nothing remains.
   */
  const left = parseDestroyOutcome(answer.stdout,);
  if (left !== NO_DESTROY_LEFTOVER) {
    throw new Error(`ending machine ${note.name} on host ${alias} left ${left}; its note stays, and run mvm --backend hyper-v destroy ${note.name} again`,);
  }
  await removeHostNote({
    alias,
    attempt: note.attempt,
    name: note.name,
    os: 'windows',
  },);
  rl.info(`ended machine ${note.name} on host ${alias}`,);
}

//endregion Ending one machine

//region The command

/**
 Ends the machine one word names on a Hyper-V host: by its identifier when the
 reading is `id`, or by its name when the reading is `name` or absent, using the
 note's identifier and attempt folder to end it.

 @param by - reading the destroy asked for

 @param word - machine name or identifier the destroy named

 @throws Error when no single noted machine matches the word

 @example
 ```ts
 await destroyHyperVMachine({ by: 'name', word: 'web-1' });
 ```
 */
export async function destroyHyperVMachine({
  by,
  host,
  word,
}: DestroyTarget,): Promise<void> {
  if (by === 'run-name')
    refuseRunNameReading({ kind: 'hyper-v', },);
  /**
   Hosts the file names for the backend, or the one host the record routed to.
   */
  const hosts = await hostsForBackend({
    askAll: true,
    backend: 'hyper-v',
    ...(host === undefined ? {} : { host, }),
  },);
  /**
   Matching notes, each with its host.
   */
  const matches: {
    readonly alias: string;
    readonly note: HostNote
  }[] = [];
  for (const entry of hosts) {
    /**
     Notes standing on this host.
     */
    // oxlint-disable-next-line no-await-in-loop -- serial loop waits for each step before the next
    const notes = await readHyperVNotes(entry.alias,);
    for (const note of notes) {
      /**
       Whether this note matches the reading.
       */
      const matched = (by === 'id')
        ? ((note.state === 'ready') && (note.machineId === word))
        : (note.name === word);
      if (matched) {
        matches.push({
          alias: entry.alias,
          note,
        },);
      }
    }
  }
  if (matches.length === 0) {
    throw new Error((by === 'id')
      ? `no Hyper-V machine with identifier ${word} is recorded on any host: run mvm --backend hyper-v list`
      : `no Hyper-V machine named ${word} is recorded on any host: run mvm --backend hyper-v list`,);
  }
  for (const match of matches) {
    // oxlint-disable-next-line no-await-in-loop -- serial loop waits for each step before the next
    await endOneNotedMachine({
      alias: match.alias,
      note: match.note,
    },);
  }
}

/**
 One collected Hyper-V machine and the host its note stands on.
 */
type CollectedHyperVMachine = {
  readonly alias: string;
  readonly note: HostNote;
};

/**
 Names one host for a read failure.

 @param alias - host alias whose notes could not be read

 @returns sentence prefix naming the host

 @example
 ```ts
 hostEntryName({ alias: 'x13-win' }); // 'host x13-win'
 ```
 */
function hostEntryName({ alias }: { readonly alias: string; },): string {
  return `host ${alias}`;
}

/**
 Names one collected Hyper-V machine for a destroy failure.

 @param note - note standing on the host

 @returns its machine name

 @example
 ```ts
 collectedHyperVMachineName({ note }); // 'dev-01'
 ```
 */
function collectedHyperVMachineName({ note }: { readonly note: HostNote; },): string {
  return note.name;
}

/**
 Ends every machine this computer's notes record on every hyper-v host, leaving
 machines another computer made there untouched.

 @throws Error when a machine could not be proved gone

 @example
 ```ts
 await destroyAllHyperVMachines();
 ```
 */
export async function destroyAllHyperVMachines(): Promise<void> {
  /**
   Hosts the file names for the backend.
   */
  const hosts = await hostsForBackend({
    askAll: true,
    backend: 'hyper-v',
  },);
  /**
   This computer's mark.
   */
  const computer = await computerMark();
  /**
   This computer's noted machines and the hosts whose notes could not be read.
   */
  const collected = await collectEveryMachine({
    list: hosts,
    machinesOn: async function machinesOn(entry): Promise<readonly CollectedHyperVMachine[]> {
      /**
       Notes standing on this host.
       */
      const notes = await readHyperVNotes(entry.alias,);
      return notes
        .filter(function ownComputer(note,) {
          return note.computer === computer;
        },)
        .map(function onHost(note,) {
          return {
            alias: entry.alias,
            note,
          };
        },);
    },
    nameOf: hostEntryName,
  },);
  throwForSweep({
    standing: await endEveryMachine({
      end: endOneNotedMachine,
      machines: collected.machines,
      nameOf: collectedHyperVMachineName,
    },),
    unread: collected.failures,
  },);
}

//endregion The command
