/**
 The default host places seam over the real hosts file and the real host
 backends.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  hostOsFor,
  readHostsFile,
} from '../hosts/config.ts';
import { hostAvailableMemoryBytes, } from '../hosts/host-memory.ts';
import { readHostNotes, } from '../hosts/host-note.ts';
import type { AsksEachPlaceInTurnDeps, } from './chain-types.ts';
import {
  AUTO_HOST_BOUND_MS,
  type HostPlace,
  type HostPlaces,
} from './host-places-facts.ts';

/**
 Logger root for mvm after removing the package log shim.
 */
const l = tagged({ tag: 'mvm', },);

/**
 Reads the hosts file without failing a create: a missing or damaged file means
 no host places.

 @returns host places named in the file, or none
 */
async function defaultPlaces(): Promise<readonly HostPlace[]> {
  try {
    /**
     Hosts the file names.
     */
    const entries = await readHostsFile();
    /**
     Host places collected.
     */
    const places: HostPlace[] = [];
    for (const entry of entries) {
      for (const backend of entry.backends) {
        if ((backend === 'hyper-v') || (backend === 'utm'))
          places.push({
            alias: entry.alias,
            backend,
          },);
      }
    }
    return places;
  }
  catch (error: unknown) {
    tagged({
      l,
      tag: defaultPlaces.name,
    },)
      .info(`no host place was asked for this create: ${caughtValueText(error,)}`,);
    return [];
  }
}

/**
 The default host places seam over the real hosts file and backends.
 */
export const defaultHostPlaces: HostPlaces = {
  places: defaultPlaces,
  questionBoundMs: AUTO_HOST_BOUND_MS,
  availableMemory: async function availableMemory(
    place,
    signal,
  ) {
    return await hostAvailableMemoryBytes({
      alias: place.alias,
      os: hostOsFor(place.backend,),
      ...(signal === undefined ? {} : { signal, }),
    },);
  },
  notesNamed: async function notesNamed(
    place,
    name,
    signal,
  ) {
    /**
     Notes standing on the host.
     */
    const notes = await readHostNotes({
      alias: place.alias,
      os: hostOsFor(place.backend,),
      ...(signal === undefined ? {} : { signal, }),
    },);
    return notes.filter(function sameName(note,) {
      return note.name === name;
    },);
  },
  create: async function create(
    place,
    args,
  ) {
    if (place.backend === 'utm') {
      /**
       UTM backend module, loaded only when one is asked.
       */
      const { utmBackend, } = await import('../utm/utm-operations.ts');
      return await utmBackend.create({
        ...args,
        host: place.alias,
      },);
    }
    /**
     Hyper-V backend module, loaded only when one is asked.
     */
    const { hyperVBackend, } = await import('../hyper-v/operations.ts');
    return await hyperVBackend.create({
      ...args,
      host: place.alias,
    },);
  },
};

/**
 Answers that no host is there to ask.

 @returns no host place
 */
function noPlaces(): Promise<readonly HostPlace[]> {
  return Promise.resolve([],);
}

/**
 The host places a chain asks.

 A chain made from given providers or run-commit ports is a test's chain, or a
 caller's own, and asks only what it was given: the hosts file of the account
 names real computers, and a create on one of them makes a real machine there.

 @param hostPlaces - host places handed with the chain, which always count

 @param providers - providers handed with the chain, none for the chain a person uses

 @param runCommitPorts - run-commit ports handed with the chain, none for the chain a person uses

 @returns the given host places, else those of the hosts file for a person's
   chain, and no place at all for a chain of given parts

 @example
 ```ts
 const hostPlaces = hostPlacesOfChain({ providers: standIns });
 await hostPlaces.places(); // []
 ```
 */
export function hostPlacesOfChain({
  hostPlaces,
  providers,
  runCommitPorts,
}: Pick<AsksEachPlaceInTurnDeps, 'hostPlaces' | 'providers' | 'runCommitPorts'>,): HostPlaces {
  if (hostPlaces !== undefined)
    return hostPlaces;
  if ((providers === undefined) && (runCommitPorts === undefined))
    return defaultHostPlaces;
  return {
    ...defaultHostPlaces,
    places: noPlaces,
  };
}
