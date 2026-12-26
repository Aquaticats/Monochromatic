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
  type ServerFrame,
} from './iap-tunnel-protocol.ts';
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

//endregion Constants

//region Errors

/**
 The tunnel server refused the token, or closed or failed the handshake.

 @internal
 */
export class IapTunnelRefusedError extends Error {
  override readonly name = 'IapTunnelRefusedError';
}

//endregion Errors

//region Tunnel

/**
 One tunnel's callbacks and addressing.

 @internal
 */
export type IapTunnelOptions = {
  readonly baseUrl?: string;
  readonly instance: string;
  readonly interfaceName?: string;
  readonly onData: (data: Uint8Array,) => void;
  readonly port: number;
  readonly project: string;
  readonly tokenOf: () => Promise<string>;
  readonly zone: string;
  readonly connectTimeoutMs?: number;
  readonly reconnectInitialDelayMs?: number;
  readonly reconnectWindowMs?: number;
};

/**
 One tunnel carrying one bidirectional byte stream over IAP.
 */
export class IapTunnel {
  /**
   Bytes queued to send, in order.
   */
  readonly #unsent: Uint8Array[] = [];
  /**
   Bytes sent but not yet acknowledged by the server.
   */
  readonly #unconfirmed: Uint8Array[] = [];
  /**
   Settings of this tunnel.
   */
  readonly #options: IapTunnelOptions;
  /**
   Current WebSocket, when open.
   */
  #socket: IapWebSocket | undefined;
  /**
   Session id the connect answer named.
   */
  #sid: Uint8Array | undefined;
  /**
   Server's cumulative received byte count.
   */
  #receivedBytes = 0;
  /**
   Byte count this tunnel last acknowledged.
   */
  #ackedBytes = 0;
  /**
   Server's confirmed received byte count of what this tunnel sent.
   */
  #confirmedBytes = 0;
  /**
   Whether the current socket completed its connect or reconnect handshake.
   */
  #connected = false;
  /**
   Whether this tunnel is closing or closed.
   */
  #closed = false;
  /**
   Whether a reconnect loop is running.
   */
  #reconnecting = false;
  /**
   Counts sockets opened, so a closed socket's late close event is not taken
   for the current one's.
   */
  #generation = 0;
  /**
   Resolver of the handshake this tunnel waits for.
   */
  #settleHandshake: {
    readonly resolve: () => void;
    readonly reject: (error: unknown,) => void;
  } | undefined;
  /**
   Resolvers waiting for every sent byte to be confirmed.
   */
  readonly #drained: (() => void)[] = [];

  /**
   Arms one tunnel without connecting it.

   @param options - callbacks, target and timeouts
   */
  constructor(options: IapTunnelOptions,) {
    this.#options = options;
  }

  /**
   Opens the first WebSocket and waits for the connect answer.

   @throws {@link IapTunnelRefusedError} when the handshake is refused

   @throws {@link IapTunnelProtocolError} when the server's frames are not this protocol

   @throws Error when no answer arrives before the connect timeout
   */
  async open(): Promise<void> {
    /**
     URL of the first connection.
     */
    const url = connectUrl({
      ...(this.#options.baseUrl === undefined ? {} : { baseUrl: this.#options.baseUrl, }),
      instance: this.#options.instance,
      ...(this.#options.interfaceName === undefined ? {} : { interfaceName: this.#options.interfaceName, }),
      port: this.#options.port,
      project: this.#options.project,
      zone: this.#options.zone,
    },);
    try {
      await this.#openSocket(url, 'connect',);
    }
    catch (error: unknown) {
      this.#closed = true;
      this.#dropSocket();
      if (error instanceof IapWebSocketHandshakeError) {
        throw new IapTunnelRefusedError(
          `the tunnel handshake failed (${error.message})`,
          { cause: error, },
        );
      }
      throw error;
    }
  }

  /**
   Sends bytes to the machine, splitting them into protocol frames.

   @param data - bytes to send
   */
  send(data: Uint8Array,): void {
    if (this.#closed)
      throw new Error('the tunnel is closed',);
    for (let offset = 0; offset < data.length; offset += IAP_TUNNEL_MAX_DATA_FRAME) {
      this.#unsent.push(data.slice(
        offset,
        offset + IAP_TUNNEL_MAX_DATA_FRAME,
      ),);
    }
    this.#pump();
  }

  /**
   Sends all queued bytes before it ends the stream, closing the tunnel once
   every byte is confirmed or the bound passes.

   @param boundMs - longest the drain may take

   @returns after the tunnel closed
   */
  async endInput(boundMs = 10_000,): Promise<void> {
    this.#pump();
    if ((this.#unsent.length > 0) || (this.#unconfirmed.length > 0)) {
      const drained = Promise.withResolvers<void>();
      this.#drained.push(drained.resolve,);
      await Promise.race([
        wait(boundMs,),
        drained.promise,
      ],);
    }
    this.close();
  }

  /**
   Ends the tunnel at once.
   */
  close(): void {
    if (this.#closed)
      return;
    this.#closed = true;
    this.#socket?.close();
    this.#dropSocket();
  }

  /**
   Encodes and sends one frame on the current socket.

   @param frame - frame bytes
   */
  #write(frame: Uint8Array,): void {
    this.#socket?.send(frame,);
  }

  /**
   Moves queued bytes to the wire while connected, marking them unconfirmed.
   */
  #pump(): void {
    if ((!this.#connected) || (this.#socket === undefined) || this.#closed)
      return;
    while (this.#unsent.length > 0) {
      /**
       Next frame payload.
       */
      const chunk = this.#unsent.shift();
      if (chunk === undefined)
        break;
      this.#unconfirmed.push(chunk,);
      this.#write(dataFrame(chunk,),);
    }
  }

  /**
   Drops the current socket without reporting its close again.
   */
  #dropSocket(): void {
    /**
     Socket being dropped.
     */
    const dropped = this.#socket;
    this.#socket = undefined;
    this.#connected = false;
    if (dropped !== undefined) {
      try {
        dropped.close();
      }
      catch {
        // The socket was already closed; there is nothing left to close.
      }
    }
  }

  /**
   Opens one socket and resolves when its answer frame arrived.

   @param url - connect or reconnect URL

   @param kind - which answer frame is expected

   @returns after the answer frame was processed
   */
  async #openSocket(url: string, kind: 'connect' | 'reconnect',): Promise<void> {
    /**
     Token sent in the Authorization header.
     */
    const token = await this.#options.tokenOf();
    /**
     Whether this socket's handshake answer arrived.
     */
    const handshake = Promise.withResolvers<void>();
    this.#settleHandshake = {
      reject: handshake.reject,
      resolve: handshake.resolve,
    };
    /**
     Socket that may still be closing from an earlier attempt.
     */
    const previous = this.#socket;
    if (previous !== undefined) {
      try {
        previous.close();
      }
      catch {
        // An old socket that already ended needs no second close.
      }
    }
    this.#generation += 1;
    const generation = this.#generation;
    try {
      this.#socket = await openIapWebSocket({
        headers: {
          Authorization: `Bearer ${token}`,
          Origin: 'bot:iap-tunneler',
        },
        onClose: (reason,) => {
          if (this.#generation === generation)
            this.#onSocketEnd(reason,);
        },
        onMessage: (message,) => {
          if (this.#generation === generation)
            this.#onMessage(message, kind,);
        },
        subprotocol: 'relay.tunnel.cloudproxy.app',
        url,
      },);
    }
    catch (error: unknown) {
      this.#settleHandshake = undefined;
      throw error;
    }
    /**
     Timer that ends a handshake the server never answers.
     */
    const timeoutMs = this.#options.connectTimeoutMs ?? CONNECT_TIMEOUT_MS;
    const timer = setTimeout(
      function timedOut() {
        handshake.reject(new Error(
          `no tunnel answer arrived within ${String(timeoutMs,)}ms`,
        ),);
      },
      timeoutMs,
    );
    try {
      await handshake.promise;
    }
    finally {
      clearTimeout(timer,);
      this.#settleHandshake = undefined;
    }
  }

  /**
   Handles one server message.

   @param message - binary WebSocket message

   @param kind - which answer frame this socket expects first
   */
  #onMessage(message: Uint8Array, kind: 'connect' | 'reconnect',): void {
    /**
     Decoded frame.
     */
    let frame: ServerFrame;
    try {
      frame = parseServerFrame(message,);
    }
    catch (error: unknown) {
      this.#protocolFailure(error,);
      return;
    }
    if (!this.#connected) {
      if ((kind === 'connect') && (frame.tag === 'sid')) {
        this.#sid = frame.sid;
        this.#connected = true;
        this.#settleHandshake?.resolve();
        this.#pump();
        return;
      }
      if ((kind === 'reconnect') && (frame.tag === 'reconnect-ack')) {
        try {
          this.#confirm(frame.bytes,);
        }
        catch (error: unknown) {
          this.#protocolFailure(error,);
          return;
        }
        this.#connected = true;
        this.#settleHandshake?.resolve();
        this.#resendUnconfirmed();
        this.#pump();
        return;
      }
      this.#protocolFailure(new IapTunnelProtocolError(
        `a ${kind} socket answered frame ${frame.tag} before its handshake answer`,
      ),);
      return;
    }
    if (frame.tag === 'data') {
      this.#receivedBytes += frame.data.length;
      this.#options.onData(frame.data,);
      if (this.#receivedBytes - this.#ackedBytes > ACK_DELAY_BYTES) {
        this.#ackedBytes = this.#receivedBytes;
        this.#write(ackFrame(this.#ackedBytes,),);
      }
      return;
    }
    if (frame.tag === 'ack') {
      try {
        this.#confirm(frame.bytes,);
      }
      catch (error: unknown) {
        this.#protocolFailure(error,);
      }
      return;
    }
    this.#protocolFailure(new IapTunnelProtocolError(
      `an open tunnel answered frame ${frame.tag}`,
    ),);
  }

  /**
   Discards confirmed bytes from the unconfirmed queue.

   @param bytes - cumulative byte count the server confirmed

   @throws {@link IapTunnelProtocolError} when the count decreases or passes what was sent
   */
  #confirm(bytes: number,): void {
    if (bytes < this.#confirmedBytes)
      throw new IapTunnelProtocolError(`server confirmed ${String(bytes,)} bytes after ${String(this.#confirmedBytes,)}`,);
    /**
     Bytes to discard from the front of the unconfirmed queue.
     */
    let remaining = bytes - this.#confirmedBytes;
    while ((remaining > 0) && (this.#unconfirmed.length > 0)) {
      /**
       Oldest unconfirmed chunk.
       */
      const chunk = this.#unconfirmed[0];
      if (chunk === undefined)
        break;
      if (chunk.length > remaining) {
        this.#unconfirmed[0] = chunk.slice(remaining,);
        this.#confirmedBytes += remaining;
        remaining = 0;
      }
      else {
        this.#unconfirmed.shift();
        this.#confirmedBytes += chunk.length;
        remaining -= chunk.length;
      }
    }
    if (remaining > 0)
      throw new IapTunnelProtocolError(`server confirmed ${String(bytes,)} bytes but only ${String(this.#confirmedBytes,)} were sent`,);
    if ((this.#unsent.length === 0) && (this.#unconfirmed.length === 0)) {
      for (const resolve of this.#drained.splice(0,))
        resolve();
    }
  }

  /**
   Puts unconfirmed bytes back ahead of queued bytes after a reconnect.
   */
  #resendUnconfirmed(): void {
    this.#unsent.unshift(...this.#unconfirmed.splice(0,),);
  }

  /**
   Ends the tunnel after a protocol violation.

   @param error - the violation
   */
  #protocolFailure(error: unknown,): void {
    /**
     The error, as an Error.
     */
    const failure = Error.isError(error,)
      ? error
      : new Error('the tunnel server sent an invalid frame',);
    this.#settleHandshake?.reject(failure,);
    this.#failed(failure,);
  }

  /**
   Handles a socket that ended.

   @param reason - why it ended
   */
  #onSocketEnd(reason: string,): void {
    if (this.#closed)
      return;
    if (!this.#connected) {
      if (this.#settleHandshake !== undefined) {
        this.#settleHandshake.reject(new IapTunnelRefusedError(
          `the tunnel connection ended before its handshake answer (${reason})`,
        ),);
      }
      return;
    }
    if (this.#reconnecting)
      return;
    this.#connected = false;
    this.#socket = undefined;
    void this.#reconnect(reason,);
  }

  /**
   Reconnects with the session id until the window ends, sending unconfirmed
   bytes again after each successful reconnect.

   @param firstReason - why the first connection ended
   */
  async #reconnect(firstReason: string,): Promise<void> {
    this.#reconnecting = true;
    /**
     When the reconnect window ends.
     */
    const deadline = Date.now() + (this.#options.reconnectWindowMs ?? RECONNECT_WINDOW_MS);
    /**
     Delay before the next try.
     */
    let delayMs = this.#options.reconnectInitialDelayMs ?? RECONNECT_INITIAL_DELAY_MS;
    for (;;) {
      if (this.#closed) {
        this.#reconnecting = false;
        return;
      }
      if (Date.now() >= deadline) {
        this.#failAll(new Error(`the tunnel connection ended (${firstReason}) and no reconnect succeeded`,),);
        return;
      }
      // oxlint-disable-next-line no-await-in-loop -- reconnect tries follow one another with a delay
      await wait(Math.min(delayMs, Math.max(0, deadline - Date.now())),);
      delayMs = Math.min(delayMs * 2, RECONNECT_MAX_DELAY_MS);
      if ((this.#closed) || (this.#sid === undefined)) {
        this.#reconnecting = false;
        return;
      }
      /**
       Reconnect URL resuming at the server's received count.
       */
      const url = reconnectUrl({
        ackBytes: this.#receivedBytes,
        ...(this.#options.baseUrl === undefined ? {} : { baseUrl: this.#options.baseUrl, }),
        sid: this.#sid,
        zone: this.#options.zone,
      },);
      try {
        // oxlint-disable-next-line no-await-in-loop -- the next reconnect opens only after this attempt finished
        await this.#openSocket(url, 'reconnect',);
        this.#reconnecting = false;
        return;
      }
      catch (error: unknown) {
        if ((error instanceof IapTunnelProtocolError) || (error instanceof IapTunnelRefusedError)) {
          this.#failAll(error,);
          return;
        }
        if (error instanceof IapWebSocketHandshakeError && ((error.status === 401) || (error.status === 403))) {
          this.#failAll(new IapTunnelRefusedError(
            `the tunnel reconnect was refused (${error.message})`,
            { cause: error, },
          ),);
          return;
        }
      }
    }
  }

  /**
   Ends a tunnel that can no longer reconnect.

   @param error - why
   */
  #failAll(error: unknown,): void {
    this.#reconnecting = false;
    this.#settleHandshake?.reject(error,);
    this.#failed(error,);
  }

  /**
   Closes a failed tunnel and lets its listeners know.

   @param error - the failure
   */
  #failed(error: unknown,): void {
    if (this.#closed)
      return;
    this.#closed = true;
    this.#dropSocket();
    this.#onFailure?.(error,);
  }

  /**
   Receiver set by {@link onFailure}.
   */
  #onFailure: ((error: unknown,) => void) | undefined;

  /**
   Sets the receiver called when the tunnel fails after it opened.

   @param receiver - failure receiver
   */
  onFailure(receiver: (error: unknown,) => void,): void {
    this.#onFailure = receiver;
  }
}

//endregion Tunnel
