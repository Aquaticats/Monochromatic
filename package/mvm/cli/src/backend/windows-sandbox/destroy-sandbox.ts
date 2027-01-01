/**
 Ends one or every Windows Sandbox this backend recorded on the hosts offering
 it, removing a note only after clean-up proves it gone. `destroy --all` ends
 only notes this checkout wrote.

 @module
 */

import { repositoryRootFrom, } from '../../repository-root.ts';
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
  await Promise.all(hosts.map(async function destroyOnOneHost(entry,) {
    /**
     Host operating system.
     */
    const os = 'windows' as const;
    /**
     Root folder mvm keeps its files in there.
     */
    const root = hostRootFolder(os,);
    /**
     Notes standing on this host.
     */
    const notes = await readHostNotes({
      alias: entry.alias,
      os,
    },);
    /**
     Notes of this backend this checkout wrote on this host.
     */
    const sandboxNotes = notes.filter(function ownBackend(note,) {
      return (note.backend === 'windows-sandbox') && (note.checkout === checkout);
    },);
    /**
     What ending each sandbox proved, with the note it belongs to.
     */
    const outcomes = await Promise.all(sandboxNotes.map(async function endOne(note,) {
      return {
        note,
        outcome: await endSandbox({
          alias: entry.alias,
          note,
          winapp: winappPath(root,),
        },),
      };
    },),);
    for (const {
      note,
      outcome,
    } of outcomes) {
      if (!outcome.gone) {
        throw new Error(`ending Windows Sandbox ${note.name} on host ${entry.alias} left something: ${outcome.left}; the note stays`,);
      }
    }
    await sandboxNotes.reduce(
      async function removeNext(
        previous,
        note,
      ) {
        await previous;
        await removeHostNote({
          alias: entry.alias,
          attempt: note.attempt,
          name: note.name,
          os,
        },);
      },
      Promise.resolve(),
    );
  },),);
}

//endregion Destroy
