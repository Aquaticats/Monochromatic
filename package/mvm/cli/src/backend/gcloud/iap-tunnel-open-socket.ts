/**
 One connect or reconnect socket of mvm's own IAP tunnel and the wait for its
 handshake answer.

 @module
 */

import type {
  IapTunnelOptions,
  TunnelState,
} from './iap-tunnel-types.ts';
import { openIapWebSocket, } from './iap-tunnel-websocket.ts';

//region Constants

/**
 Longest the initial handshake and connect answer may take.
 */
const CONNECT_TIMEOUT_MS = 30_000;

//endregion Constants

//region Opening

/**
 Opens one socket and waits for its answer frame or the handshake bound.

 @param kind - which answer frame this socket expects first

 @param onClose - handles the socket ending

 @param onMessage - handles one server message

 @param options - tunnel settings and addressing

 @param state - state shared with the tunnel's callbacks

 @param url - connect or reconnect URL

 @example
 ```ts
 await openTunnelSocketAttempt({ kind: 'connect', onClose() {}, onMessage() {}, options, state, url: 'ws://127.0.0.1:1/' });
 ```
 */
export async function openTunnelSocketAttempt({
  kind,
  onClose,
  onMessage,
  options,
  state,
  url,
}: {
  readonly kind: 'connect' | 'reconnect';
  readonly onClose: (ended: {
    readonly closeCode: number;
    readonly reason: string;
  },) => void;
  readonly onMessage: (event: {
    readonly kind: 'connect' | 'reconnect';
    readonly message: Uint8Array;
  },) => void;
  readonly options: IapTunnelOptions;
  readonly state: TunnelState;
  readonly url: string;
},): Promise<void> {
  /**
   Bearer token for this connection.
   */
  const token = await options.tokenOf();
  /**
   Settles when the answer frame arrives or the bound passes.
   */
  const handshake = Promise.withResolvers<void>();
  state.waiter = {
    reject: handshake.reject,
    resolve: handshake.resolve,
  };
  state.generation += 1;
  /**
   Generation of the socket this attempt opens.
   */
  const { generation, } = state;
  state.socket
    ?.close();
  delete state.socket;
  try {
    state.socket = await openIapWebSocket({
      headers: {
        Authorization: `Bearer ${token}`,
        Origin: 'bot:iap-tunneler',
      },
      onClose: function closed({
        closeCode,
        reason,
      }: {
        readonly closeCode: number;
        readonly reason: string;
      },): void {
        if (state.generation === generation)
          onClose({
            closeCode,
            reason,
          },);
      },
      onMessage: function message(data: Uint8Array,): void {
        if (state.generation === generation)
          onMessage({
            kind,
            message: data,
          },);
      },
      origin: 'bot:iap-tunneler',
      subprotocol: 'relay.tunnel.cloudproxy.app',
      url,
    },);
  }
  catch (error: unknown) {
    delete state.waiter;
    throw error;
  }
  /**
   Bound of the handshake answer.
   */
  const timeoutMs = options.connectTimeoutMs ?? CONNECT_TIMEOUT_MS;
  /**
   Timer that ends a handshake the server never answers.
   */
  const timer = setTimeout(
    function timedOut(): void {
      handshake.reject(new Error(`no tunnel answer arrived within ${String(timeoutMs,)}ms`,),);
    },
    timeoutMs,
  );
  /**
   Clears the handshake wait when this scope ends.
   */
  using _cleanup = {
    [Symbol.dispose](): void {
      clearTimeout(timer,);
      delete state.waiter;
    },
  };
  await handshake.promise;
}

//endregion Opening
