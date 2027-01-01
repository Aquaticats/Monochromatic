/**
 Reading the hidden `.monochromatic-music-player` folder: its exact file names, its files and the track facts,
 levels and listening states they hold.

 @packageDocumentation
 */

/* oxlint-disable eslint/init-declarations -- The variable is filled inside the step before its check reads it. */
/* oxlint-disable typescript/no-unsafe-type-assertion -- The caught value is checked at run time for its Node error code before use. */


/* oxlint-disable no-restricted-syntax/no-function-root-let -- The step gathers observations from sequential checks into one object across their await scopes, and each let is filled later by a check body rather than read across statements. */
/* oxlint-disable no-restricted-syntax/no-nullish-union -- The cache-file decoder and probes mirror external file formats and Node APIs whose field readers return T or undefined for a shorter input. */


import {
  readdir,
  readFile,
  stat,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import {
  logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import {
  LIBRARY_MARK_NAME,
  parseCacheFileName,
} from './music-folder-cache-bytes.ts';
import { readAppendedRecords, } from './music-folder-cache-records.ts';
import type {
  CachedCacheFile,
  CachedFact,
  CachedLevel,
  CachedListening,
  CacheFileName,
} from './music-folder-cache-types.ts';

export type {
  CachedCacheFile,
  CachedFact,
  CachedLevel,
  CachedListening,
  CachedRecord,
  CacheFileName,
  CacheHeader,
} from './music-folder-cache-types.ts';

export {
  isLibraryMark,
  LIBRARY_MARK_NAME,
  parseCacheFileName,
} from './music-folder-cache-bytes.ts';
export { readAppendedRecords, } from './music-folder-cache-records.ts';

/**
 Reads the library's mark from the hidden folder.

 @param cacheFolder - path of `.monochromatic-music-player`

 @returns whole content of the mark's file, or the empty string when it cannot be read

 @example
 ```ts
 const mark = await readLibraryMark('/work/library/.monochromatic-music-player',);
 ```
 */
export async function readLibraryMark(cacheFolder: string,): Promise<string> {
  try {
    return await readFile(
      join(
        cacheFolder,
        LIBRARY_MARK_NAME,
      ),
      'utf8',
    );
  }
  catch (error: unknown) {
    tagged({
      tag: readLibraryMark.name,
      l: logger,
    },)
      .warn(`the library mark could not be read: ${caughtValueText(error,)}`,);
    return '';
  }
}

/**
 Lists the hidden folder and reads every file whose name is the app's exact form.
 
 @param cacheFolder - path of `.monochromatic-music-player`
 
 @returns the parsed files, empty when the folder does not exist
 
 @throws Error when the folder cannot be listed or one cache file cannot be read
 
 @example
 ```ts
 const files = await readCacheFolder('/work/library/.monochromatic-music-player',);
 ```
 */
export async function readCacheFolder(cacheFolder: string,): Promise<readonly CachedCacheFile[]> {
  /**
   Directory entries of the hidden folder.
   */
  let names: readonly string[];
  try {
    names = await readdir(cacheFolder,);
  }
  catch (error: unknown) {
    if (((error as NodeJS.ErrnoException).code) === 'ENOENT')
      return [];
    throw error;
  }
  /**
   Exact-form names of the folder's files, ignoring temporary and conflict copies.
   */
  const parsedNames = names.map(function parseName(name,): CacheFileName | undefined {
    return parseCacheFileName(name,);
  },)
    .filter(function isParsed(name,): name is CacheFileName {
      return name !== undefined;
    },);
  return await Promise.all(parsedNames.map(async function readOne(name,): Promise<CachedCacheFile> {
    /**
     Full path of this cache file.
     */
    const path = join(
      cacheFolder,
      `${name.kind}-${name.installation}-${name.fileNumber}`,
    );
    /**
     Whole file content.
     */
    const bytes = await readFile(path,);
    /**
     File metadata with nanosecond modification time.
     */
    const metadata = await stat(
      path,
      { bigint: true, },
    );
    /**
     Header and records decoded from this file.
     */
    const decoded = readAppendedRecords({
      bytes,
    },);
    return {
      name,
      bytes,
      mtimeNs: metadata.mtimeNs
        .toString(),
      header: decoded.header,
      records: decoded.records,
    };
  },),);
}

/**
 Chooses the highest numbered current-version file of each installation and kind, as the app does on opening.
 
 @param files - all exact-form cache files of the hidden folder
 
 @returns for each installation number its chosen facts and listening files
 
 @example
 ```ts
 latestFilesByInstallation(await readCacheFolder(cacheFolder));
 ```
 */
export function latestFilesByInstallation(
  files: readonly CachedCacheFile[],
): ReadonlyMap<string, {
  readonly facts?: CachedCacheFile;
  readonly listening?: CachedCacheFile;
}> {
  /**
   Chosen files accumulated by installation and kind.
   */
  const chosen = new Map<string, {
    facts?: CachedCacheFile;
    listening?: CachedCacheFile
  }>();
  for (const file of files) {
    if (file.header !== 'current')
      continue;
    /**
     Slot of this installation in the result.
     */
    const slot = chosen.get(file.name
      .installation,) ?? {};
    /**
     Current file of this kind, if one was already chosen.
     */
    const previous = file.name
      .kind
      === 'facts' ? slot.facts : slot.listening;
    if ((previous === undefined) || (file.name
      .fileNumber
      > previous.name
        .fileNumber)) {
      if (file.name
        .kind
        === 'facts')
        slot.facts = file;
      else
        slot.listening = file;
      chosen.set(
        file.name
          .installation,
        slot,
      );
    }
  }
  return chosen;
}

/**
 Builds the live track map of one facts file: the last record per path, with files marked gone left out.
 
 @param factsFile - chosen facts file of one installation
 
 @returns live facts by relative path below the library root
 
 @example
 ```ts
 liveFactsOf(factsFile).get('Album/01 One.wav');
 ```
 */
export function liveFactsOf(factsFile: CachedCacheFile | undefined,): ReadonlyMap<string, CachedFact> {
  /**
   Last fact per path in file order.
   */
  const latest = new Map<string, CachedFact>();
  for (const record of factsFile?.records ?? []) {
    if (record.kind === 'fact')
      latest.set(
        record.fact
          .path,
        record.fact,
      );
  }
  return new Map([...latest,].filter(function isLive(entry: readonly [
    string,
    CachedFact
  ],): boolean {
    return entry[1]
      .goneSinceDay
      === undefined;
  },),);
}

/**
 Picks the measured level out of a fact, or undefined when the fact only lists the file.
 
 @param fact - track fact read from a facts file
 
 @returns the level when gain, peak, decision kind and measuring identity are all present
 
 @example
 ```ts
 levelOfFact({ path: 'a.wav', size: 1n, timeNanos: 1n, });
 ```
 */
export function levelOfFact(fact: CachedFact,): CachedLevel | undefined {
  if ((fact.gain === undefined) || (fact.measuredPeak === undefined)
    || (fact.decisionKind === undefined)
    || (fact.measuredByIdentity === undefined))
    return undefined;
  return {
    gain: fact.gain,
    measuredPeak: fact.measuredPeak,
    decisionKind: fact.decisionKind,
    measuredByIdentity: fact.measuredByIdentity,
  };
}

/**
 Reads the first listening-state record of a chosen listening file, if the file holds one.
 
 @param listeningFile - chosen listening file of one installation
 
 @returns the last listening record, or undefined when none was written
 
 @example
 ```ts
 lastListeningOf(listeningFile);
 ```
 */
export function lastListeningOf(listeningFile: CachedCacheFile | undefined,): CachedListening | undefined {
  /**
   Listening records in file order; the last one is this device's place.
   */
  const records = (listeningFile?.records ?? []).filter(function isListening(record,): record is {
    readonly kind: 'listening';
    readonly state: CachedListening;
  } {
    return record.kind === 'listening';
  },);
  return records.at(-1,)
    ?.state;
}
