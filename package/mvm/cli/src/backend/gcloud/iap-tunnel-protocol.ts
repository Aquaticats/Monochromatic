/**
 The binary frames and URLs Google Cloud's IAP tunnel speaks, read from the
 installed Google Cloud SDK source
 (`/opt/google-cloud-cli/lib/googlecloudsdk/api_lib/compute/iap_tunnel_websocket_utils.py`
 and `iap_tunnel_websocket.py` of Google Cloud SDK 596.0.1): WebSocket binary
 messages carry a big-endian tag, a length or count, and the bytes.

 Google documents the tunnel as a service, not this frame layout; only the SDK
 source and other open clients define it, so a change here is noticed as a
 frame or handshake this module refuses.

 @module
 */

//region Constants

/**
 WebSocket subprotocol name the tunnel service selects.
 */
export const IAP_TUNNEL_SUBPROTOCOL = 'relay.tunnel.cloudproxy.app';

/**
 Host that serves the tunnel service on the default universe.
 */
export const IAP_TUNNEL_DEFAULT_HOST = 'tunnel.cloudproxy.app';

/**
 Path prefix of the tunnel service.
 */
export const IAP_TUNNEL_PATH_ROOT = '/v4';

/**
 Largest payload one DATA frame carries.
 */
export const IAP_TUNNEL_MAX_DATA_FRAME = 16_384;

/**
 Frame tag of a connect answer holding the session id.
 */
export const TAG_CONNECT_SUCCESS_SID = 0x0001;

/**
 Frame tag of a reconnect answer holding the confirmed byte count.
 */
export const TAG_RECONNECT_SUCCESS_ACK = 0x0002;

/**
 Frame tag of a DATA frame.
 */
export const TAG_DATA = 0x0004;

/**
 Frame tag of an ACK frame holding the cumulative received byte count.
 */
export const TAG_ACK = 0x0007;

/**
 Port the SSH tunnel reaches on a machine.
 */
export const IAP_TUNNEL_PORT = 22;

/**
 Interface name gcloud's `start-iap-tunnel` uses when it connects before
 looking the instance up (`surface/compute/start_iap_tunnel.py` of Google Cloud
 SDK 596.0.1).
 */
export const IAP_TUNNEL_DEFAULT_INTERFACE = 'nic0';

//endregion Constants

//region Frames

/**
 One frame the tunnel server sent.

 @example
 ```ts
 const frame: ServerFrame = { tag: 'sid', sid: new Uint8Array([1]) };
 ```
 */
export type ServerFrame =
  | {
    readonly tag: 'sid';
    readonly sid: Uint8Array;
  }
  | {
    readonly tag: 'reconnect-ack';
    readonly bytes: number;
  }
  | {
    readonly tag: 'data';
    readonly data: Uint8Array;
  }
  | {
    readonly tag: 'ack';
    readonly bytes: number;
  };

/**
 Thrown when a server message has an unknown shape: a protocol change must be
 noticed, never guessed at.

 @internal
 */
export class IapTunnelProtocolError extends Error {
  override readonly name = 'IapTunnelProtocolError';
}

/**
 Builds one DATA frame.

 @param data - payload of at most {@link IAP_TUNNEL_MAX_DATA_FRAME} bytes

 @returns the frame bytes
 */
export function dataFrame(data: Uint8Array,): Uint8Array {
  /**
   The whole frame.
   */
  const frame = new Uint8Array(6 + data.length,);
  /**
   View that writes the big-endian fields.
   */
  const view = new DataView(frame.buffer,);
  view.setUint16(
    0,
    TAG_DATA,
  );
  view.setUint32(
    2,
    data.length,
  );
  frame.set(
    data,
    6,
  );
  return frame;
}

/**
 Builds one ACK frame carrying a cumulative byte count.

 @param receivedBytes - bytes received from the server so far

 @returns the frame bytes
 */
export function ackFrame(receivedBytes: number,): Uint8Array {
  /**
   The whole frame.
   */
  const frame = new Uint8Array(10,);
  /**
   View that writes the big-endian fields.
   */
  const view = new DataView(frame.buffer,);
  view.setUint16(
    0,
    TAG_ACK,
  );
  view.setBigUint64(
    2,
    BigInt(receivedBytes,),
  );
  return frame;
}

/**
 Reads one server message.

 @param message - binary WebSocket message

 @returns the decoded frame

 @throws {@link IapTunnelProtocolError} when the tag is unknown or the message is short
 */
