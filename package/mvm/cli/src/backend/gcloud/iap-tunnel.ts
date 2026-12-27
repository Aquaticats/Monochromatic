/**
 A tunnel to one machine port over Google Cloud's IAP WebSocket service,
 following the protocol in the installed Google Cloud SDK
 (`/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/iap_tunnel_websocket.py`
 of Google Cloud SDK 596.0.1): frames of 16384 bytes at most, cumulative
 acknowledgements both ways, a session id from the connect answer, and a
 reconnect that resumes at the server's confirmed received byte count and sends
 again every byte the server had not confirmed receiving.

 @module
 */

import { wait, } from '@monochromatic-dev/async-time-core/ts';

import {
  ackFrame,
  connectUrl,
  dataFrame,
  IAP_TUNNEL_MAX_DATA_FRAME,
  IapTunnelProtocolError,
} from './iap-tunnel-protocol.ts';
import {
  NO_PARSED_FRAME,
  parseMessageOrFail,
} from './iap-tunnel-frame.ts';
import {
  createTunnelQueue,
  NO_FRAME,
} from './iap-tunnel-queue.ts';
import {
  reconnectUntilWindowEnds,
  type TunnelReconnectContext,
} from './iap-tunnel-reconnect.ts';
import {
  IapTunnelRefusedError,
  type IapTunnel,
  type IapTunnelOptions,
  isIapLookupFailedError,
  type TunnelState,
} from './iap-tunnel-types.ts';
import {
  IapWebSocketHandshakeError,
  openIapWebSocket,
  type IapWebSocket,
} from './iap-tunnel-websocket.ts';

//region Constants

/**
 How many decoded bytes may wait before mvm acknowledges the server, twice the
 largest data frame as the SDK recommends (`go/delayed-ack-message`).
 */
const ACK_DELAY_BYTES = 2 * IAP_TUNNEL_MAX_DATA_FRAME;

/**
 Longest the initial handshake and connect answer may take.
 */
const CONNECT_TIMEOUT_MS = 30_000;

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

/**
 Default longest wait for queued bytes to drain on input end.
 */
const INPUT_DRAIN_BOUND_MS = 10_000;

//endregion Constants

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

/**
 Makes one tunnel without connecting it.

 @param options - callbacks, target and timeouts

 @returns the tunnel

 @example
 ```ts
 const tunnel = createIapTunnel({ instance: 'i', onData() {}, port: 22, project: 'p', tokenOf: async () => 't', zone: 'z' });
 ```
 */
