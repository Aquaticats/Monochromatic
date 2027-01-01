/**
 The one line a finished create or clone prints to say its machine is ready and
 which command reaches it next.

 Every backend spells its own backend word in the command, because no backend is
 the default and a command without `--backend` is refused. A backend whose
 interactive shell is refused gets an `exec` hint with a command that works on
 its guest instead; the rest get their `shell` command.

 @module
 */

import type {
  AUTO_BACKEND_KIND,
  BackendKind,
} from './backend/types.ts';
import type { OsFamily, } from './registry.ts';
import type { RentalKind, } from './backend/rental-kind.ts';

//region Shapes

/**
 Backend names that print a ready line themselves.

 The virtual provider prints the ready line of the concrete provider that took
 the machine, so its own name never stands in this list.
 */
export type ReadyBackendKind = Exclude<BackendKind, typeof AUTO_BACKEND_KIND>;

/**
 What a create or clone knows about the ready machine, from backend facts the
 line must keep.
 
 @example
 ```ts
 const input: ReadyLineInput = {
   backend: 'gcloud',
   cloud: 'Google Cloud',
   machineType: 'n4-highcpu-4',
   name: 'dev-01',
   notes: ['SPOT', 'RUNNING'],
   zone: 'northamerica-northeast1-a',
 };
 ```
 */
export type ReadyLineInput = {
  /**
   Backend the next command names with `--backend`.
   */
  readonly backend: ReadyBackendKind;
  /**
   Machine a clone was made from, when this line is a clone's.
   */
  readonly clonedFrom?: string;
  /**
   Cloud name the backend reported, such as `Beam` or `Google Cloud`.
   */
  readonly cloud?: string;
  /**
   Public address the backend reported, when it has one to print.
   */
  readonly ip?: string;
  /**
   Machine type the cloud backend reported, when it has one.
   */
  readonly machineType?: string;
  /**
   Machine name without the mvm- prefix.
   */
  readonly name: string;
  /**
   Extra facts the backend supplied, printed together in parentheses.
   */
  readonly notes?: readonly string[];
  /**
   Guest family that decides which shell or guest agent command is usable.
   */
  readonly osFamily?: OsFamily;
  /**
   Whether the machine was rented as spot or on-demand, when it was rented.
   */
  readonly rental?: RentalKind;
  /**
   Capacity tier a Beam create got, such as `spot`.
   */
  readonly tier?: string;
  /**
   Login account the backend reported, when it prints one.
   */
  readonly user?: string;
  /**
   Zone the cloud backend reported, when it has one.
   */
  readonly zone?: string;
};

//endregion Shapes

//region Constants

/**
 Backends whose interactive shell mvm refuses, so their next command runs `exec`
 instead.

 `aws` has no interactive shell built yet; `beam` refuses a shell because its machines carry no SSH service
 (`README.md`, "beam backend"); `beam-container` and `gcloud-run` refuse one
 because they have no interactive session to attach to.
 */
const EXEC_ONLY_BACKENDS: ReadonlySet<ReadyBackendKind> = new Set<ReadyBackendKind>([
  'aws',
  'beam',
  'beam-container',
  'gcloud-run',
],);

/**
 Command the exec hint runs when the guest's shell is a POSIX one.
 */
const DEFAULT_EXEC_COMMAND = 'uname -a';

/**
 Command the exec hint runs in a ReactOS guest, where `cmd.exe` reads it.
 */
const REACTOS_EXEC_COMMAND = 'ver';

/**
 PowerShell command that works on the Windows image before its rename takes
 effect at the next boot. The default serial port has no login service.
 */
const WINDOWS_EXEC_COMMAND = 'Get-Date';

//endregion Constants

//region Building the line

/**
 Whether the backend reaches its machine with `exec` rather than an interactive
 shell.

 @param backend - backend the next command names

 @param osFamily - guest family that determines whether the serial port has a login

 @returns whether the next command is `exec`
 
 @example
 ```ts
 usesExec({ backend: 'beam' }); // true
 usesExec({ backend: 'libvirt', osFamily: 'reactos' }); // true
 usesExec({ backend: 'ovh' }); // false
 ```
 */
