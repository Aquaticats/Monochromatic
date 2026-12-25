/**
 Shared types of mvm's provider price lists.

 A price list is read from a provider's own published price source or from a
 dated copy of it. A stale dated copy stays usable and names that it is stale,
 and an unreadable list leaves the offers of that provider unpriced so the
 chooser can name its fallback.

 @module
 */

//region Constants

/**
 Environment variable moving the dated price-list folder, for tests and
 throwaway homes.
 */
export const PRICE_LISTS_DIR_ENV: string = 'MVM_PRICE_LISTS_DIR';

/**
 Milliseconds a dated copy stays fresh before the next read refreshes it.

 Google's Spot pricing page says Spot prices can change up to once every day
 (`doc/planning/google-cloud-in-place-of-beam.md`, "Per-second billing and
 prices"), so the copy is refreshed daily, lazily on the next read.
 */
export const PRICE_LIST_MAX_AGE_MS: number = 86_400_000;

/**
 Milliseconds one provider price-list request may take before it is treated as
 unreadable, matching the 60 s bound the backends give one listing read.
 */
export const PRICE_FETCH_TIMEOUT_MS: number = 60_000;

/**
 Digits in the year field of a `YYYY-MM-DD` date.
 */
const YEAR_FIELD_DIGITS: number = 4;

/**
 Sentinel returned when a provider price list holds no rate for one value, so
 absence travels as a distinct value rather than a nullish union.
 */
export const NO_PRICE_RATE: unique symbol = Symbol(
  'returned when a provider price list holds no rate for one value',
);

//endregion Constants

//region Types

/**
 Whether a price list is current, stale or unavailable.
 */
export type PriceListStatus = 'current' | 'stale' | 'unavailable';

/**
 One provider price list's answer, with its read date and fallback reason when
 it is stale or unavailable.

 @example
 ```ts
 const answer: PriceListRead<Map<string, number>> = { entries: new Map(), readOn: '2026-12-19', source: 'dated-copy', status: 'current' };
 ```
 */
export type PriceListRead<Entries> = {
  /**
   Whether the entries came from a current read, a stale dated copy, or none.
   */
  readonly status: PriceListStatus;
  /**
   Calendar day the price list was read, as `YYYY-MM-DD`, when one was read.
   */
  readonly readOn?: string;
  /**
   Exact moment the price list was read, when one is kept with it.
   */
  readonly readAt?: string;
  /**
   Parsed provider price entries, absent when the list was unreadable.
   */
  readonly entries?: Entries;
  /**
   Where the entries came from: the live provider list or a dated copy.
   */
  readonly source?: 'dated-copy' | 'live';
  /**
   Why a stale or unreadable list fell back, absent when current.
   */
  readonly reason?: string;
};

/**
 Shape of one dated price-list file on disk.

 @example
 ```ts
 const file: DatedPriceListFile<number> = { entries: 1, readOn: '2026-12-19', savedAt: '2026-12-19T18:00:00-05:00', source: 'https://example.test/prices', version: 1 };
 ```
 */
export type DatedPriceListFile<Entries> = {
  /**
   Format version of the dated copy.
   */
  readonly version: 1;
  /**
   Provider list URL or source the entries were read from.
   */
  readonly source: string;
  /**
   Calendar day the provider list was read, as `YYYY-MM-DD`.
   */
  readonly readOn: string;
  /**
   ISO 8601 timestamp with offset when this dated copy was written.
   */
  readonly savedAt: string;
  /**
   Normalized provider price entries.
   */
  readonly entries: Entries;
};

//endregion Types

//region Dates

/**
 Formats one moment as the calendar day in its own local timezone, as
 `YYYY-MM-DD`.

 @param date - moment to format

 @returns local calendar day

 @example
 ```ts
 localDateString(new Date('2026-12-19T21:45:00-05:00')); // '2026-12-19'
 ```
 */
export function localDateString(date: Date,): string {
  /**
   Padded year, month and day of the local calendar.
   */
  const year = String(date.getFullYear(),)
    .padStart(
    YEAR_FIELD_DIGITS,
    '0',
    );
  /**
   Padded month number.
   */
  const month = String(date.getMonth() + 1,)
    .padStart(
    2,
    '0',
    );
  /**
   Padded day number.
   */
  const day = String(date.getDate(),)
    .padStart(
    2,
    '0',
    );
  return `${year}-${month}-${day}`;
}

//endregion Dates