export function createIapTunnel(options: IapTunnelOptions,): IapTunnel {
  /**
   Bytes queued to send and the server's confirmation.
   */
  const queue = createTunnelQueue();
  /**
   State shared by the tunnel's callbacks.
   */
  const state: TunnelState = {
    ackedBytes: 0,
    closed: false,
    connected: false,
    generation: 0,
    receivedBytes: 0,
    reconnecting: false,
  };

  /**
   Encodes and sends one frame on the standing socket.

   @param frame - frame bytes
   */
  function write(frame: Uint8Array,): void {
    state.socket
      ?.send(frame,);
  }

  /**
   Moves queued bytes to the wire while connected, marking them unconfirmed.
   */
  function pump(): void {
    if ((!state.connected) || (state.socket === undefined)
      || state.closed)
      return;
    for (;;) {
      /**
       Next frame payload, or that none waits.
       */
      const chunk = queue.take();
      if (chunk === NO_FRAME)
        return;
      queue.unconfirmed
        .push(chunk,);
      write(dataFrame(chunk,),);
    }
  }

  /**
   Ends a tunnel that can no longer run.

   @param error - why
   */
  function failAll(error: unknown,): void {
    state.reconnecting = false;
    state.waiter
      ?.reject(error,);
    delete state.waiter;
    if (state.closed)
      return;
    state.closed = true;
    state.socket
      ?.close();
    delete state.socket;
    state.connected = false;
    state.failure?.(error,);
  }

  /**
   Handles one server message.

   @param message - binary WebSocket message

   @param kind - which answer frame this socket expects first
   */
  function onMessage({
    kind,
    message,
  }: {
    readonly kind: 'connect' | 'reconnect';
    readonly message: Uint8Array;
  },): void {
    /**
     Decoded frame.
     */
    const frame = parseMessageOrFail({
      failAll,
      message,
    },);
    if (frame === NO_PARSED_FRAME)
      return;
    if (!state.connected) {
      if ((kind === 'connect') && (frame.tag === 'sid')) {
        state.sid = frame.sid;
        state.connected = true;
        state.waiter
          ?.resolve();
        delete state.waiter;
        pump();
        return;
      }
      if ((kind === 'reconnect') && (frame.tag === 'reconnect-ack')) {
        try {
          queue.confirm(frame.bytes,);
        }
        catch (error: unknown) {
          failAll(error,);
          return;
        }
        state.connected = true;
        state.waiter
          ?.resolve();
        delete state.waiter;
        queue.resendUnconfirmed();
        pump();
        return;
      }
      failAll(new IapTunnelProtocolError(
        `a ${kind} socket answered frame ${frame.tag} before its handshake answer`,
      ),);
      return;
    }
    if (frame.tag === 'data') {
      state.receivedBytes += frame.data
        .length;
      options.onData(frame.data,);
      if ((state.receivedBytes - state.ackedBytes) > ACK_DELAY_BYTES) {
        state.ackedBytes = state.receivedBytes;
        write(ackFrame(state.ackedBytes,),);
      }
      return;
    }
    if (frame.tag === 'ack') {
      try {
        queue.confirm(frame.bytes,);
      }
      catch (error: unknown) {
        failAll(error,);
      }
      return;
    }
    failAll(new IapTunnelProtocolError(`an open tunnel answered frame ${frame.tag}`,),);
  }

  /**
   Opens one reconnect socket and waits for its answer.

   @param request - reconnect URL
   */
  async function openReconnect(request: { readonly url: string; },): Promise<void> {
    await openSocket({
      kind: 'reconnect',
      url: request.url,
    },);
  }

  /**
   Handles a socket that ended.

   @param reason - why it ended

   @param closeCode - WebSocket close code the server sent, or 0 when none came
   */
  function onSocketEnd(reason: string, closeCode: number,): void {
    if (state.closed)
      return;
    if (!state.connected) {
      state.waiter
        ?.reject(new IapTunnelRefusedError(
          `the tunnel connection ended before its handshake answer (${reason})`,
          closeCode === 0 ? undefined : { closeCode, },
        ),);
      delete state.waiter;
      return;
    }
    if (state.reconnecting)
      return;
    state.connected = false;
    delete state.socket;
    /**
     Reconnect context of this tunnel.
     */
    const reconnectContext: TunnelReconnectContext = {
      ...(options.baseUrl === undefined ? {} : { baseUrl: options.baseUrl, }),
      ...(options.reconnectInitialDelayMs === undefined ? {} : { reconnectInitialDelayMs: options.reconnectInitialDelayMs, }),
      ...(options.reconnectWindowMs === undefined ? {} : { reconnectWindowMs: options.reconnectWindowMs, }),
      failAll,
      openReconnect,
      state,
      zone: options.zone,
    };
    void reconnectUntilWindowEnds({
      context: reconnectContext,
      firstReason: reason,
    },);
  }

  /**
   Opens one socket and waits for its answer frame.

   @param url - connect or reconnect URL

   @param kind - which answer frame is expected
   */
  async function openSocket({
    kind,
    url,
  }: {
    readonly kind: 'connect' | 'reconnect';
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
        onClose: function closed(reason: string, closeCode: number,): void {
          if (state.generation === generation)
            onSocketEnd(
              reason,
              closeCode,
            );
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

  /**
   Ends the tunnel at once.
   */
  function close(): void {
    if (state.closed)
      return;
    state.closed = true;
    state.socket
      ?.close();
    delete state.socket;
    state.connected = false;
  }

  return {
    close,
    async endInput(boundMs = INPUT_DRAIN_BOUND_MS,): Promise<void> {
      pump();
      if (!queue.isEmpty())
        await Promise.race([
          wait(boundMs,),
          queue.whenDrained(),
        ],);
      close();
    },
    async open(): Promise<void> {
      /**
       URL of the first connection.
       */
      const url = connectUrl({
        ...(options.baseUrl === undefined ? {} : { baseUrl: options.baseUrl, }),
        instance: options.instance,
        ...(options.interfaceName === undefined ? {} : { interfaceName: options.interfaceName, }),
        port: options.port,
        project: options.project,
        zone: options.zone,
      },);
      /**
       When this wait for IAP to know the instance began.
       */
      const startedAt = Date.now();
      /**
       Longest all asks may last while IAP does not know the instance yet.
       */
      const boundMs = options.notKnownRetryBoundMs ?? iapNotKnownBoundMs();
      /**
       Pause before asking again while IAP does not know the instance yet.
       */
      const pauseMs = options.notKnownRetryPauseMs ?? iapNotKnownPauseMs();
      for (;;) {
        try {
          // oxlint-disable-next-line no-await-in-loop -- one ask at a time so a lookup failure can be waited out
          await openSocket({
            kind: 'connect',
            url,
          },);
          return;
        }
        catch (error: unknown) {
          /**
           Milliseconds this wait has spent asking.
           */
          const elapsedMs = Date.now() - startedAt;
          if (isIapLookupFailedError(error,) && (elapsedMs < boundMs)) {
            // oxlint-disable-next-line no-await-in-loop -- deliberate pause before asking again
            await wait(Math.min(
              pauseMs,
              boundMs - elapsedMs,
            ),);
            continue;
          }
          state.closed = true;
          state.socket
            ?.close();
          delete state.socket;
          if (error instanceof IapWebSocketHandshakeError) {
            throw new IapTunnelRefusedError(
              `the tunnel handshake failed (${error.message})`,
              { cause: error, },
            );
          }
          throw error;
        }
      }
    },
    whenFailed(): Promise<unknown> {
      /**
       Settles when this tunnel fails after opening.
       */
      const failure = Promise.withResolvers<unknown>();
      state.failure = failure.resolve;
      return failure.promise;
    },
    send(data: Uint8Array,): void {
      if (state.closed)
        throw new Error('the tunnel is closed',);
      queue.push(data,);
      pump();
    },
  };
}
