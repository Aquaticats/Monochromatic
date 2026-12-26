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
 Port the SSH tunnel reaches on a machine.
 */
export const IAP_TUNNEL_PORT = 22;

/**
 Frame tag of a connect answer holding the session id.
 */
export const TAG_CONNECT_SUCCESS_SID = 0x00_01;

/**
 Frame tag of a reconnect answer holding the confirmed byte count.
 */
export const TAG_RECONNECT_SUCCESS_ACK = 0x00_02;

/**
 Frame tag of a DATA frame.
 */
export const TAG_DATA = 0x00_04;

/**
 Frame tag of an ACK frame holding the cumulative received byte count.
 */
export const TAG_ACK = 0x00_07;

/**
 Interface name gcloud's `start-iap-tunnel` uses when it connects before
 looking the instance up (`surface/compute/start_iap_tunnel.py` of Google Cloud
 SDK 596.0.1).
 */
export const IAP_TUNNEL_DEFAULT_INTERFACE = 'nic0';

/**
 Bytes of a frame tag.
 */
const TAG_BYTES = 2;

/**
 Bytes of a frame length.
 */
const LENGTH_BYTES = 4;

/**
 Bytes of a frame count.
 */
const COUNT_BYTES = 8;

/**
 Bytes before a payload: tag and length.
 */
const PAYLOAD_HEADER_BYTES = TAG_BYTES + LENGTH_BYTES;

/**
 Bytes before an ack or reconnect count.
 */
const COUNT_HEADER_BYTES = TAG_BYTES + COUNT_BYTES;

/**
 Byte value of a hyphen.
 */
const HYPHEN_BYTE = 0x2D;

/**
 Byte value of a full stop.
 */
const FULL_STOP_BYTE = 0x2E;

/**
 Byte value of an underscore.
 */
const UNDERSCORE_BYTE = 0x5F;

/**
 Byte value of a tilde.
 */
const TILDE_BYTE = 0x7E;

/**
 Byte value of an upper-case A.
 */
const UPPER_A_BYTE = 0x41;

/**
 Byte value of an upper-case Z.
 */
const UPPER_Z_BYTE = 0x5A;

/**
 Byte value of a lower-case a.
 */
const LOWER_A_BYTE = 0x61;

/**
 Byte value of a lower-case z.
 */
const LOWER_Z_BYTE = 0x7A;

/**
 Byte value of a digit zero.
 */
const ZERO_BYTE = 0x30;

/**
 Byte value of a digit nine.
 */
const NINE_BYTE = 0x39;

/**
 Byte values of the RFC 3986 unreserved characters not in a range.
 */
const UNRESERVED_PUNCTUATION: ReadonlySet<number> = new Set([
  HYPHEN_BYTE,
  FULL_STOP_BYTE,
  UNDERSCORE_BYTE,
  TILDE_BYTE,
]);

/**
 Numeric bases of the encoded URL.
 */
const HEXADECIMAL = 16;

/**
 Digits of one encoded byte.
 */
const ENCODED_BYTE_DIGITS = 2;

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
  /**
   Name a log prints beside the words.
   */
  override readonly name = 'IapTunnelProtocolError';
}

/**
 Builds one DATA frame.

 @param data - payload of at most {@link IAP_TUNNEL_MAX_DATA_FRAME} bytes

 @returns the frame bytes

 @example
 ```ts
 const frame = dataFrame(new Uint8Array([1, 2, 3]));
 ```
 */
export function dataFrame(data: Uint8Array,): Uint8Array {
  /**
   The whole frame.
   */
  const frame = new Uint8Array(PAYLOAD_HEADER_BYTES + data.length,);
  /**
   View that writes the big-endian fields.
   */
  const view = new DataView(frame.buffer,);
  view.setUint16(
    0,
    TAG_DATA,
  );
  view.setUint32(
    TAG_BYTES,
    data.length,
  );
  frame.set(
    data,
    PAYLOAD_HEADER_BYTES,
  );
  return frame;
}

