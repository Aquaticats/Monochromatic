/**
 LRU cache configuration parsing and validation.
 
 Accepts upstream `quick-lru`'s constructor options and normalizes them into
 one resolved record, so the cache itself never branches on its input shape.
 Validation keeps upstream `quick-lru`'s acceptance rules and error message
 texts exactly: `maxSize` must be a positive whole number or `Infinity`, and
 the global `maxAge` is rejected when it is a number not greater than zero.
 
 @module
 */

import {
  InvalidMaxAgeError,
  InvalidMaxSizeError,
} from './errors.ts';

//region Types

/**
 LRU cache configuration accepted by `createQuickLru`.
 
 Mirrors upstream `quick-lru`'s `Options` with the same defaults and the
 same validation error messages.
 
 @typeParam Key - cache key type
 
 @typeParam Value - cache value type
 
 @example
 ```ts
 const options: QuickLruOptions<string, number> = {
   maxSize: 100,
   maxAge: 60_000,
   onEviction: function logEvicted(key: string, value: number): void {
     console.log(key, value);
   },
 };
 ```
 */
export type QuickLruOptions<Key, Value> = {
  /**
   Target maximum number of items before evicting the least recently used
   ones. Must be a positive whole number or `Infinity`.
   */
  readonly maxSize: number;
  /**
   Milliseconds an item may remain in the cache before lazy expiry removes
   it. Must be a number greater than `0`; non-number values resolve to
   `Number.POSITIVE_INFINITY`, meaning items never expire.
   
   @defaultValue Number.POSITIVE_INFINITY
   */
  readonly maxAge?: number;
  /**
   Called right before an item is evicted by LRU pressure, TTL expiry, or a
   manual `evict` call. Never called for `delete` or `clear`.
   */
  readonly onEviction?: (
    key: Key,
    value: Value
  ) => void;
};

/**
 Validated cache configuration with every lifetime bound present.
 
 `onEviction` is deliberately absent: upstream stores the callback
 unchanged and only checks `typeof === 'function'` at notification time, so
 the cache carries it straight from its input instead of through this
 record.
 
 @example
 ```ts
 const resolved: ResolvedQuickLruOptions = {
   maxSize: 100,
   maxAge: Number.POSITIVE_INFINITY,
 };
 ```
 */
export type ResolvedQuickLruOptions = {
  /**
   Validated `maxSize`, kept in its original runtime form exactly as
   upstream stores it.
   */
  readonly maxSize: number;
  /**
   Validated global lifetime bound, `Number.POSITIVE_INFINITY` when the
   input carries no usable `maxAge`.
   */
  readonly maxAge: number;
};

//endregion Types

//region Validation

/**
 Validates one `maxSize` value, keeping upstream `quick-lru`'s acceptance
 rule (a positive whole number or `Infinity`) and error message.
 
 The input type matches upstream's declared `maxSize: number`; runtime
 values of another type or with a fractional or non-positive value are
 rejected exactly as upstream rejects them.
 
 @param maxSize - Candidate maximum size of unknown runtime type.
 
 @returns The same value, proven to be an accepted maximum size.
 
 @throws InvalidMaxSizeError when the value is not a positive whole number
 or `Infinity`.
 
 @example
 ```ts
 validateMaxSize(2); // => 2
 ```
 */
export function validateMaxSize(maxSize?: number,): number {
  if (((typeof maxSize) !== 'number')
    || (!(maxSize > 0))
    || ((!Number.isInteger(maxSize,)) && (maxSize !== Number.POSITIVE_INFINITY)))
    throw new InvalidMaxSizeError();
  return maxSize;
}

/**
 Resolves the global `maxAge`, keeping upstream `quick-lru`'s acceptance
 rule: a number not greater than zero is rejected, a positive number is
 stored as given, and any non-number becomes `Number.POSITIVE_INFINITY`.
 
 @param maxAge - Candidate global lifetime of unknown runtime type.
 
 @returns The same value when it is a number, otherwise
 `Number.POSITIVE_INFINITY`.
 
 @throws InvalidMaxAgeError when the value is a number not greater than
 zero.
 
 @example
 ```ts
 resolveMaxAge(undefined,); // => Number.POSITIVE_INFINITY
 ```
 */
export function resolveMaxAge(maxAge?: number,): number {
  if (((typeof maxAge) === 'number') && (!(maxAge > 0)))
    throw new InvalidMaxAgeError();
  return (typeof maxAge) === 'number'
    ? maxAge
    : Number.POSITIVE_INFINITY;
}

//endregion Validation

//region Resolution

/**
 Normalizes `createQuickLru`'s input into one validated record.
 
 The input parameter defaults to an empty object and reads its fields by
 property access, mirroring upstream `quick-lru`'s `constructor(options =
 {})` shape: a missing argument reaches the `maxSize` validation and fails
 with the same configuration error, and a `null` argument fails on the same
 property read with the same plain `TypeError`.
 
 Validation order matches upstream: `maxSize` is checked before `maxAge`.
 
 @param options - Cache options as upstream accepts them at runtime.
 
 @returns Validated bounds with every lifetime field present.
 
 @throws InvalidMaxSizeError when `maxSize` is not a positive whole number
 or `Infinity`.
 
 @throws InvalidMaxAgeError when `maxAge` is a number not greater than
 zero.
 
 @throws TypeError when `options` is `null`, from the same property read
 upstream performs, matching upstream `quick-lru`.
 
 @example
 ```ts
 resolveQuickLruOptions({ maxSize: 10, },);
 // => { maxSize: 10, maxAge: Number.POSITIVE_INFINITY }
 ```
 */
export function resolveQuickLruOptions(
  options: {
    /**
     Candidate target maximum number of items.
     */
    readonly maxSize?: number;
    /**
     Candidate global lifetime in milliseconds.
     */
    readonly maxAge?: number;
  } = {},
): ResolvedQuickLruOptions {
  /**
   Validated maximum size, checked before `maxAge` to preserve upstream
   `quick-lru`'s error precedence.
   */
  const maxSize = validateMaxSize(options.maxSize,);
  return {
    maxSize,
    maxAge: resolveMaxAge(options.maxAge,),
  };
}

//endregion Resolution
