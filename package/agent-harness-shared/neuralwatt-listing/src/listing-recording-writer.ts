/**
 Generator for the Neuralwatt listing recording: the build step that reads the
 provider's live listing and writes the recording modules under `src/generated/`,
 which Git ignores.

 The recording is not a checked-in copy of the provider's catalog. The owner's
 answer of 2026-11-30 ("Both, build and read",
 `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`)
 makes the build read the listing and the plugin read it again before Pi
 resolves a model, so no catalog number of the provider's is typed by a person
 here.

 Credential: the plugin's chain reads pi's own credential, then the
 sops/age-encrypted `.env.local.json` store, then `NEURALWATT_API_KEY`
 (`package/pi-plugin/neuralwatt/src/credential.ts`). A build has no pi
 credential, and this step does not decrypt the account's store: a build of a
 public recording must not need an account secret, and a run of this repository
 is barred from decrypting that store. So the step takes the chain's last home,
 the environment value under {@link NEURALWATT_API_KEY_ENV}, and sends it as a
 bearer token when it is set.

 The listing endpoint serves the catalog publicly, measured
 2026-11-30T13:44:07Z: `GET https://api.neuralwatt.com/v1/models` answered HTTP
 200 with 35,326 bytes and no credential. A build without that variable therefore
 still reads the listing, and the recording carries no credential of any kind.
 The value is never printed and never passed on a command line.
 @module
 */