function usesExec({
  backend,
  osFamily,
}: {
  readonly backend: ReadyBackendKind;
  readonly osFamily?: OsFamily;
},): boolean {
  return EXEC_ONLY_BACKENDS.has(backend,)
    || ((backend === 'libvirt') && ((osFamily === 'reactos') || (osFamily === 'windows')));
}

/**
 Builds the words after `VM <name> is ready`, keeping every backend detail in one
 fixed order.

 @param input - backend facts the line must keep

 @returns the address, cloud, location and note words, with their leading space
 
 @example
 ```ts
 detailWords({ backend: 'ovh', ip: '192.0.2.10', name: 'dev-01', user: 'ubuntu' });
 // => ' at 192.0.2.10 as ubuntu'
 ```
 */
function detailWords(input: ReadyLineInput,): string {
  /**
   Every backend fact the line keeps.
   */
  const {
    clonedFrom,
    cloud,
    ip,
    machineType,
    notes,
    rental,
    tier,
    user,
    zone,
  } = input;
  /**
   Words describing where the machine stands and who owns it.
   */
  const words: string[] = [];
  if (ip !== undefined)
    words.push(`at ${ip}`,);
  if (user !== undefined)
    words.push(`as ${user}`,);
  if (cloud !== undefined) {
    words.push(
      (tier === undefined)
        ? `on ${cloud}`
        : `on ${cloud}'s ${tier} tier`,
    );
  }
  if (machineType !== undefined)
    words.push(`as ${machineType}`,);
  if (zone !== undefined)
    words.push(`in ${zone}`,);
  if (rental !== undefined)
    words.push(`rented as ${rental}`,);
  /**
   Leading address clause, empty when the backend supplied none.
   */
  const details = (words.length === 0) ? '' : ` ${words.join(' ',)}`;
  /**
   Parenthetical notes the backend supplied, clone source last.
   */
  const parentheticals: string[] = [];
  /**
   The backend's notes without one that says the rental kind a second time.
   */
  const saidOnce = (notes ?? []).filter(function isNotTheRentalKind(note,) {
    return note !== rental;
  },);
  if (saidOnce.length > 0)
    parentheticals.push(` (${saidOnce.join(', ')})`,);
  if (clonedFrom !== undefined)
    parentheticals.push(` (cloned from ${clonedFrom})`,);
  return `${details}${parentheticals.join('')}`;
}

/**
 Builds the sentence naming the command a person runs next.

 @param input - backend facts that decide the command

 @returns the hint sentence, without the period before it
 
 @example
 ```ts
 connectionHint({ backend: 'libvirt', name: 'dev-01' });
 // => 'Connect with: mvm --backend libvirt shell dev-01'
 ```
 */
function connectionHint(input: ReadyLineInput,): string {
  /**
   Backend facts that decide the next command.
   */
  const {
    backend,
    name,
    osFamily,
  } = input;
  if (usesExec({
    backend,
    ...((osFamily === undefined) ? {} : { osFamily, }),
  },)) {
    /**
     Command the exec hint demonstrates.
     */
    const command = (osFamily === 'windows')
      ? WINDOWS_EXEC_COMMAND
      : ((osFamily === 'reactos') ? REACTOS_EXEC_COMMAND : DEFAULT_EXEC_COMMAND);
    return `Run a command with: mvm --backend ${backend} exec ${name} -- ${command}`;
  }
  return `Connect with: mvm --backend ${backend} shell ${name}`;
}

/**
 Builds the ready line a finished create or clone prints.

 @param input - backend facts the line must keep

 @returns the unified ready line
 
 @example
 ```ts
 readyLine({ backend: 'libvirt', name: 'dev-01' });
 // => 'VM dev-01 is ready. Connect with: mvm --backend libvirt shell dev-01'
 ```
 */
export function readyLine(input: ReadyLineInput,): string {
  return `VM ${input.name} is ready${detailWords(input,)}. ${connectionHint(input,)}`;
}

//endregion Building the line
