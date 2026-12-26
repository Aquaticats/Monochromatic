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
  parseServerFrame,
  reconnectUrl,
} from './iap-tunnel-protocol.ts';
import {
  createTunnelQueue,
  NO_FRAME,
} from './iap-tunnel-queue.ts';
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
 Delay before the first reconnect try.
 */
const RECONNECT_INITIAL_DELAY_MS = 1_500;

/**
 Longest a reconnect waits between tries.
 */
const RECONNECT_MAX_DELAY_MS = 20_000;

/**
 How long reconnect tries may last.
 */
const RECONNECT_WINDOW_MS = 15 * 60_000;

/**
 Longest the initial handshake and connect answer may take.
 */
const CONNECT_TIMEOUT_MS = 30_000;

/**
 HTTP statuses that refuse a reconnect for good.
 */
const REFUSED_STATUSES: readonly number[] = new Set([
  401,
  403,
]);

//endregion Constants

//region Errors

/**
 The tunnel server refused the token, or closed or failed the handshake.

 @internal
 */
export class IapTunnelRefusedError extends Error {
  /**
   * Name a log prints beside the words.
   */
  override readonly name = 'IapTunnelRefusedError';
}

//endregion Errors

//region Tunnel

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
   Sets the receiver called when the tunnel fails after it opened.
   */
  readonly onFailure: (receiver: (error: unknown,) => void,) => void;
};

/**
 Returned when no session id was received yet.
 */
const NO_SID: unique symbol = Symbol('no session id received yet',);

/**
 Returned when no WebSocket stands.
 */
const NO_SOCKET: unique symbol = Symbol('no socket stands',);

/**
 Returned when no handshake waiter stands.
 */
