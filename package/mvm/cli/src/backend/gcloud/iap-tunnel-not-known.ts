/**
 The bounded wait of mvm's own IAP tunnel while the service does not know the
 instance yet: close code 4047 after a fresh machine is made.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  IapTunnelRefusedError,
  isIapLookupFailedError,
} from './iap-tunnel-types.ts';
import { IapWebSocketHandshakeError, } from './iap-tunnel-websocket.ts';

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

//region Asking

/**
 Asks IAP for a tunnel, asking again after the pause while it answers close
 4047 that it does not know the instance yet, until the bound passes.

 @param ask - one connect ask

 @param boundMs - longest all asks may last

 @param pauseMs - pause before asking again

 @example
 ```ts
 await askUntilKnown({ ask: async () => {}, boundMs: 60_000, pauseMs: 1_000 });
 ```
 */
export async function askUntilKnown({
  ask,
  boundMs,
  pauseMs,
}: {
  readonly ask: () => Promise<void>;
  readonly boundMs: number;
  readonly pauseMs: number;
},): Promise<void> {
  /**
   When this wait for IAP to know the instance began.
   */
  const startedAt = Date.now();
  for (;;) {
    try {
      // oxlint-disable-next-line no-await-in-loop -- one ask at a time so a lookup failure can be waited out
      await ask();
      return;
    }
    catch (error: unknown) {
      /**
       Milliseconds this wait has spent asking.
       */
      const elapsedMs = Date.now() - startedAt;
      if ((!isIapLookupFailedError(error,)) || (elapsedMs >= boundMs))
        throw error;
      // oxlint-disable-next-line no-await-in-loop -- deliberate pause before asking again
      await wait(Math.min(
        pauseMs,
        boundMs - elapsedMs,
      ),);
    }
  }
}

//endregion Asking

//region Opening

/**
 Opens the first connect ask, asking again while IAP does not know the
 instance yet, and cleans the tunnel up when it gives up.

 @param open - opens one connect socket

 @param onFailed - cleans up the tunnel before a final failure is thrown

 @param url - connect URL

 @param boundMs - longest all asks may last

 @param pauseMs - pause before asking again

 @example
 ```ts
 await openTunnelSocket({ boundMs: 60_000, onFailed() {}, open: async () => {}, pauseMs: 1_000, url: 'ws://127.0.0.1:1/' });
 ```
 */
export async function openTunnelSocket({
  boundMs,
  onFailed,
  open,
  pauseMs,
  url,
}: {
  readonly boundMs: number;
  readonly onFailed: () => void;
  readonly open: (request: {
    readonly kind: 'connect';
    readonly url: string;
  },) => Promise<void>;
  readonly pauseMs: number;
  readonly url: string;
},): Promise<void> {
  try {
    await askUntilKnown({
      ask: async function ask(): Promise<void> {
        await open({
          kind: 'connect',
          url,
        },);
      },
      boundMs,
      pauseMs,
    },);
  }
  catch (error: unknown) {
    onFailed();
    if (error instanceof IapWebSocketHandshakeError) {
      throw new IapTunnelRefusedError(
        `the tunnel handshake failed (${error.message})`,
        { cause: error, },
      );
    }
    throw error;
  }
}

//endregion Opening