import {
  randomUUID,
} from 'node:crypto';
import {
  mkdir,
  readdir,
  rename,
  unlink,
  writeFile,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';
import { fileURLToPath, } from 'node:url';
import {
  NEURALWATT_API_KEY_ENV,
  NEURALWATT_LISTING_TIMEOUT_MS,
  NEURALWATT_LISTING_URL,
} from './constants.ts';
import {
  fetchNeuralWattListing,
  type NeuralWattListingFetcher,
} from './fetch-listing.ts';
import {
  chunkModuleText,
  recordingModuleText,
  WRITING_TASK,
} from './listing-recording-emission.ts';
import {
  mapNeuralWattListing,
  type NeuralWattListingEntry,
} from './listing.ts';
import { reduceListingEntry, } from './reduce-listing-entry.ts';
import {
  caughtText,
  ListingRecordingError,
  recordingRefusalLine,
} from './listing-recording-failure.ts';
import { recordingFolderUrl, } from './listing-recording-folder.ts';

export {
  ListingRecordingError,
  recordingRefusalLine,
} from './listing-recording-failure.ts';
export { recordingFolderUrl, } from './listing-recording-folder.ts';

//region Layout

/**
 Recorded entries per chunk module: the repository's per-file size limit keeps
 one module to a few entries, and the index joins them.
 */
const ENTRIES_PER_CHUNK = 4;

/**
 Module the generated chunks are joined in and `recording.ts` re-exports.
 */
const RECORDING_MODULE = 'neuralwatt-listing-recording.ts';

/**
 Prefix every chunk module's file name carries.
 */
const CHUNK_FILE_PREFIX = 'neuralwatt-listing-recording-chunk-';

/**
 Suffix every generated module's file name carries.
 */
const MODULE_SUFFIX = '.ts';

//endregion Layout





//region Writing

/**
 Write one module so a reader sees either the previous file or the whole new one,
 never a partial write.

 @param targetFolder - absolute folder the modules are written into

 @param moduleName - file name inside that folder

 @param source - module source to write

 @example
 ```ts
 await writeModule({ targetFolder, moduleName, source });
 ```
 */
async function writeModule({
  targetFolder,
  moduleName,
  source,
}: {
  readonly targetFolder: string;
  readonly moduleName: string;
  readonly source: string;
},): Promise<void> {
  /**
   Target the rename lands on.
   */
  const target = join(
    targetFolder,
    moduleName,
  );
  /**
   Hidden package cache folder the temporary file is written to first. It stays
   outside `src/`, so a Pants workspace run never sees a transient `.writing`
   file under the source tree it watches.
   */
  const temporaryFolder = resolve(
    targetFolder,
    '..',
    '..',
    '.cache',
    'neuralwatt-listing-recording',
  );
  /**
   Temporary the source is written to first, unique so concurrent runs cannot
   share one name.
   */
  const temporary = join(
    temporaryFolder,
    `.${moduleName}.${randomUUID()}.writing`,
  );
  await mkdir(
    temporaryFolder,
    { recursive: true, },
  );
  await writeFile(
    temporary,
    source,
    'utf8',
  );
  await rename(
    temporary,
    target,
  );
}

/**
 Whether one generated folder member is a chunk module.

 @param name - file name inside the generated folder

 @returns `true` when the name is a chunk module's
 */
function isChunkModuleName(name: string,): boolean {
  if ((!name.startsWith(CHUNK_FILE_PREFIX,)) || (!name.endsWith(MODULE_SUFFIX,)))
    return false;
  /**
   The chunk number the name carries between its prefix and suffix.
   */
  const number = name.slice(
    CHUNK_FILE_PREFIX.length,
    name.length - MODULE_SUFFIX.length,
  );
  /**
   The same text as a number, which is a whole number only for digits.
   */
  const parsed = Number(number,);
  return (number.length > 0) && Number.isInteger(parsed,)
    && (String(parsed,) === number);
}

/**
 Remove chunk modules this run did not write, so a shorter recording leaves no
 entry of an older read behind.

 @param targetFolder - absolute folder the modules are written into

 @param written - module file names this run wrote

 @example
 ```ts
 await removeStaleChunks({ targetFolder, written: writtenFiles });
 ```
 */
async function removeStaleChunks({
  targetFolder,
  written,
}: {
  readonly targetFolder: string;
  readonly written: readonly string[];
},): Promise<void> {
  /**
   Folder members as this run found them.
   */
  const names = await readdir(targetFolder,);
  /**
   Stale chunk modules, one path each.
   */
  const stale = names
    .filter(function isStale(name) {
      return isChunkModuleName(name,) && (!written.includes(name,));
    },)
    .map(function toPath(name) {
      return join(
        targetFolder,
        name,
      );
    },);
  await Promise.all(stale.map(function remove(path) {
    return unlink(path,);
  },),);
}

//endregion Writing

//region Live read

/**
 Transport that sends the chain's environment credential when the build
 environment carries one, and reads the endpoint's public catalog either way.

 @param options - endpoint and abort signal for the one GET

 @returns the endpoint's response

 @example
 ```ts
 await fetchNeuralWattListing({ fetcher: credentialedListingFetch });
 ```
 */
export function credentialedListingFetch(options: {
  readonly url: string;
  readonly signal: AbortSignal;
},): ReturnType<NeuralWattListingFetcher> {
  /**
   Value the chain's environment home carries, absent when it carries none.
   */
  const key = process.env[NEURALWATT_API_KEY_ENV]
    ?.trim();
  /**
   Whether the environment home answered with a real value.
   */
  const carriesKey = (key !== undefined) && (key.length > 0);
  return globalThis.fetch(
    options.url,
    {
      signal: options.signal,
      ...carriesKey ? { headers: { authorization: `Bearer ${key}`, }, } : {},
    },
  );
}

/**
 Read the live listing and reduce it to the recording's entries.

 @param fetcher - listing transport the read goes through

 @param timeoutMs - abort bound on the read

 @returns the reduced entries, in endpoint order

 @throws ListingRecordingError when the endpoint is unreachable, non-OK, carries
 no model list, or maps to no serviceable model
 */
async function readRecordingEntries({
  fetcher,
  timeoutMs,
}: {
  readonly fetcher: NeuralWattListingFetcher;
  readonly timeoutMs: number;
},): Promise<readonly NeuralWattListingEntry[]> {
  try {
    /**
     Live listing entries the endpoint answered with.
     */
    const listing = await fetchNeuralWattListing({
      fetcher,
      timeoutMs,
    },);
    /**
     Serviceable facts the listing earns under the shared mapping.
     */
    const servable = mapNeuralWattListing({ listing, },);
    if (servable.length === 0)
      throw new ListingRecordingError('the live listing mapped to no serviceable model.',);
    return listing.map(function reduce(entry) {
      return reduceListingEntry({ entry, },);
    },);
  }
  catch (error) {
    throw error instanceof ListingRecordingError
      ? error
      : new ListingRecordingError(`the live listing read did not answer (${caughtText(error,)}${causeSuffix(error,)}).`);
  }
}

/**
 The cause behind one caught failure, as a message fragment.

 @param error - value the listing read threw

 @returns `, with its cause <message>` when a cause carries a message, else empty
 */
function causeSuffix(error: unknown,): string {
  if (!Error.isError(error,))
    return '';
  /**
   The caught failure's own cause.
   */
  const {cause} = error;
  return Error.isError(cause,)
    ? `, with its cause ${cause.message}`
    : '';
}

//endregion Live read

//region Entry points

/**
 The clock a run reads the recording's fetch instant from.

 @returns the current instant
 */
function clockNow(): Date {
  return new Date();
}

/**
 Generate the recording modules from the provider's live listing.

 Writes the chunk modules and the index into the target folder, removes chunks a
 longer earlier read left, and returns what it wrote. A read that does not answer
 throws before anything is written, so a failed build leaves the previous
 recording in place rather than a half-written one.

 @param targetFolder - absolute folder to write into, with no trailing separator

 @param fetcher - listing transport, defaulted to the credentialed read

 @param timeoutMs - abort bound on the read, defaulted to the shared bound

 @param now - clock the recording's fetch time is read from

 @returns entry count, chunk count and the recorded fetch time

 @throws ListingRecordingError when the live read does not answer

 @example
 ```ts
 const result = await writeListingRecording({ targetFolder, now: () => new Date() });
 ```
 */
export async function writeListingRecording({
  targetFolder,
  fetcher = credentialedListingFetch,
  timeoutMs = NEURALWATT_LISTING_TIMEOUT_MS,
  now,
}: {
  readonly targetFolder: string;
  readonly fetcher?: NeuralWattListingFetcher;
  readonly timeoutMs?: number;
  readonly now: () => Date;
},): Promise<{
  entries: number;
  chunks: number;
  fetchedAt: string
}> {
  /**
   Reduced entries the live read answered with.
   */
  const entries = await readRecordingEntries({
    fetcher,
    timeoutMs,
  },);
  /**
   Instant the read landed, as the clock reported it.
   */
  const fetchedAt = now()
    .toISOString();
  await mkdir(
    targetFolder,
    { recursive: true, },
  );
  /**
   One-based chunk numbers the entries split into.
   */
  const chunkNumbers = Array.from(
    { length: Math.ceil(entries.length / ENTRIES_PER_CHUNK,), },
    function toNumber(
      _unused: unknown,
      index: number,
    ) {
      return index + 1;
    },
  );
  /**
   Constant names the index imports, in chunk order.
   */
  const chunkNames: string[] = [];
  /**
   Module file names this run wrote, so a stale chunk is told apart.
   */
  const writtenFiles: string[] = [];
  /**
   One chunk per number, written in endpoint order before the index that joins
   them.
   */
  const chunks = chunkNumbers.map(function describeChunk(chunkNumber: number,) {
    /**
     Index of this chunk's first entry.
     */
    const first = Math.trunc((chunkNumber - 1) * ENTRIES_PER_CHUNK,);
    /**
     Entries this chunk carries.
     */
    const chunkEntries = entries.slice(
      first,
      first + ENTRIES_PER_CHUNK,
    );
    /**
     Constant name this chunk declares.
     */
    const name = `neuralWattListingRecordingChunk${String(chunkNumber,)}`;
    /**
     Module file name this chunk is written to.
     */
    const moduleName = `${CHUNK_FILE_PREFIX}${String(chunkNumber,)}${MODULE_SUFFIX}`;
    return {
      name,
      moduleName,
      first: first + 1,
      last: first + chunkEntries.length,
      entries: chunkEntries,
    };
  },);
  for (const chunk of chunks) {
    chunkNames.push(chunk.name,);
    writtenFiles.push(chunk.moduleName,);
    // oxlint-disable-next-line eslint/no-await-in-loop -- each chunk lands before the index that imports it, and the count is a handful of files, so one ordered pass is what the artifacts need
    await writeModule({
      targetFolder,
      moduleName: chunk.moduleName,
      source: chunkModuleText(chunk,),
    },);
  }
  await writeModule({
    targetFolder,
    moduleName: RECORDING_MODULE,
    source: recordingModuleText({
      chunkNames,
      fetchedAt,
    },),
  },);
  writtenFiles.push(RECORDING_MODULE,);
  await removeStaleChunks({
    targetFolder,
    written: writtenFiles,
  },);
  return {
    entries: entries.length,
    chunks: chunkNames.length,
    fetchedAt,
  };
}

//endregion Entry points

if (import.meta.main) {
  try {
    /**
     Folder the modules are written into in this checkout.
     */
    const folderPath = fileURLToPath(await recordingFolderUrl(),);
    /**
     What this run wrote, printed as its one line.
     */
    const result = await writeListingRecording({
      targetFolder: folderPath.endsWith('/',)
        ? folderPath.slice(
          0,
          -1,
        )
        : folderPath,
      now: clockNow,
    },);
    process.stdout
      .write(`Neuralwatt listing recording written: ${String(result.entries,)} entries in ${String(result.chunks,)} chunk modules, read ${result.fetchedAt}, under ${folderPath}\n`,);
  }
  catch (error) {
    process.stderr
      .write(`${recordingRefusalLine(error,)}\n`,);
    process.exitCode = 1;
  }
}