/**
 Builds one ACK frame carrying a cumulative byte count.

 @param receivedBytes - bytes received from the server so far

 @returns the frame bytes

 @example
 ```ts
 const frame = ackFrame(42);
 ```
 */
export function ackFrame(receivedBytes: number,): Uint8Array {
  /**
   The whole frame.
   */
  const frame = new Uint8Array(COUNT_HEADER_BYTES,);
  /**
   View that writes the big-endian fields.
   */
  const view = new DataView(frame.buffer,);
  view.setUint16(
    0,
    TAG_ACK,
  );
  view.setBigUint64(
    TAG_BYTES,
    BigInt(receivedBytes,),
  );
  return frame;
}

/**
 Builds the connect answer carrying a session id.

 @param sid - session id bytes

 @returns the frame bytes

 @example
 ```ts
 const frame = sidFrame(new TextEncoder().encode('session'));
 ```
 */
export function sidFrame(sid: Uint8Array,): Uint8Array {
  /**
   The whole frame.
   */
  const frame = new Uint8Array(PAYLOAD_HEADER_BYTES + sid.length,);
  /**
   View that writes the big-endian fields.
   */
  const view = new DataView(frame.buffer,);
  view.setUint16(
    0,
    TAG_CONNECT_SUCCESS_SID,
  );
  view.setUint32(
    TAG_BYTES,
    sid.length,
  );
  frame.set(
    sid,
    PAYLOAD_HEADER_BYTES,
  );
  return frame;
}

/**
 Builds the reconnect answer carrying the confirmed byte count.

 @param bytes - bytes the server confirmed receiving

 @returns the frame bytes

 @example
 ```ts
 const frame = reconnectAckFrame(12);
 ```
 */
export function reconnectAckFrame(bytes: number,): Uint8Array {
  /**
   The whole frame.
   */
  const frame = new Uint8Array(COUNT_HEADER_BYTES,);
  /**
   View that writes the big-endian fields.
   */
  const view = new DataView(frame.buffer,);
  view.setUint16(
    0,
    TAG_RECONNECT_SUCCESS_ACK,
  );
  view.setBigUint64(
    TAG_BYTES,
    BigInt(bytes,),
  );
  return frame;
}

/**
 Reads one server message.

 @param message - binary WebSocket message

 @returns the decoded frame

 @throws {@link IapTunnelProtocolError} when the tag is unknown or the message is short

 @example
 ```ts
 const frame = parseServerFrame(dataFrame(new Uint8Array([1])));
 ```
 */
export function parseServerFrame(message: Uint8Array,): ServerFrame {
  if (message.length < TAG_BYTES)
    throw new IapTunnelProtocolError(`server message of ${String(message.length,)} bytes has no tag`,);
  /**
   View over the message.
   */
  const view = new DataView(
    message.buffer,
    message.byteOffset,
    message.byteLength,
  );
  /**
   Frame tag.
   */
  const tag = view.getUint16(0,);
  if ((tag === TAG_CONNECT_SUCCESS_SID) || (tag === TAG_DATA)) {
    if (message.length < PAYLOAD_HEADER_BYTES)
      throw new IapTunnelProtocolError('frame is too short for its length',);
    /**
     Length of the payload.
     */
    const payloadLength = view.getUint32(TAG_BYTES,);
    if (message.length < (PAYLOAD_HEADER_BYTES + payloadLength))
      throw new IapTunnelProtocolError('frame is shorter than its payload',);
    /**
     The payload bytes.
     */
    const payload = message.slice(
      PAYLOAD_HEADER_BYTES,
      PAYLOAD_HEADER_BYTES + payloadLength,
    );
    return (tag === TAG_DATA)
      ? {
        data: payload,
        tag: 'data',
      }
      : {
        sid: payload,
        tag: 'sid',
      };
  }
  if ((tag === TAG_RECONNECT_SUCCESS_ACK) || (tag === TAG_ACK)) {
    if (message.length < COUNT_HEADER_BYTES)
      throw new IapTunnelProtocolError('frame is too short for its count',);
    /**
     The count the frame carries.
     */
    const bytes = Number(view.getBigUint64(TAG_BYTES,),);
    return (tag === TAG_ACK)
      ? {
        bytes,
        tag: 'ack',
      }
      : {
        bytes,
        tag: 'reconnect-ack',
      };
  }
  throw new IapTunnelProtocolError(`server message carries unknown frame tag 0x${tag.toString(HEXADECIMAL,)}`,);
}

