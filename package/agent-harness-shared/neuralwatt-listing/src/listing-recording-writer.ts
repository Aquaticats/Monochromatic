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
  mkdir,
  readdir,
  rename,
  stat,
  unlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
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

//region Layout

/**
 Folder the generated modules are written into, relative to this package's
 source folder. Git ignores it, and the build writes it before bundling.
 */
const GENERATED_FOLDER = 'generated';

/**
 Source folder the generated modules sit in, beside the modules that read them.
 */
const SOURCE_FOLDER = 'src';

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

/**
 Folders this module may sit in, to the package root: the source layout, and the
 built layout two folders deeper.
 */
const PACKAGE_ROOT_HOPS = [
  '../',
  '../../../',
] as const;

/**
 Characters one message folds to a single space: the whitespace ASCII defines,
 so a caught message stays on the one line a start prints.
 */
const WHITESPACE_CHARACTERS = new Set([
  ' ',
  '\n',
  '\r',
  '\t',
  '\f',
  '\v',
],);

//endregion Layout

//region Failures

/**
 The recording could not be written: the live read did not answer, or it mapped
 to no serviceable model.
 */
export class ListingRecordingError extends Error {
  /**
   Build one refusal.

   @param message - one sentence naming what did not answer
   */
  constructor(message: string,) {
    super(message,);
    this.name = 'ListingRecordingError';
  }
}

/**
 Which text a caught value carries, for the one line a failed build prints.
 This package keeps zero runtime dependencies, so the shared formatter of
 `@monochromatic-dev/caught-value-core` is not a dependency here and the two
 branches stand in its place.

 @param error - value the write threw

 @returns the thrown error's message, or the thrown value as text
 */
function caughtText(error: unknown,): string {
  /* oxlint-disable-next-line no-restricted-syntax/prefer-caught-value-text -- this package declares zero runtime dependencies (`README.md`, "Pi dependency trust"), so the shared formatter is not importable here; one build failure is formatted, with no recursion and no unbounded input */
  return Error.isError(error,)
    ? error.message
    : String(error,);
}

/**
 Fold every whitespace run of one text to a single space, so a message built from
 a caught failure stays on one line.

 @param text - text a caught failure carried

 @returns the text with each whitespace run replaced by one space, trimmed
 */
function foldWhitespace(text: string,): string {
  return (function fold(): string {
    /**
     Pieces of the text between whitespace runs, empty ones dropped.
     */
    const pieces: string[] = [];
    /**
     The piece being collected.
     */
    let piece = '';
    for (const character of text) {
      if (WHITESPACE_CHARACTERS.has(character,)) {
        if (piece.length > 0)
          pieces.push(piece,);
        piece = '';
        continue;
      }
      piece += character;
    }
    if (piece.length > 0)
      pieces.push(piece,);
    return pieces.join(' ',);
  })();
}

/**
 The one line a failed build prints: no newline inside it, and it always names
 the task that writes the recording.

 @param error - value the write threw

 @returns the line, without its trailing newline

 @example
 ```ts
 process.stderr.write(`${recordingRefusalLine(error)}\n`);
 ```
 */
export function recordingRefusalLine(error: unknown,): string {
  return `The Neuralwatt listing recording could not be generated: ${foldWhitespace(caughtText(error,),)} Run \`${WRITING_TASK}\` again when the network reaches ${NEURALWATT_LISTING_URL}.`;
}

//endregion Failures

//region Folder

/**
 Whether one folder holds the package manifest, which is what makes it this
 package's root.

 @param folder - folder URL to probe

 @returns `true` when the folder holds a `package.json`
 */
async function holdsPackageManifest(folder: URL,): Promise<boolean> {
  /**
   The manifest's own directory entry, absent when the folder has none.
   */
  const entry = await stat(
    new URL(
      'package.json',
      folder,
    ),
    { throwIfNoEntry: false, },
  );
  return entry !== undefined;
}

/**
 This package's root folder: the first candidate hop from this module that holds
 a `package.json`. The walk keeps the recording beside the source in both
 layouts, since the built copy sits two folders deeper than the source.

 @returns `file:` URL of the package root, with a trailing separator
 */
async function packageRootUrl(): Promise<URL> {
  /**
   Candidate package roots, one per layout this module is emitted into.
   */
  const candidates = PACKAGE_ROOT_HOPS.map(function toCandidate(hops: string,) {
    return new URL(
      hops,
      import.meta.url,
    );
  },);
  /**
   Manifest probes, one per candidate, resolved together so the walk never
   awaits inside a loop.
   */
  const probes = await Promise.all(candidates.map(holdsPackageManifest,),);
  /**
   Index of the first candidate that holds the manifest.
   */
  const index = probes.indexOf(true,);
  return index === (-1)
    ? new URL(
      './',
      import.meta.url,
    )
    : (candidates[index] ?? new URL(
      './',
      import.meta.url,
    ));
}

/**
 The generated folder's URL, inside this package's source tree: the folder Git
 ignores and the build writes.

 @returns `file:` URL of `<package root>/src/generated/`, with a trailing
 separator

 @example
 ```ts
 const folder = await recordingFolderUrl();
 ```
 */
export async function recordingFolderUrl(): Promise<URL> {
  return new URL(
    `${SOURCE_FOLDER}/${GENERATED_FOLDER}/`,
    await packageRootUrl(),
  );
}

//endregion Folder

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
   Temporary the source is written to first.
   */
  const temporary = `${target}.writing`;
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
