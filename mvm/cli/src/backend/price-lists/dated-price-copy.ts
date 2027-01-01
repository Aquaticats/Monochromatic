/**
 Reading a provider price list from a dated copy, refreshing it lazily when the
 copy is stale, and naming the fallback when the refresh fails.

 The dated copy lives under mvm's cache folder, in `price-lists`, and is moved
 by `MVM_PRICE_LISTS_DIR`. A stale copy stays usable and names its old read
 date; a missing or unreadable copy leaves the provider unpriced so the caller
 names that fallback instead of inventing a price.

 @module
 */

import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { CACHE_DIR, } from '../../config.ts';
import { writeCacheFileIntoPlace, } from '../../write-cache-file-into-place.ts';
import {
  localDateString,
  PRICE_FETCH_TIMEOUT_MS,
  PRICE_LIST_MAX_AGE_MS,
  PRICE_LISTS_DIR_ENV,
  type DatedPriceListFile,
  type PriceListRead,
} from './price-list-types.ts';

//region Folder

/**
 Folder holding dated provider price-list copies: `MVM_PRICE_LISTS_DIR` when
 set, otherwise `price-lists` under mvm's cache folder.

 @returns absolute folder path

 @example
 ```ts
 priceListsDir(); // '~/.cache/mvm/price-lists'
 ```
 */
export function priceListsDir(): string {
  /**
   Override the environment names, empty when it names none.
   */
  const override = (process.env[PRICE_LISTS_DIR_ENV] ?? '').trim();
  if (override !== '')
    return override;
  return join(
    CACHE_DIR,
    'price-lists',
  );
}

//endregion Folder

//region Dated copy

/**
 Whether a saved timestamp is fresh at one moment.

 @param savedAt - ISO timestamp of the dated copy

 @param now - moment of this read

 @returns whether the copy is no older than the refresh interval and not from the future

 @example
 ```ts
 isFreshDatedCopy({ now: new Date('2026-12-19T21:45:00Z'), savedAt: '2026-12-19T20:00:00Z' }); // true
 ```
 */
function isFreshDatedCopy({
  now,
  savedAt,
}: {
  readonly now: Date;
  readonly savedAt: string;
},): boolean {
  /**
   Milliseconds the timestamp names, or NaN when it is not a timestamp.
   */
  const savedAtMs = Date.parse(savedAt,);
  if (!Number.isFinite(savedAtMs,))
    return false;
  /**
   Milliseconds since the copy was saved.
   */
  const age = now.getTime() - savedAtMs;
  return (age >= 0) && (age <= PRICE_LIST_MAX_AGE_MS);
}

/**
 Reads one dated copy file, answering its parsed fields or why it could not be
 read.

 @param path - file path of the dated copy

 @param isEntries - validator of the saved entries

 @returns the dated copy or the read problem

 @example
 ```ts
 const copy = await readDatedCopyFile({ isEntries: Array.isArray, path });
 ```
 */
async function readDatedCopyFile<Entries>({
  isEntries,
  path,
}: {
  readonly isEntries: (value: unknown,) => value is Entries;
  readonly path: string;
},): Promise<{
  readonly absent?: boolean;
  readonly file?: DatedPriceListFile<Entries>;
  readonly problem: string;
}> {
  try {
    /**
     Parsed JSON value of the dated copy.
     */
    const parsed: unknown = JSON.parse(await readFile(
      path,
      'utf8',
    ),);
    if (((typeof parsed) !== 'object') || (parsed === null)
      || (!('version' in parsed))
      || (parsed.version !== 1)
      || (!('source' in parsed))
      || ((typeof parsed.source) !== 'string')
      || (!('readOn' in parsed))
      || ((typeof parsed.readOn) !== 'string')
      || (!('savedAt' in parsed))
      || ((typeof parsed.savedAt) !== 'string')
      || (!('entries' in parsed))
      || (!isEntries(parsed.entries,))) {
      return { problem: 'the dated copy has no readable price-list shape', };
    }
    return {
      file: {
        entries: parsed.entries,
        readOn: parsed.readOn,
        savedAt: parsed.savedAt,
        source: parsed.source,
        version: 1,
      },
      problem: '',
    };
  }
  catch (error: unknown) {
    if (Error.isError(error,)
      && ('code' in error)
      && (error.code === 'ENOENT')) {
      return {
        absent: true,
        problem: '',
      };
    }
    return { problem: caughtValueText(error,), };
  }
}

