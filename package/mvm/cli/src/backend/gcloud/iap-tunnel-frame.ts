/**
 Reading one server message of the IAP tunnel and reporting a refused one.

 @module
 */

import {
  parseServerFrame,
  type ServerFrame,
} from './iap-tunnel-protocol.ts';

/**
 Returned when a server message could not be parsed.
 */
export const NO_PARSED_FRAME: unique symbol = Symbol('NO_PARSED_FRAME_SENTINEL: message was refused',);

/**
 Parses one server message or reports the failure that ends the tunnel.

 @param message - binary WebSocket message

 @param failAll - receiver of the refusal that ends the tunnel

 @returns the frame, or the no-frame sentinel

 @example
 ```ts
 const frame = parseMessageOrFail({ failAll() {}, message: new Uint8Array() });
 ```
 */
export function parseMessageOrFail({
  failAll,
  message,
}: {
  readonly failAll: (error: unknown,) => void;
  readonly message: Uint8Array;
},): ServerFrame | typeof NO_PARSED_FRAME {
  try {
    return parseServerFrame(message,);
  }
  catch (error: unknown) {
    failAll(error,);
    return NO_PARSED_FRAME;
  }
}
