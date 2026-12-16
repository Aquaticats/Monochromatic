import { tagged, } from '@monochromatic-dev/logger-core/ts';

import {
  AsnDatabaseError,
  validateNetwork,
} from './asn-network.ts';

/**
 Minimal IPinfo Lite record shape consumed by ASN filtering.
 */
type IpinfoLiteRecord = {
  readonly asn: string;
  readonly network: string;
};

/**
 Unknown JSON object shape used before field guards run.
 */
type UnknownRecord = Record<PropertyKey, unknown>;

/**
 Sentinel returned when NDJSON line has no matching network.
 */
const NO_MATCHING_NETWORK = Symbol('IPinfo line has no matching network',);

/**
 Type of {@link NO_MATCHING_NETWORK}.
 */
type NoMatchingNetwork = typeof NO_MATCHING_NETWORK;

/**
 IPinfo Lite database download endpoint.
 */
const IPINFO_LITE_URL = 'https://ipinfo.io/data/ipinfo_lite.json.gz';

/**
 Module logger for streamed IPinfo access.
 */
const l = tagged({ tag: 'asn-fetch', },);

/**
 Checks whether unknown value supports property guards.
 
 @param value - Candidate JSON value.
 
 @returns Whether value is object-like.
 
 @example
 ```ts
 isRecord({ asn: 'AS64500' }); // true
 ```
 */
function isRecord(value: unknown,): value is UnknownRecord {
  return ((typeof value) === 'object')
    && (value !== null);
}

/**
 Checks whether unknown value carries consumed IPinfo fields.
 
 @param value - Candidate parsed record.
 
 @returns Whether value has ASN and network text.
 
 @example
 ```ts
 isIpinfoLiteRecord({ asn: 'AS64500', network: '192.0.2.0/24' }); // true
 ```
 */
function isIpinfoLiteRecord(value: unknown,): value is IpinfoLiteRecord {
  return isRecord(value,)
    && ((typeof value.asn) === 'string')
    && ((typeof value.network) === 'string');
}

/**
 Parses one IPinfo NDJSON line while wrapping JSON syntax errors as database errors.
 
 @param line - NDJSON line already known to mention the target ASN.
 
 @param targetAsn - ASN named in the syntax diagnostic.
 
 @returns Parsed JSON value before runtime shape validation.
 
 @throws {@link AsnDatabaseError} when the line is not valid JSON.
 
 @example
 ```ts
 parseJsonLine({
   line: '{"asn":"AS64500","network":"192.0.2.0/24"}',
   targetAsn: 'AS64500',
 });
 ```
 */
function parseJsonLine(
  {
    line,
    targetAsn,
  }: {
    readonly line: string;
    readonly targetAsn: string;
  },
): unknown {
  try {
    return JSON.parse(line,);
  }
  catch (error) {
    throw new AsnDatabaseError(
      `IPinfo Lite record for ${targetAsn} is not valid JSON.`,
      { cause: error, },
    );
  }
}

/**
 Parses one IPinfo NDJSON line when ASN matches.
 
 @param line - NDJSON line.
 
 @param targetAsn - Normalized ASN to retain.
 
 @returns Matching validated network or non-match sentinel.
 
 @example
 ```ts
 parseMatchingNetwork({
   line: '{"asn":"AS64500","network":"192.0.2.0/24"}',
   targetAsn: 'AS64500',
 });
 ```
 */
function parseMatchingNetwork(
  {
    line,
    targetAsn,
  }: {
    readonly line: string;
    readonly targetAsn: string;
  },
): string | NoMatchingNetwork {
  if (!line.includes(targetAsn,))
    return NO_MATCHING_NETWORK;
  /**
   Parsed NDJSON value before runtime shape validation.
   */
  const entry: unknown = parseJsonLine({
    line,
    targetAsn,
  },);
  if (!isIpinfoLiteRecord(entry,)) {
    if (isRecord(entry,) && (entry.asn === targetAsn)) {
      throw new AsnDatabaseError(
        `IPinfo Lite record for ${targetAsn} lacks network text.`,
      );
    }
    return NO_MATCHING_NETWORK;
  }
  if (entry.asn !== targetAsn)
    return NO_MATCHING_NETWORK;
  return validateNetwork({
    network: entry.network,
    targetAsn,
  },);
}

/**
 Creates authenticated IPinfo Lite database URL.
 
 @param token - IPinfo access token.
 
 @returns Database URL carrying encoded token parameter.
 
 @throws {@link AsnDatabaseError} when token is empty.
 
 @example
 ```ts
 databaseUrl('token-value');
 ```
 */
function databaseUrl(token: string,): URL {
  if (token === '')
    throw new AsnDatabaseError('IPINFO_TOKEN is required to refresh ASN network caches.',);
  /**
   URL object encoding query-component syntax.
   */
  const url = new URL(IPINFO_LITE_URL,);
  url
    .searchParams
    .set(
    'token',
    token,
    );
  return url;
}

/**
 Collects matching networks from complete decoded NDJSON lines.
 
 @param lines - Complete lines to inspect.
 
 @param targetAsn - Normalized ASN to retain.
 
 @param networks - Matching network accumulator.
 
 @example
 ```ts
 collectLines({ lines: [], targetAsn: 'AS64500', networks: [] });
 ```
 */
