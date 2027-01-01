/**
 The machines that are alive, as the scan reads them: the listing a caller hands
 the command, and the listing `mvm`'s own backend makes.

 The listing never leaves this module as anything but labels, and a caller prints
 the count of them: a name a listing holds is the one thing a branch may not carry,
 so nothing here writes a listing anywhere.

 @module
 */

import { readFile, } from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  resolveBackendKind,
  selectBackendWithStoredCredentials,
} from './backend/registry.ts';

//region The listing a caller hands

/**
 What a line of a listing that is not a name starts with, so a listing a person
 wrote with a note still reads.
 */
const LISTING_COMMENT_PREFIX = '#';

/**
 Reads the listing a caller hands the scan: one machine's name per line, as the
 listing a round saved prints it.
 
 @param path - the file to read
 
 @returns the labels the listing holds, with no empty line and no comment
 
 @throws Error when the file cannot be read, naming the file and why
 
 @example
 ```ts
 await namesInAHandedListing({ path: '/work/tree/live-names.txt' });
 ```
 */
export async function namesInAHandedListing({
  path,
}: {
  readonly path: string;
},): Promise<readonly string[]> {
  /**
   The file's text, empty until it is read.
   */
  let text = '';
  try {
    text = await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new Error(
      `no listing could be read at ${path}: ${caughtValueText(error,)}`,
      { cause: error, },
    );
  }
  /**
   The labels found so far, in the order the file holds them.
   */
  const names: string[] = [];
  for (const line of text.split('\n',)) {
    /**
     The line without the whitespace around it.
     */
    const name = line.trim();
    if (name === '') continue;
    if (name.startsWith(LISTING_COMMENT_PREFIX,)) continue;
    names.push(name,);
  }
  return names;
}

//endregion The listing a caller hands

//region The listing a backend makes

/**
 Makes the listing the scan reads when it is handed none: every machine the named
 backend reports, by the name a round gave it.
 
 @param backend - the backend the caller named, absent when it named none
 
 @returns the labels of every machine the backend's listing holds
 
 @throws Error when no backend is named, which is the refusal every `mvm` command
 gives, and when the backend cannot list its machines
 
 @example
 ```ts
 await namesFromTheBackend({ backend: 'ovh' });
 ```
 */
export async function namesFromTheBackend({
  backend,
}: {
  readonly backend?: string;
},): Promise<readonly string[]> {
  /**
   The backend the caller's word names, or the environment's when it named none.
   */
  const kind = resolveBackendKind(backend,);
  /**
   That backend, loaded with the guard every `mvm` command passes.
   */
  const selected = await selectBackendWithStoredCredentials(kind,);
  /**
   Every machine the backend's listing holds.
   */
  const machines = await selected.list();
  return machines.map(function labelOf(machine,) {
    return machine.name;
  },);
}

//endregion The listing a backend makes
