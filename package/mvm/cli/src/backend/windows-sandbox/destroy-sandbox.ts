/**
 Ends one or every Windows Sandbox this backend recorded on the hosts offering
 it, removing a note only after clean-up proves it gone. `destroy --all` ends
 only notes this checkout wrote.

 @module
 */

import { repositoryRootFrom, } from '../../repository-root.ts';
import {
  collectEveryMachine,
  endEveryMachine,
  throwForSweep,
} from '../destroy-every-machine.ts';
import { refuseRunNameReading, } from '../refuse-run-name-reading.ts';
import type { DestroyTarget, } from '../types.ts';
import { hostsForBackend, } from '../hosts/config.ts';
import { hostRootFolder, } from '../hosts/host-files.ts';
import {
  readHostNotes,
  removeHostNote,
} from '../hosts/host-note.ts';
import type { HostNote, } from '../hosts/host-note-json.ts';
import { endSandbox, } from './end-sandbox.ts';
import { winappPath, } from './power-shell.ts';
import { sandboxHostOf, } from './sandbox-host-context.ts';

//region Destroy

/**
 Finds the note one destroy word names on a host and ends exactly the sandbox it
 names, removing the note only after clean-up proves it gone.

 @param alias - SSH alias of the host

 @param target - destroy word and its reading

 @param winapp - winapp executable path on the host

 @throws Error when no note of this backend matches or clean-up leaves something

 @example
 ```ts
 await destroyOnHost({ alias: 'a-host', target: { word: 'sb-1' }, winapp });
 ```
 */
async function destroyOnHost({
  alias,
  target,
  winapp,
}: {
  readonly alias: string;
  readonly target: DestroyTarget;
  readonly winapp: string;
},): Promise<void> {
  /**
   Notes standing on the host.
   */
  const notes = await readHostNotes({
    alias,
    os: 'windows',
  },);
  /**
   Note the word names.
   */
  const note = notes.find(function matches(entry,) {
    if (entry.backend !== 'windows-sandbox')
      return false;
    if (target.by === 'id')
      return (entry.state === 'ready') && (entry.machineId === target.word);
    return entry.name === target.word;
  },);
  if (note === undefined) {
    throw new Error(`no Windows Sandbox named ${target.word} stands on host ${alias}`,);
  }
  /**
   What ending its identity proved.
   */
  const outcome = await endSandbox({
    alias,
    note,
    winapp,
  },);
  if (!outcome.gone) {
    throw new Error(`ending Windows Sandbox ${note.name} on host ${alias} left something: ${outcome.left}; the note stays`,);
  }
  await removeHostNote({
    alias,
    attempt: note.attempt,
    name: note.name,
    os: 'windows',
  },);
}

/**
 Ends one named Windows Sandbox on the single host offering this backend.

 @param target - destroy word and its reading

 @throws Error when no note matches or clean-up leaves something

 @example
 ```ts
 await destroyWindowsSandbox({ word: 'sb-1' });
 ```
 */
export async function destroyWindowsSandbox(target: DestroyTarget,): Promise<void> {
  if (target.by === 'run-name')
    refuseRunNameReading({ kind: 'windows-sandbox', },);
  /**
   The host this call reaches.
   */
  const context = await sandboxHostOf();
  await destroyOnHost({
    alias: context.alias,
    target,
    winapp: context.winapp,
  },);
}

/**
 One collected Windows Sandbox and the host its note stands on.
 */
type CollectedSandbox = {
  readonly alias: string;
  readonly note: HostNote;
};

/**
 Host operating system Windows Sandbox runs on.
 */
const SANDBOX_OS = 'windows' as const;

/**
 Names one host for a read failure.

 @param alias - host alias whose notes could not be read

 @returns sentence prefix naming the host

 @example
 ```ts
 hostEntryName({ alias: 'win-host' }); // 'host win-host'
 ```
 */
function hostEntryName({ alias }: { readonly alias: string; },): string {
  return `host ${alias}`;
}

/**
 Names one collected Windows Sandbox for a destroy failure.

 @param note - note standing on the host

 @returns its machine name

 @example
 ```ts
 collectedSandboxName({ note }); // 'dev-01'
 ```
 */
function collectedSandboxName({ note }: { readonly note: HostNote; },): string {
  return note.name;
}

/**
 Ends one collected Windows Sandbox and removes its note only when it proved gone.

 @param alias - SSH alias of the host

 @param note - note standing on the host

 @throws Error when clean-up leaves something

 @example
 ```ts
 await endCollectedSandbox({ alias: 'win-host', note });
 ```
 */
async function endCollectedSandbox({
  alias,
  note,
}: {
  readonly alias: string;
  readonly note: HostNote;
},): Promise<void> {
  /**
   What ending this sandbox proved.
   */
  const outcome = await endSandbox({
    alias,
    note,
    winapp: winappPath(hostRootFolder(SANDBOX_OS,),),
  },);
  if (!outcome.gone) {
    throw new Error(`ending Windows Sandbox ${note.name} on host ${alias} left something: ${outcome.left}; the note stays`,);
  }
  await removeHostNote({
    alias,
    attempt: note.attempt,
    name: note.name,
    os: SANDBOX_OS,
  },);
}

/**
 Ends every Windows Sandbox this checkout's notes name on every host offering
 the backend.

 @throws Error when clean-up leaves something

 @example
 ```ts
 await destroyAllWindowsSandboxes();
 ```
 */
export async function destroyAllWindowsSandboxes(): Promise<void> {
  /**
   Checkout mark of this checkout.
   */
  const checkout = await repositoryRootFrom(process.cwd(),);
  /**
   Every host offering this backend.
   */
  const hosts = await hostsForBackend({
    askAll: true,
    backend: 'windows-sandbox',
  },);
  /**
   Notes of this backend this checkout wrote and the hosts whose notes could not be read.
   */
  const collected = await collectEveryMachine({
    list: hosts,
    machinesOn: async function machinesOn(entry): Promise<readonly CollectedSandbox[]> {
      /**
       Notes standing on this host.
       */
      const notes = await readHostNotes({
        alias: entry.alias,
        os: SANDBOX_OS,
      },);
      return notes
        .filter(function ownCheckout(note,) {
          return (note.backend === 'windows-sandbox') && (note.checkout === checkout);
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
      end: endCollectedSandbox,
      machines: collected.machines,
      nameOf: collectedSandboxName,
    },),
    unread: collected.failures,
  },);
}

//endregion Destroy
