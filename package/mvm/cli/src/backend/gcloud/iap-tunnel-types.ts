/**
 The option, handle and error shapes of mvm's IAP tunnel.

 @module
 */

import type { IapWebSocket, } from './iap-tunnel-websocket.ts';

/**
 One handshake the tunnel waits to settle.
 */
export type HandshakeWaiter = {
  readonly resolve: () => void;
  readonly reject: (error: unknown,) => void;
};

/**
 State shared by one tunnel's callbacks.
 */
export type TunnelState = {
  socket?: IapWebSocket;
  sid?: Uint8Array;
  waiter?: HandshakeWaiter;
  generation: number;
  receivedBytes: number;
  ackedBytes: number;
  connected: boolean;
  closed: boolean;
  reconnecting: boolean;
  failure?: (error: unknown,) => void;
};

/**
 WebSocket close code IAP sends when it does not know the instance yet
 (Google Cloud IAP troubleshooting FAQ, error codes 4047; seen on real machines
 on 2026-12-26).
 */
export const IAP_LOOKUP_FAILED_CLOSE_CODE = 4_047;

/**
 The tunnel server refused the token, or closed or failed the handshake.

 @internal
 */
export class IapTunnelRefusedError extends Error {
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'IapTunnelRefusedError';

  /**
   WebSocket close code when the server closed the connection, or absent.
   */
  readonly closeCode?: number;

  /**
   Binds a refusal to the close code the server sent, when any.

   @param message - words describing the refusal

   @param options - cause and WebSocket close code, when any
   */
  constructor(
    message: string,
    options?: {
      readonly cause?: unknown;
      readonly closeCode?: number;
    },
  ) {
    super(
      message,
      options?.cause === undefined ? undefined : { cause: options.cause, },
    );
    if (options?.closeCode !== undefined)
      this.closeCode = options.closeCode;
  }
}

/**
 Whether a failure is IAP's close saying it does not know the instance yet.

 @param error - failure to inspect

 @returns whether it carries close code 4047

 @example
 ```ts
 isIapLookupFailedError(new IapTunnelRefusedError('x', { closeCode: 4047 })); // true
 ```
 */
export function isIapLookupFailedError(error: unknown,): boolean {
  return (error instanceof IapTunnelRefusedError)
    && (error.closeCode === IAP_LOOKUP_FAILED_CLOSE_CODE);
}

/**
 One tunnel's callbacks and addressing.
 */
export type IapTunnelOptions = {
  /**
   Service base URL; omitted for Google's.
   */
  readonly baseUrl?: string;
  /**
   Instance name.
   */
  readonly instance: string;
  /**
   Network interface; omitted for `nic0`.
   */
  readonly interfaceName?: string;
  /**
   Receives bytes from the machine.
   */
  readonly onData: (data: Uint8Array,) => void;
  /**
   Port on the machine.
   */
  readonly port: number;
  /**
   Project id.
   */
  readonly project: string;
  /**
   Supplies the bearer token.
   */
  readonly tokenOf: () => Promise<string>;
  /**
   Zone name.
   */
  readonly zone: string;
  /**
   Longest the first handshake may take.
   */
  readonly connectTimeoutMs?: number;
  /**
   Delay before asking again when IAP does not know the instance yet.
   */
  readonly notKnownRetryPauseMs?: number;
  /**
   Longest all asks may last while IAP does not know the instance yet.
   */
  readonly notKnownRetryBoundMs?: number;
  /**
   Delay before the first reconnect try.
   */
  readonly reconnectInitialDelayMs?: number;
  /**
   How long reconnect tries may last.
   */
  readonly reconnectWindowMs?: number;
};

/**
 One tunnel carrying one bidirectional byte stream over IAP.
 */
export type IapTunnel = {
  /**
   Opens the first WebSocket and waits for the connect answer.
   */
  readonly open: () => Promise<void>;
  /**
   Sends bytes to the machine.
   */
  readonly send: (data: Uint8Array,) => void;
  /**
   Sends queued bytes, then closes the tunnel.
   */
  readonly endInput: (boundMs?: number,) => Promise<void>;
  /**
   Ends the tunnel at once.
   */
  readonly close: () => void;
  /**
   Resolves with the error when the tunnel fails after it opened.
   */
  readonly whenFailed: () => Promise<unknown>;
};
