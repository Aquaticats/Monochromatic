/**
 How often this backend reads the provider's state again while it waits for a
 machine to change.

 Every wait of this backend reads the same way: one request, the status it gives,
 a pause, and the next request. The pause is written once here so a wait that
 adds a read of its own reads at the same rate as the others, and so a rate the
 provider asked for has one place to change.

 @module
 */

//region Constants

/**
 Delay between two reads of the provider's state.

 Three seconds is the shortest wait OVHcloud's own client puts between two
 attempts at one request (`github.com/ovh/sdk-python`, `src/ovhcloud/_core/_retry.py`,
 `MIN_RETRY_DELAY`: `3.0`), so a run that repeats a read at this rate asks no more
 often than the provider's own client would.
 */
export const POLL_INTERVAL_MS = 3_000;

//endregion Constants
