/**
 Configuration errors thrown by the LRU cache factory.
 
 Both classes extend `TypeError` to keep the rejection shapes upstream
 `quick-lru` callers already handle (`instanceof TypeError` keeps holding).
 
 @module
 */

//region Errors

/**
 Thrown when a `maxSize` value is not a positive whole number or `Infinity`.
 
 Thrown by `createQuickLru` for the constructor option and by `resize` for
 its new bound, matching upstream `quick-lru`'s single `maxSize` diagnostic.
 
 @example
 ```ts
 import { InvalidMaxSizeError, createQuickLru, } from '\@monochromatic-dev/upstream-fork-quick-lru';
 
 try {
   createQuickLru({ maxSize: 0, });
 }
 catch (error) {
   error instanceof InvalidMaxSizeError; // => true
 }
 ```
 */
export class InvalidMaxSizeError extends TypeError {
  /**
   Builds the error with upstream `quick-lru`'s message text so callers
   migrating from `quick-lru` see identical diagnostics.
   */
  constructor() {
    super('`maxSize` must be a whole number greater than 0 or `Infinity`',);
    this.name = 'InvalidMaxSizeError';
  }
}

/**
 Thrown when the global `maxAge` option is a number that is not greater
 than zero.
 
 Upstream `quick-lru` rejects zero, negative values, and `NaN` here;
 non-number values resolve to `Infinity`, so the fork keeps that acceptance
 rule and message.
 
 @example
 ```ts
 import { InvalidMaxAgeError, createQuickLru, } from '\@monochromatic-dev/upstream-fork-quick-lru';
 
 try {
   createQuickLru({
     maxSize: 1,
     maxAge: 0,
   });
 }
 catch (error) {
   error instanceof InvalidMaxAgeError; // => true
 }
 ```
 */
export class InvalidMaxAgeError extends TypeError {
  /**
   Builds the error with upstream `quick-lru`'s message text so callers
   migrating from `quick-lru` see identical diagnostics.
   */
  constructor() {
    super('`maxAge` must be a number greater than 0',);
    this.name = 'InvalidMaxAgeError';
  }
}

//endregion Errors
