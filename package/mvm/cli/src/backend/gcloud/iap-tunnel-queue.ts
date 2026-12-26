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
   Runs one callback once every byte is confirmed.
   */
  readonly onDrained: (callback: () => void,) => void;
};

/**
 Returned when no frame waits to be sent.
 */
export const NO_FRAME: unique symbol = Symbol('no frame waits to be sent',);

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
   Callbacks waiting for the queue to drain.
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
   Runs drained waiters when nothing remains.

   @returns nothing
   */
  function settleDrained(): void {
    if (isEmpty()) {
      for (const callback of drained.splice(0,))
        callback();
    }
  }
  return {
    confirm(bytes: number,): void {
      if (bytes < counts.confirmed)
        throw new IapTunnelProtocolError(`server confirmed ${String(bytes,)} bytes after ${String(counts.confirmed,)}`,);
      /**
       Bytes still to discard from the front of the unconfirmed list.
       */
      let remaining = bytes - counts.confirmed;
      while ((remaining > 0) && (unconfirmed.length > 0)) {
        /*
         Oldest unconfirmed chunk, which exists because the list is not empty.
         */
        const [chunk,] = unconfirmed;
        if (chunk === undefined)
          break;
        if (chunk.length > remaining) {
          unconfirmed[0] = chunk.slice(remaining,);
          counts.confirmed += remaining;
          remaining = 0;
        }
        else {
          unconfirmed.shift();
          counts.confirmed += chunk.length;
          remaining -= chunk.length;
        }
      }
      if (remaining > 0)
        throw new IapTunnelProtocolError(`server confirmed ${String(bytes,)} bytes but only ${String(counts.confirmed,)} were sent`,);
      settleDrained();
    },
    get confirmedBytes(): number {
      return counts.confirmed;
    },
    isEmpty,
    onDrained(callback: () => void,): void {
      if (isEmpty())
        callback();
      else
        drained.push(callback,);
    },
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
  };
}
