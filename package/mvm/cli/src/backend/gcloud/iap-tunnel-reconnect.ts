/**
 The bounded reconnect of one IAP tunnel: tries the reconnect URL with the
 session id until the window ends, waiting longer after each failed try and
 sending unconfirmed bytes again once the server answered.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { MS_PER_MINUTE, } from '@monochromatic-dev/const-core/ts';

import {
  IapTunnelProtocolError,
  reconnectUrl,
} from './iap-tunnel-protocol.ts';
import {
  IapTunnelRefusedError,
  type IapTunnelOptions,
} from './iap-tunnel-types.ts';
import { IapWebSocketHandshakeError, } from './iap-tunnel-websocket.ts';

//region Constants

/**
 Delay before the first reconnect try.
 */
const RECONNECT_INITIAL_DELAY_MS = 1_500;

/**
 Longest a reconnect waits between tries.
 */
const RECONNECT_MAX_DELAY_MS = 20_000;

/**
 Minutes reconnect tries may last.
 */
const RECONNECT_WINDOW_MINUTES = 15;

/**
 How long reconnect tries may last.
 */
const RECONNECT_WINDOW_MS = RECONNECT_WINDOW_MINUTES * MS_PER_MINUTE;

/**
 How many times the reconnect delay doubles.
 */
const DOUBLE = 2;

/**
 HTTP status refusing the bearer token.
 */
const HTTP_UNAUTHORIZED = 401;

/**
 HTTP status refusing permission.
 */
const HTTP_FORBIDDEN = 403;

/**
 HTTP statuses that refuse a reconnect for good.
 */
const REFUSED_STATUSES: ReadonlySet<number> = new Set([
  HTTP_UNAUTHORIZED,
  HTTP_FORBIDDEN,
]);

//endregion Constants

/**
 What the reconnect loop reads and changes of its tunnel.
 */
export type TunnelReconnectState = {
  /**
   Whether the tunnel was closed.
   */
  closed: boolean;
  /**
   Whether a reconnect loop runs.
   */
  reconnecting: boolean;
  /**
   Session id the connect answer gave.
   */
  sid?: Uint8Array;
  /**
   Bytes received from the server so far.
   */
  receivedBytes: number;
};

/**
 What the reconnect loop needs of its tunnel.
 */
export type TunnelReconnectContext = {
  /**
   Service base URL, omitted for Google's.
   */
  readonly baseUrl?: string;
  /**
   First delay before a reconnect try.
   */
  readonly reconnectInitialDelayMs?: number;
  /**
   How long tries may last.
   */
  readonly reconnectWindowMs?: number;
  /**
   Zone name.
   */
  readonly zone: string;
  /**
   State shared with the tunnel's callbacks.
   */
  readonly state: TunnelReconnectState;
  /**
   Ends the tunnel after a failure that ends it.
   */
  readonly failAll: (error: unknown,) => void;
  /**
   Opens one reconnect socket and waits for its answer.
   */
  readonly openReconnect: (request: { readonly url: string; },) => Promise<void>;
};

/**
 Builds the reconnect context of one tunnel.

 @param failAll - ends the tunnel after a failure that ends it

 @param openReconnect - opens one reconnect socket and waits for its answer

 @param options - tunnel settings and addressing

 @param state - state shared with the tunnel's callbacks

 @returns the reconnect context

 @example
 ```ts
 reconnectContextOf({ failAll() {}, openReconnect: async () => {}, options, state });
 ```
 */
export function reconnectContextOf({
  failAll,
  openReconnect,
  options,
  state,
}: {
  readonly failAll: (error: unknown,) => void;
  readonly openReconnect: (request: { readonly url: string; },) => Promise<void>;
  readonly options: IapTunnelOptions;
  readonly state: TunnelReconnectState;
},): TunnelReconnectContext {
  return {
    ...(options.baseUrl === undefined ? {} : { baseUrl: options.baseUrl, }),
    ...(options.reconnectInitialDelayMs === undefined ? {} : { reconnectInitialDelayMs: options.reconnectInitialDelayMs, }),
    ...(options.reconnectWindowMs === undefined ? {} : { reconnectWindowMs: options.reconnectWindowMs, }),
    failAll,
    openReconnect,
    state,
    zone: options.zone,
  };
}

/**
 Reconnects with the session id until the window ends.

 @param context - tunnel settings, shared state and callbacks

 @param firstReason - why the first connection ended

 @example
 ```ts
 await reconnectUntilWindowEnds({ context, firstReason: 'closed' });
 ```
 */
export async function reconnectUntilWindowEnds({
  context,
  firstReason,
}: {
  readonly context: TunnelReconnectContext;
  readonly firstReason: string;
},): Promise<void> {
  /**
   State the context shares.
   */
  const {
    failAll,
    state,
  } = context;
  state.reconnecting = true;
  /**
   When the reconnect window ends.
   */
  const deadline = Date.now() + (context.reconnectWindowMs ?? RECONNECT_WINDOW_MS);
  /**
   Delay before the next try, doubled after each failed try.
   */
  const delay = { ms: context.reconnectInitialDelayMs ?? RECONNECT_INITIAL_DELAY_MS, };
  for (;;) {
    if (state.closed) {
      state.reconnecting = false;
      return;
    }
    if (Date.now() >= deadline) {
      failAll(new Error(`the tunnel connection ended (${firstReason}) and no reconnect succeeded`,),);
      return;
    }
    // oxlint-disable-next-line no-await-in-loop -- reconnect tries follow one another with a delay
    await wait(Math.min(
      delay.ms,
      Math.max(
        0,
        deadline - Date.now(),
      ),
    ),);
    delay.ms = Math.min(
      delay.ms * DOUBLE,
      RECONNECT_MAX_DELAY_MS,
    );
    if ((state.closed) || (state.sid === undefined)) {
      state.reconnecting = false;
      return;
    }
    /**
     Reconnect URL resuming at the server's received count.
     */
    const url = reconnectUrl({
      ackBytes: state.receivedBytes,
      ...(context.baseUrl === undefined ? {} : { baseUrl: context.baseUrl, }),
      sid: state.sid,
      zone: context.zone,
    },);
    try {
      // oxlint-disable-next-line no-await-in-loop -- the next reconnect opens only after this attempt finished
      await context.openReconnect({ url, },);
      state.reconnecting = false;
      return;
    }
    catch (error: unknown) {
      if ((error instanceof IapTunnelProtocolError) || (error instanceof IapTunnelRefusedError)) {
        failAll(error,);
        return;
      }
      if ((error instanceof IapWebSocketHandshakeError) && REFUSED_STATUSES.has(error.status,)) {
        failAll(new IapTunnelRefusedError(
          `the tunnel reconnect was refused (${error.message})`,
          { cause: error, },
        ),);
        return;
      }
    }
  }
}