const NO_WAITER: unique symbol = Symbol('no handshake waiter',);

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
  const state: {
    socket: IapWebSocket | typeof NO_SOCKET;
    sid: Uint8Array | typeof NO_SID;
    waiter: { readonly resolve: () => void; readonly reject: (error: unknown,) => void; } | typeof NO_WAITER;
    generation: number;
    receivedBytes: number;
    ackedBytes: number;
    connected: boolean;
    closed: boolean;
    reconnecting: boolean;
    onFailure?: (error: unknown,) => void;
  } = {
    ackedBytes: 0,
    closed: false,
    connected: false,
    generation: 0,
    receivedBytes: 0,
    reconnecting: false,
    sid: NO_SID,
    socket: NO_SOCKET,
    waiter: NO_WAITER,
  };

  /**
   Encodes and sends one frame on the standing socket.

   @param frame - frame bytes
   */
  function write(frame: Uint8Array,): void {
    if (state.socket !== NO_SOCKET)
      state.socket.send(frame,);
  }

  /**
   Moves queued bytes to the wire while connected, marking them unconfirmed.
   */
  function pump(): void {
    if ((!state.connected) || (state.socket === NO_SOCKET) || state.closed)
      return;
    for (;;) {
      /**
       Next frame payload, or that none waits.
       */
      const chunk = queue.take();
      if (chunk === NO_FRAME)
        return;
      queue.unconfirmed.push(chunk,);
      write(dataFrame(chunk,),);
    }
  }

  /**
   Closes the standing socket, if any.
   */
  function dropSocket(): void {
    /**
     Socket being dropped.
     */
    const dropped = state.socket;
    state.socket = NO_SOCKET;
    state.connected = false;
    if (dropped !== NO_SOCKET) {
      try {
        dropped.close();
      }
      catch (error: unknown) {
        // The socket was already closed; there is nothing left to close.
         error;
      }
    }
  }

  /**
   Ends a tunnel that can no longer run.

   @param error - why
   */
  function failAll(error: unknown,): void {
    state.reconnecting = false;
    if (state.waiter !== NO_WAITER) {
      state.waiter.reject(error,);
      state.waiter = NO_WAITER;
    }
    if (state.closed)
      return;
    state.closed = true;
    if (state.socket !== NO_SOCKET)
      state.socket.close();
    state.socket = NO_SOCKET;
    state.connected = false;
    state.onFailure?.(error,);
  }

  /**
   Handles one server message.

   @param message - binary WebSocket message

   @param kind - which answer frame this socket expects first
   */
  function onMessage(
    message: Uint8Array,
    kind: 'connect' | 'reconnect',
  ): void {
    /**
     Decoded frame.
     */
    let frame: ReturnType<typeof parseServerFrame>;
    try {
      frame = parseServerFrame(message,);
    }
    catch (error: unknown) {
      failAll(error,);
      return;
    }
    if (!state.connected) {
      if ((kind === 'connect') && (frame.tag === 'sid')) {
        state.sid = frame.sid;
        state.connected = true;
        if (state.waiter !== NO_WAITER) {
          state.waiter.resolve();
          state.waiter = NO_WAITER;
        }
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
        if (state.waiter !== NO_WAITER) {
          state.waiter.resolve();
          state.waiter = NO_WAITER;
        }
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
      state.receivedBytes += frame.data.length;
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
   Reconnects with the session id until the window ends.

   @param firstReason - why the first connection ended
   */
  async function reconnect(firstReason: string,): Promise<void> {
    state.reconnecting = true;
    /**
     When the reconnect window ends.
     */
    const deadline = Date.now() + (options.reconnectWindowMs ?? RECONNECT_WINDOW_MS);
    /**
     Delay before the next try.
     */
    let delayMs = options.reconnectInitialDelayMs ?? RECONNECT_INITIAL_DELAY_MS;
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
      await wait(Math.min(delayMs, Math.max(0, deadline - Date.now(),),),);
      delayMs = Math.min(delayMs * 2, RECONNECT_MAX_DELAY_MS,);
      if ((state.closed) || (state.sid === NO_SID)) {
        state.reconnecting = false;
        return;
      }
      /**
       Reconnect URL resuming at the server's received count.
       */
      const url = reconnectUrl({
        ackBytes: state.receivedBytes,
        ...(options.baseUrl === undefined ? {} : { baseUrl: options.baseUrl, }),
        sid: state.sid,
        zone: options.zone,
      },);
      try {
        // oxlint-disable-next-line no-await-in-loop -- the next reconnect opens only after this attempt finished
        await openSocket(
          url,
          'reconnect',
        );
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

  /**
   Handles a socket that ended.

   @param reason - why it ended
   */
  function onSocketEnd(reason: string,): void {
    if (state.closed)
      return;
    if (!state.connected) {
      if (state.waiter !== NO_WAITER) {
        state.waiter
          .reject(new IapTunnelRefusedError(
          `the tunnel connection ended before its handshake answer (${reason})`,
        ),);
        state.waiter = NO_WAITER;
      }
      return;
    }
    if (state.reconnecting)
      return;
    state.connected = false;
    state.socket = NO_SOCKET;
    void reconnect(reason,);
  }

  /**
   Opens one socket and waits for its answer frame.

   @param url - connect or reconnect URL

   @param kind - which answer frame is expected

   @returns after the answer frame was processed
   */
  async function openSocket(
    url: string,
    kind: 'connect' | 'reconnect',
  ): Promise<void> {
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
    const {generation} = state;
    if (state.socket !== NO_SOCKET) {
      try {
        state.socket
          .close();
      }
      catch (error: unknown) {
        // An old socket that already ended needs no second close.
         error;
      }
      state.socket = NO_SOCKET;
    }
    try {
      state.socket = await openIapWebSocket({
        headers: {
          Authorization: `Bearer ${token}`,
          Origin: 'bot:iap-tunneler',
        },
        onClose: function closed(reason: string,): void {
          if (state.generation === generation)
            onSocketEnd(reason,);
        },
        onMessage: function message(data: Uint8Array,): void {
          if (state.generation === generation)
            onMessage(
              data,
              kind,
            );
        },
        origin: 'bot:iap-tunneler',
        subprotocol: 'relay.tunnel.cloudproxy.app',
        url,
      },);
    }
    catch (error: unknown) {
      state.waiter = NO_WAITER;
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
    try {
      await handshake.promise;
    }
    finally {
      clearTimeout(timer,);
      state.waiter = NO_WAITER;
    }
  }

  function close(): void {
    if (state.closed)
      return;
    state.closed = true;
    if (state.socket !== NO_SOCKET)
      state.socket.close();
    state.socket = NO_SOCKET;
    state.connected = false;
  }
  return {
    close,
    async endInput(boundMs = 10_000,): Promise<void> {
      pump();
      if (!queue.isEmpty()) {
        /**
         Settles when the queue drains or the bound passes.
         */
        const drained = Promise.withResolvers<void>();
        queue.onDrained(drained.resolve,);
        await Promise.race([
          wait(boundMs,),
          drained.promise,
        ],);
      }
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
      try {
        await openSocket(
          url,
          'connect',
        );
      }
      catch (error: unknown) {
        state.closed = true;
        if (state.socket !== NO_SOCKET)
          state.socket
            .close();
        state.socket = NO_SOCKET;
        if (error instanceof IapWebSocketHandshakeError) {
          throw new IapTunnelRefusedError(
            `the tunnel handshake failed (${error.message})`,
            { cause: error, },
          );
        }
        throw error;
      }
    },
    onFailure(receiver: (error: unknown,) => void,): void {
      state.onFailure = receiver;
    },
    send(data: Uint8Array,): void {
      if (state.closed)
        throw new Error('the tunnel is closed',);
      queue.push(data,);
      pump();
    },
  };
}

//endregion Tunnel
