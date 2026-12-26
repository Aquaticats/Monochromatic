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
  onFailure?: (error: unknown,) => void;
};

/**
 The tunnel server refused the token, or closed or failed the handshake.

 @internal
 */
export class IapTunnelRefusedError extends Error {
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'IapTunnelRefusedError';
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