export function parseServerFrame(message: Uint8Array,): ServerFrame {
  if (message.length < 2)
    throw new IapTunnelProtocolError(`server message of ${String(message.length,)} bytes has no tag`,);
  /**
   View over the message.
   */
  const view = new DataView(message.buffer, message.byteOffset, message.byteLength,);
  /**
   Frame tag.
   */
  const tag = view.getUint16(0,);
  if (tag === TAG_CONNECT_SUCCESS_SID) {
    if (message.length < 6)
      throw new IapTunnelProtocolError('connect answer is too short for its length',);
    /**
     Length of the session id.
     */
    const length = view.getUint32(2,);
    if (message.length < 6 + length)
      throw new IapTunnelProtocolError('connect answer is shorter than its session id',);
    return {
      sid: message.slice(
        6,
        6 + length,
      ),
      tag: 'sid',
    };
  }
  if (tag === TAG_RECONNECT_SUCCESS_ACK) {
    if (message.length < 10)
      throw new IapTunnelProtocolError('reconnect answer is too short for its count',);
    return {
      bytes: Number(view.getBigUint64(2,),),
      tag: 'reconnect-ack',
    };
  }
  if (tag === TAG_DATA) {
    if (message.length < 6)
      throw new IapTunnelProtocolError('data frame is too short for its length',);
    /**
     Length of the payload.
     */
    const length = view.getUint32(2,);
    if (message.length < 6 + length)
      throw new IapTunnelProtocolError('data frame is shorter than its payload',);
    return {
      data: message.slice(
        6,
        6 + length,
      ),
      tag: 'data',
    };
  }
  if (tag === TAG_ACK) {
    if (message.length < 10)
      throw new IapTunnelProtocolError('ack frame is too short for its count',);
    return {
      bytes: Number(view.getBigUint64(2,),),
      tag: 'ack',
    };
  }
  throw new IapTunnelProtocolError(`server message carries unknown frame tag 0x${tag.toString(16,)}`,);
}

//endregion Frames

//region URLs

/**
 Percent-encodes bytes for a query value, leaving RFC 3986 unreserved bytes.

 @param bytes - value bytes

 @returns the encoded text
 */
function encodeQueryBytes(bytes: Uint8Array,): string {
  /**
   Pieces of the encoded value.
   */
  const pieces: string[] = [];
  for (const byte of bytes) {
    const unreserved = ((byte >= 0x41) && (byte <= 0x5A))
      || ((byte >= 0x61) && (byte <= 0x7A))
      || ((byte >= 0x30) && (byte <= 0x39))
      || (byte === 0x2D) || (byte === 0x2E) || (byte === 0x5F) || (byte === 0x7E);
    pieces.push(unreserved
      ? String.fromCharCode(byte,)
      : `%${byte.toString(16,)
        .toUpperCase()
        .padStart(
          2,
          '0',
        )}`);
  }
  return pieces.join('',);
}

/**
 Joins a base URL with one endpoint and its query.

 @param baseUrl - service base such as `wss://tunnel.cloudproxy.app/v4`

 @param endpoint - `connect` or `reconnect`

 @param query - query pairs in order

 @returns the full URL
 */
function endpointUrl({
  baseUrl,
  endpoint,
  query,
}: {
  readonly baseUrl: string;
  readonly endpoint: string;
  readonly query: readonly (readonly [string, string])[];
},): string {
  /**
   Trimmed base without a trailing slash.
   */
  const base = baseUrl.replace(/\/+$/u, '',);
  /**
   Query text.
   */
  const search = query.map(function pair([name, value,],) {
    return `${encodeURIComponent(name,)}=${value}`;
  },)
    .join('&',);
  return `${base}/${endpoint}?${search}`;
}

/**
 The connect URL for one instance port.

 @param options - service base, target and whether the new WebSocket protocol is asked

 @returns the URL

 @example
 ```ts
 connectUrl({ project: 'p', zone: 'z', instance: 'i', port: 22 } as never);
 ```
 */
export function connectUrl({
  baseUrl = `wss://${IAP_TUNNEL_DEFAULT_HOST}${IAP_TUNNEL_PATH_ROOT}`,
  instance,
  interfaceName = IAP_TUNNEL_DEFAULT_INTERFACE,
  port,
  project,
  zone,
}: {
  readonly baseUrl?: string;
  readonly instance: string;
  readonly interfaceName?: string;
  readonly port: number;
  readonly project: string;
  readonly zone: string;
},): string {
  return endpointUrl({
    baseUrl,
    endpoint: 'connect',
    query: [
      [
        'project',
        encodeURIComponent(project,),
      ],
      [
        'port',
        String(port,),
      ],
      [
        'newWebsocket',
        'True',
      ],
      [
        'zone',
        encodeURIComponent(zone,),
      ],
      [
        'instance',
        encodeURIComponent(instance,),
      ],
      [
        'interface',
        encodeURIComponent(interfaceName,),
      ],
    ],
  },);
}

/**
 The reconnect URL resuming one session at the server's confirmed received byte
 count.

 @param options - service base, zone, session id and received byte count

 @returns the URL
 */
export function reconnectUrl({
  ackBytes,
  baseUrl = `wss://${IAP_TUNNEL_DEFAULT_HOST}${IAP_TUNNEL_PATH_ROOT}`,
  sid,
  zone,
}: {
  readonly ackBytes: number;
  readonly baseUrl?: string;
  readonly sid: Uint8Array;
  readonly zone: string;
},): string {
  return endpointUrl({
    baseUrl,
    endpoint: 'reconnect',
    query: [
      [
        'sid',
        encodeQueryBytes(sid,),
      ],
      [
        'ack',
        String(ackBytes,),
      ],
      [
        'newWebsocket',
        'True',
      ],
      [
        'zone',
        encodeURIComponent(zone,),
      ],
    ],
  },);
}

//endregion URLs