function collectLines(
  {
    lines,
    targetAsn,
    networks,
  }: {
    readonly lines: readonly string[];
    readonly targetAsn: string;
    readonly networks: string[];
  },
): void {
  for (const line of lines) {
    /**
     Network when line belongs to target ASN.
     */
    const network = parseMatchingNetwork({
      line,
      targetAsn,
    },);
    if (network !== NO_MATCHING_NETWORK)
      networks.push(network,);
  }
}

/**
 Bound on the whole IPinfo Lite download,
 in milliseconds.

 The archive is hundreds of megabytes across the tunnel;
 a working link finishes it in seconds,
 and a link that stopped moving is worth giving up on rather than waiting for.
 Ten minutes is a bound for a stalled transfer and not a target.
 */
const ASN_FETCH_DEADLINE_MILLISECONDS = 600_000;

/**
 Reads the next chunk of the database,
 and fails with the deadline named when it passed before one arrived.

 @param reader - Pull reader over the decompressed body.

 @param signal - Signal that fires when the deadline passes.

 @param deadline - Bound in milliseconds, for the message.

 @param targetAsn - ASN the request is for, for the message.

 @returns The next read result.

 @throws {@link AsnDatabaseError} when the deadline passed.
 */
async function readOrStop(
  {
    reader,
    signal,
    deadline,
    targetAsn,
  }: {
    readonly reader: ReadableStreamDefaultReader<Uint8Array<ArrayBuffer>>;
    readonly signal: AbortSignal;
    readonly deadline: number;
    readonly targetAsn: string;
  },
): Promise<ReadableStreamReadResult<Uint8Array<ArrayBuffer>>> {
  if (signal.aborted) {
    throw new AsnDatabaseError(
      `IPinfo Lite did not finish within ${String(deadline,)} ms for ${targetAsn}; the request was abandoned.`,
    );
  }
  try {
    return await reader.read();
  } catch (error: unknown) {
    if (signal.aborted) {
      throw new AsnDatabaseError(
        `IPinfo Lite did not finish within ${String(deadline,)} ms for ${targetAsn}; the request was abandoned.`,
        { cause: error, },
      );
    }
    throw error;
  }
}

/**
 Streams IPinfo Lite and collects networks assigned to one ASN.
 
 @param targetAsn - Normalized ASN to retain.
 
 @param token - IPinfo database token.
 
 @returns Matching network strings in database order.
 
 @throws {@link AsnDatabaseError} for rejected responses and absent bodies.
 
 @example
 ```ts
 await fetchAsnNetworks({ targetAsn: 'AS64500', token: 'token-value' });
 ```
 */
export async function fetchAsnNetworks(
  {
    targetAsn,
    token,
  }: {
    readonly targetAsn: string;
    readonly token: string;
  },
): Promise<readonly string[]> {
  /**
   Function-scoped logger for one streamed database request.
   */
  const fl = tagged({
    tag: fetchAsnNetworks.name,
    l,
  },);
  fl.debug(`requesting IPinfo Lite database for ${targetAsn}`,);
  /**
   Bound on the whole download,
   so a stalled connection ends the fetch instead of waiting for ever:
   the tunnel the database crosses may blackhole an address,
   and a caller waiting on the networks never returns.
   Ten minutes is a bound for a stalled transfer and not a target:
   the archive is hundreds of megabytes and a working link finishes it in seconds.
   */
  const deadline = ASN_FETCH_DEADLINE_MILLISECONDS;
  /**
   Signal that ends the request and the body reads when the bound passes.
   */
  const signal = AbortSignal.timeout(deadline,);
  /**
   HTTP response carrying gzip-encoded NDJSON.
   */
  const response = await fetch(
    databaseUrl(token,),
    { signal, },
  );
  if (!response.ok) {
    throw new AsnDatabaseError(
      `IPinfo Lite database request failed with HTTP ${String(response.status,)}.`,
    );
  }
  /**
   Nullable response body checked before decompression.
   */
  const { body, } = response;
  if (body === null)
    throw new AsnDatabaseError('IPinfo Lite database response did not include a body.',);
  /**
   Pull reader over decompressed NDJSON bytes.
   */
  const reader = body
    .pipeThrough(new DecompressionStream('gzip',),)
    .getReader();
  /**
   Decoder retained between chunks so split codepoints remain intact.
   */
  const decoder = new TextDecoder();
  /**
   Matching network accumulator.
   */
  const networks: string[] = [];
  /**
   Partial trailing line carried between chunks.
   */
  const textState = { leftover: '', };
  /**
   Current sequential stream result.
   */
  const readState = { current: await reader.read(), };
  while (!(readState.current
    .done)) {
    /**
     Complete decoded text available for splitting.
     */
    const chunk = textState.leftover + decoder.decode(
      readState.current
        .value,
      { stream: true, },
    );
    /**
     Complete lines plus trailing partial line.
     */
    const lines = chunk.split('\n',);
    textState.leftover = lines.pop() ?? '';
    collectLines({
      lines,
      targetAsn,
      networks,
    },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- ReadableStream readers are sequential pull sources.
    readState.current = await readOrStop({
      reader,
      signal,
      deadline,
      targetAsn,
    },);
  }
  /**
   Final decoder flush and unterminated trailing line.
   */
  const finalLine = textState.leftover + decoder.decode();
  if (finalLine !== '') {
    collectLines({
      lines: [finalLine,],
      targetAsn,
      networks,
    },);
  }
  fl.debug(`IPinfo Lite returned ${String(networks.length,)} network(s) for ${targetAsn}`,);
  return networks;
}
