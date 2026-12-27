/**
 The bounded wait of mvm's own IAP tunnel while the service does not know the
 instance yet: close code 4047 after a fresh machine is made.

 @module
 */

//region Constants

/**
 Environment variable overriding how long all asks may last while IAP does
 not know the instance yet, in milliseconds, for a test or a caller with a
 shorter wait; invalid or non-positive values keep the default.
 */
export const IAP_NOT_KNOWN_BOUND_ENV = 'MVM_GCLOUD_IAP_NOT_KNOWN_BOUND_MS';

/**
 Environment variable overriding the pause before asking again when IAP does
 not know the instance yet, in milliseconds; invalid or non-positive values
 keep the default.
 */
export const IAP_NOT_KNOWN_PAUSE_ENV = 'MVM_GCLOUD_IAP_NOT_KNOWN_PAUSE_MS';

/**
 Default longest all asks may last while IAP does not know the instance yet.

 Measured on five real machines on 2026-12-26 and 2026-12-27: IAP answered
 close 4047 for 17.839 to 23.741 s after `gcloud compute instances create`
 returned, then stopped. 60 s is 2.5 times the longest measured wait.
 */
const NOT_KNOWN_RETRY_BOUND_MS = 60_000;

/**
 Default pause before asking again when IAP does not know the instance yet.
 */
const NOT_KNOWN_RETRY_PAUSE_MS = 1_000;

//endregion Constants

//region Readers

/**
 Reads the longest all asks may last while IAP does not know the instance yet.

 @returns milliseconds from {@link IAP_NOT_KNOWN_BOUND_ENV}, or the default
 when unset or unusable

 @example
 ```ts
 iapNotKnownBoundMs(); // 60_000 without the variable
 ```
 */
export function iapNotKnownBoundMs(): number {
  /**
   Whole number of milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(
    process.env[IAP_NOT_KNOWN_BOUND_ENV]
      ?? '',
  ),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : NOT_KNOWN_RETRY_BOUND_MS;
}

/**
 Reads the pause before asking again when IAP does not know the instance yet.

 @returns milliseconds from {@link IAP_NOT_KNOWN_PAUSE_ENV}, or the default
 when unset or unusable

 @example
 ```ts
 iapNotKnownPauseMs(); // 1_000 without the variable
 ```
 */
export function iapNotKnownPauseMs(): number {
  /**
   Whole number of milliseconds the variable holds, or NaN when it holds anything else.
   */
  const configured = Math.trunc(Number(
    process.env[IAP_NOT_KNOWN_PAUSE_ENV]
      ?? '',
  ),);
  return ((Number.isFinite(configured,)) && (configured > 0))
    ? configured
    : NOT_KNOWN_RETRY_PAUSE_MS;
}

//endregion Readers