//endregion Frames

//region URLs

/**
 Whether one byte is an RFC 3986 unreserved character.

 @param byte - byte value

 @returns whether it may stand alone in a query value
 */
function isUnreserved(byte: number,): boolean {
  /**
   Whether the byte is ASCII letter or digit or one of the punctuation bytes.
   */
  const alphanumeric = ((byte >= UPPER_A_BYTE) && (byte <= UPPER_Z_BYTE))
    || ((byte >= LOWER_A_BYTE) && (byte <= LOWER_Z_BYTE))
    || ((byte >= ZERO_BYTE) && (byte <= NINE_BYTE));
  return alphanumeric || UNRESERVED_PUNCTUATION.has(byte,);
}

/**
 Percent-encodes bytes for a query value, leaving RFC 3986 unreserved bytes.

 @param bytes - value bytes

 @returns the encoded text

 @example
 ```ts
 encodeQueryBytes(new TextEncoder().encode('a b')); // 'a%20b'
 ```
 */
function encodeQueryBytes(bytes: Uint8Array,): string {
  /**
   Pieces of the encoded value.
   */
  const pieces: string[] = [];
  for (const byte of bytes) {
    /**
     One encoded byte, hexadecimal when not unreserved.
     */
    const encoded = isUnreserved(byte,)
      ? String.fromCodePoint(byte,)
      : `%${byte.toString(HEXADECIMAL,)
        .toUpperCase()
        .padStart(
          ENCODED_BYTE_DIGITS,
          '0',
        )}`;
    pieces.push(encoded,);
  }
  return pieces.join('',);
}

/**
  Removes every trailing slash from a base URL.

  @param baseUrl - URL that may end in slashes

  @returns the URL without a trailing slash

  @example
  ```ts
  trimTrailingSlashes('wss://host/v4/'); // 'wss://host/v4'
  ```
 */
function trimTrailingSlashes(baseUrl: string,): string {
  /**
   The URL without its trailing slashes so far.
   */
  let base = baseUrl;
  while (base.endsWith('/',))
    base = base.slice(
      0,
      -1,
    );
  return base;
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
  readonly query: readonly (readonly [
    string,
    string
  ])[];
},): string {
  /**
   Trimmed base without a trailing slash.
   */
  const base = trimTrailingSlashes(baseUrl,);
  /**
   Query text.
   */
  const search = query.map(
    function pair([name, value,],) {
      return `${encodeURIComponent(name,)}=${value}`;
    },
  )
    .join('&',);
  return `${base}/${endpoint}?${search}`;
}

/**
 The connect URL for one instance port.

 @param instance - instance name

 @param interfaceName - network interface name

 @param port - instance port

 @param project - project id

 @param zone - zone name

 @param baseUrl - service base URL, omitted for Google's

 @returns the URL

 @example
 ```ts
 connectUrl({ instance: 'mvm-dev', port: 22, project: 'p', zone: 'z' });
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

 @param ackBytes - bytes received from the server

 @param sid - session id bytes

 @param zone - zone name

 @param baseUrl - service base URL, omitted for Google's

 @returns the URL

 @example
 ```ts
 reconnectUrl({ ackBytes: 0, sid: new TextEncoder().encode('s'), zone: 'z' });
 ```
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