/**
 Reads one provider's price list from its dated copy, refreshing it when the
 copy is missing or stale and naming the fallback when the refresh fails.

 @param name - file name stem inside the price-list folder

 @param source - provider list URL or source saved into the copy

 @param fetchEntries - reads the provider list and answers its normalized entries

 @param isEntries - validator of normalized entries read back from disk

 @param dir - dated price-list folder, or the configured one when omitted

 @param now - moment of this read, or the current time when omitted

 @returns current entries, stale entries with their old date, or the unavailable reason

 @example
 ```ts
 const prices = await readDatedPriceList({ fetchEntries, isEntries: Array.isArray, name: 'beam', source: BEAM_PRICE_LIST_URL });
 ```
 */
export async function readDatedPriceList<Entries>({
  dir = priceListsDir(),
  fetchEntries,
  isEntries,
  name,
  now = new Date(),
  source,
}: {
  readonly dir?: string;
  readonly fetchEntries: (input: { readonly now: Date; }) => Promise<Entries>;
  readonly isEntries: (value: unknown,) => value is Entries;
  readonly name: string;
  readonly now?: Date;
  readonly source: string;
},): Promise<PriceListRead<Entries>> {
  /**
   Path of this provider's dated copy.
   */
  const path = join(
    dir,
    `${name}.json`,
  );
  /**
   Dated copy read from disk, when one could be read.
   */
  const cached = await readDatedCopyFile({
    isEntries,
    path,
  },);
  if ((cached.file !== undefined) && isFreshDatedCopy({
    now,
    savedAt: cached.file
      .savedAt,
  },)) {
    return {
      entries: cached.file
        .entries,
      readOn: cached.file
        .readOn,
      source: 'dated-copy',
      status: 'current',
    };
  }
  try {
    /**
     Normalized entries read live from the provider's own list.
     */
    const entries = await fetchEntries({ now, },);
    /**
     Dated copy written for later reads.
     */
    const file: DatedPriceListFile<Entries> = {
      entries,
      readOn: localDateString(now,),
      savedAt: now.toISOString(),
      source,
      version: 1,
    };
    await writeCacheFileIntoPlace({
      destPath: path,
      write: async function writeCopy(temporaryPath: string,): Promise<void> {
        await writeFile(
          temporaryPath,
          `${JSON.stringify(
            file,
            null,
            2,
          )}\n`,
          'utf8',
        );
      },
    },);
    return {
      entries,
      readOn: file.readOn,
      source: 'live',
      status: 'current',
    };
  }
  catch (error: unknown) {
    /**
     Why the live refresh failed.
     */
    const refreshFailure = caughtValueText(error,);
    if (cached.file !== undefined) {
      return {
        entries: cached.file
          .entries,
        readOn: cached.file
          .readOn,
        reason: `refresh failed: ${refreshFailure}`,
        source: 'dated-copy',
        status: 'stale',
      };
    }
    /**
     Why no dated copy could be read, when it was not merely absent.
     */
    const copyProblem = (cached.absent === true)
      ? '; none kept yet'
      : ((cached.problem === '') ? '' : `; dated copy unreadable: ${cached.problem}`);
    return {
      reason: `price list could not be refreshed: ${refreshFailure}${copyProblem}`,
      status: 'unavailable',
    };
  }
}

//endregion Dated copy

//region Fetch

/**
 Fetches one provider list's text with a bounded deadline.

 @param url - provider list URL

 @returns the response text

 @throws Error when the request fails, exceeds its deadline or answers a non-success status

 @example
 ```ts
 const text = await fetchPriceListText({ url: 'https://www.beam.cloud/pricing.md' });
 ```
 */
export async function fetchPriceListText({ url, }: { readonly url: string; },): Promise<string> {
  /**
   Response of the provider list request.
   */
  const response = await fetch(
    url,
    { signal: AbortSignal.timeout(PRICE_FETCH_TIMEOUT_MS,), },
  );
  if (!response.ok) {
    throw new Error(
      `the provider price list at ${url} answered HTTP ${String(response.status,)}`,
    );
  }
  return await response.text();
}

//endregion Fetch
