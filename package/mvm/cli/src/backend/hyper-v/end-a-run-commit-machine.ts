/**
 Ends one Hyper-V `run-commit` machine through the note its create wrote, only
 after the host proves it gone.
 
 @module
 */

import type { HostNote, } from '../hosts/host-note-json.ts';
import { endOneNotedMachine, } from './destroy.ts';
import {
  hyperVHostAlias,
  readHyperVNotes,
} from './operations.ts';

/**
 Ends the machine one run-commit name stands for on the host, through the note
 that the create wrote, and answers once the host proved it gone.

 @param host - host alias the run named, when any

 @param name - machine name without mvm's prefix

 @throws Error when a note of the name stands and its machine could not be proved gone

 @example
 ```ts
 await endHyperVRunCommitMachine({ name: 'wt-e1a2b3c4' });
 ```
 */
export async function endHyperVRunCommitMachine({
  host,
  name,
}: {
  readonly host?: string;
  readonly name: string;
},): Promise<void> {
  /**
   Host alias the machine stands on.
   */
  const alias = await hyperVHostAlias(host === undefined ? {} : { host, },);
  /**
   Notes standing on that host.
   */
  const notes: readonly HostNote[] = await readHyperVNotes(alias,);
  /**
   Note of this run's machine, when it still stands.
   */
  const note = notes.find(function sameName(entry,) {
    return entry.name === name;
  },);
  if (note === undefined)
    return;
  await endOneNotedMachine({
    alias,
    note,
  },);
}
