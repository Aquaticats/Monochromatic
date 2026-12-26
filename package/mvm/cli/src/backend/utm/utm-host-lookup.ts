/**
 The one Mac a call names and the note a name refers to there: every UTM
 operation starts by resolving the host alias that offers `utm` and the note
 that carries the machine's identity.

 @module
 */

import {
  hostsForBackend,
  readHostNotes,
  type HostNote,
} from '../hosts/index.ts';
import { findNotedMachine, } from './utm-target.ts';

//region Constants

/**
 Name of the file a note names the machine's key in, inside its key folder.
 */
export const GUEST_KEY_FILE = 'id_ed25519';

//endregion Constants

//region Lookups

/**
 Resolves the one Mac host a call names, or the only one offering `utm`.

 @param host - host alias the call named, or absent

 @returns the host's alias

 @throws Error when no host offers the utm backend

 @example
 ```ts
 const alias = await utmAliasOf({});
 ```
 */
export async function utmAliasOf({ host, }: { readonly host?: string; },): Promise<string> {
  /**
   Hosts offering `utm`.
   */
  const hosts = await hostsForBackend({
    ...(host === undefined ? {} : { host, }),
    backend: 'utm',
  },);
  /**
   The one host this call asks.
   */
  const [entry,] = hosts;
  if (entry === undefined)
    throw new Error('no host offers the utm backend',);
  return entry.alias;
}

/**
 Finds the note a name refers to among notes on one Mac.

 @param alias - SSH alias of the Mac

 @param name - machine name without mvm's prefix

 @returns the note

 @throws Error when no note names it

 @example
 ```ts
 const note = await notedMachine({ alias: 'm1', name: 'mac-1' });
 ```
 */
export async function notedMachine({
  alias,
  name,
}: {
  readonly alias: string;
  readonly name: string;
},): Promise<HostNote> {
  /**
   Notes on the Mac.
   */
  const notes = await readHostNotes({
    alias,
    os: 'macos',
  },);
  return findNotedMachine({
    by: 'name',
    notes,
    word: name,
  },);
}

//endregion Lookups
