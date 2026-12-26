/**
 The bytes one IAP tunnel queues to send and the server's cumulative
 acknowledgement of them: frames waiting to go out, frames sent but not yet
 confirmed, and the resumption after a reconnect that puts unconfirmed bytes
 back at the front of the queue.

 @module
 */

import {
  IAP_TUNNEL_MAX_DATA_FRAME,
  IapTunnelProtocolError,
} from './iap-tunnel-protocol.ts';

/**
 Bytes queued for one tunnel.
 */
export type IapTunnelQueue = {
  /**
   Bytes waiting to be sent.
   */
  readonly unsent: Uint8Array[];
  /**
   Bytes sent but not confirmed by the server.
   */
  readonly unconfirmed: Uint8Array[];
  /**
   Cumulative byte count the server confirmed.
   */
  readonly confirmedBytes: number;
  /**
   Queues bytes for sending in maximum-size frames.
   */
  readonly push: (data: Uint8Array,) => void;
  /**
   Takes the next frame to send, or NO_FRAME when none waits.
   */
  readonly take: () => Uint8Array | typeof NO_FRAME;
  /**
   Discards bytes the server confirmed and resolves drained waiters.
   */
  readonly confirm: (bytes: number,) => void;
  /**
   Puts unconfirmed bytes back ahead of queued bytes after a reconnect.
   */
  readonly resendUnconfirmed: () => void;
  /**
   Whether nothing is queued or unconfirmed.
   */
  readonly isEmpty: () => boolean;
  /**
   Resolves once every queued and unconfirmed byte is confirmed.
   */
  readonly whenDrained: () => Promise<void>;
};

/**
 Returned when no frame waits to be sent.
 */
export const NO_FRAME: unique symbol = Symbol('NO_FRAME_SENTINEL: no frame waits to be sent',);

/**
 Makes an empty queue.

 @returns the queue

 @example
 ```ts
 const queue = createTunnelQueue();
 queue.push(new Uint8Array([1]));
 ```
 */
export function createTunnelQueue(): IapTunnelQueue {
  /**
   Bytes waiting to be sent.
   */
  const unsent: Uint8Array[] = [];
  /**
   Bytes sent but not confirmed.
   */
  const unconfirmed: Uint8Array[] = [];
  /**
   Resolvers waiting for the queue to drain.
   */
  const drained: (() => void)[] = [];
  /**
   Changing counts of the queue.
   */
  const counts = { confirmed: 0, };
  /**
   Whether nothing is queued or unconfirmed.

   @returns whether both lists are empty
   */
  function isEmpty(): boolean {
    return (unsent.length === 0) && (unconfirmed.length === 0);
  }
  /**
   Resolves drained waiters when nothing remains.
   */
  function settleDrained(): void {
    if (!isEmpty())
      return;
    for (const resolve of drained.splice(0,))
      resolve();
  }
  /**
   Discards confirmed bytes from the front of the unconfirmed list.

   @param bytes - cumulative confirmed count
   */
  function discardConfirmed(bytes: number,): void {
    if (bytes < counts.confirmed)
      throw new IapTunnelProtocolError(`server confirmed ${String(bytes,)} bytes after ${String(counts.confirmed,)}`,);
    /**
     Bytes still to discard, updated as chunks leave the list.
     */
    const remaining = { value: bytes - counts.confirmed, };
    while ((remaining.value > 0) && (unconfirmed.length > 0)) {
      /**
       Oldest unconfirmed chunk.
       */
      const [chunk,] = unconfirmed;
      if (chunk === undefined)
        break;
      if (chunk.length > remaining.value) {
        unconfirmed[0] = chunk.slice(remaining.value,);
        counts.confirmed += remaining.value;
        remaining.value = 0;
      }
      else {
        unconfirmed.shift();
        counts.confirmed += chunk.length;
        remaining.value -= chunk.length;
      }
    }
    if (remaining.value > 0)
      throw new IapTunnelProtocolError(`server confirmed ${String(bytes,)} bytes but only ${String(counts.confirmed,)} were sent`,);
    settleDrained();
  }
  return {
    confirm(bytes: number,): void {
      discardConfirmed(bytes,);
    },
    /**
     Cumulative byte count the server confirmed.

     @returns the confirmed count
     */
    get confirmedBytes(): number {
      return counts.confirmed;
    },
    isEmpty,
    push(data: Uint8Array,): void {
      for (let offset = 0; offset < data.length; offset += IAP_TUNNEL_MAX_DATA_FRAME) {
        unsent.push(data.slice(
          offset,
          offset + IAP_TUNNEL_MAX_DATA_FRAME,
        ),);
      }
    },
    resendUnconfirmed(): void {
      unsent.unshift(...unconfirmed.splice(0,),);
    },
    take(): Uint8Array | typeof NO_FRAME {
      return unsent.shift() ?? NO_FRAME;
    },
    unconfirmed,
    unsent,
    whenDrained(): Promise<void> {
      if (isEmpty())
        return Promise.resolve();
      /**
       Settles when the queue drains.
       */
      const waiter = Promise.withResolvers<void>();
      drained.push(waiter.resolve,);
      return waiter.promise;
    },
  };
}
