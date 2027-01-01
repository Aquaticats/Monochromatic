/**
 Errors raised by the store pair.

 @module
 */

/**
 Error raised when a store operation is given an empty key.

 An empty key is not a usable storage key. The two store variants used to
 disagree about one: the async `set` derived a content-hash key that no read
 could address, while the sync `set` stored the literal empty key, so an
 empty-key write in either variant landed somewhere the caller could not name.
 Both variants now refuse an empty key at the method boundary, for `set`,
 `get`, and `delete` alike, and name the call that received it.

 @example
 ```ts
 throw new EmptyKeyError('set');
 ```
 */
export class EmptyKeyError extends Error {
  /**
   Creates an empty-key error.

   @param operation - store method that received the empty key, named in the message

   @example
   ```ts
   new EmptyKeyError('get');
   ```
   */
  public constructor(operation: string,) {
    super(
      `store.${operation} rejects an empty key: a storage key needs at least one character`,
    );
    this.name = 'EmptyKeyError';
  }
}

/**
 Error raised when an LRU eviction policy is configured with a capacity that cannot hold an entry.

 A non-positive or fractional capacity makes the store evict the entry it just wrote, so the
 write appears to succeed while nothing stays stored. Refusing the policy at construction keeps
 that data loss visible at the configuration boundary.

 @example
 ```ts
 throw new InvalidLruMaxSizeError(0);
 ```
 */
export class InvalidLruMaxSizeError extends Error {
  /**
   Creates an invalid LRU capacity error.

   @param maxSize - capacity value the eviction policy received

   @example
   ```ts
   new InvalidLruMaxSizeError(-1);
   ```
   */
  public constructor(maxSize: number,) {
    super(
      `eviction policy maxSize must be a positive integer, received ${String(maxSize,)}`,
    );
    this.name = 'InvalidLruMaxSizeError';
  }
}
