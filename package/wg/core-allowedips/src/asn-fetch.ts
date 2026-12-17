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
 Matching record returned by ASN filtering.
 */
type MatchingNetwork = {
  readonly asn: string;
  readonly network: string;
};

/**
 Checks whether one NDJSON line mentions any requested ASN in a single linear scan.
 
 @param line - NDJSON line to inspect.
 
 @param targetAsns - Normalized ASNs to look for.
 
 @returns Whether any requested ASN text appears in the line.
 */
function lineMentionsTarget(
  {
    line,
    targetAsns,
  }: {
    readonly line: string;
    readonly targetAsns: ReadonlySet<string>;
  },
): boolean {
  for (let index = 0; index < line.length; index += 1) {
    if ((line[index] !== 'A') || (line[index + 1] !== 'S'))
      continue;
    /**
     End index of the decimal digits following this AS prefix.
     */
    let end = index + 2;
    while (end < line.length) {
      /**
       Character at the current end position, absent when the scan reached the end.
       */
      const character = line[end];
      if ((character === undefined) || (character < '0')
        || (character > '9'))
        break;
      end += 1;
    }
    if ((end > (index + 2)) && targetAsns.has(line.slice(
      index,
      end,
    ),))
      return true;
  }
  return false;
}

/**
 Parses one IPinfo NDJSON line when its ASN is one of the requested targets.
 
 @param line - NDJSON line.
 
 @param targetAsns - Normalized ASNs to retain.
 
 @param targetLabel - Target ASNs as named in diagnostics.
 
 @returns Matching validated record or non-match sentinel.
 
 @example
 ```ts
 parseMatchingNetwork({
   line: '{"asn":"AS64500","network":"192.0.2.0/24"}',
   targetAsns: new Set(['AS64500']),
   targetLabel: 'AS64500',
 });
 ```
 */
function parseMatchingNetwork(
  {
    line,
    targetAsns,
    targetLabel,
  }: {
    readonly line: string;
    readonly targetAsns: ReadonlySet<string>;
    readonly targetLabel: string;
  },
): MatchingNetwork | NoMatchingNetwork {
  if (!lineMentionsTarget({
    line,
    targetAsns,
  },))
    return NO_MATCHING_NETWORK;
  /**
   Parsed NDJSON value before runtime shape validation.
   */
  const entry: unknown = parseJsonLine({
    line,
    targetAsn: targetLabel,
  },);
  if (!isIpinfoLiteRecord(entry,)) {
    if (isRecord(entry,)
      && ((typeof entry.asn) === 'string')
      && targetAsns.has(entry.asn,)) {
      throw new AsnDatabaseError(
        `IPinfo Lite record for ${entry.asn} lacks network text.`,
      );
    }
    return NO_MATCHING_NETWORK;
  }
  if (!targetAsns.has(entry.asn,))
    return NO_MATCHING_NETWORK;
  return {
    asn: entry.asn,
    network: validateNetwork({
      network: entry.network,
      targetAsn: entry.asn,
    },),
  };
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
 
 @param targetAsns - Normalized ASNs to retain.
 
 @param targetLabel - Target ASNs as named in diagnostics.
 
 @param networksByAsn - Matching networks accumulated per requested ASN.
 
 @example
 ```ts
 collectLines({
   lines: [],
   targetAsns: new Set(['AS64500']),
   targetLabel: 'AS64500',
   networksByAsn: new Map([['AS64500', []]]),
 });
 ```
 */
function collectLines(
  {
    lines,
    targetAsns,
    targetLabel,
    networksByAsn,
  }: {
    readonly lines: readonly string[];
    readonly targetAsns: ReadonlySet<string>;
    readonly targetLabel: string;
    readonly networksByAsn: ReadonlyMap<string, string[]>;
  },
): void {
  for (const line of lines) {
    /**
     Matching record when the line belongs to a requested ASN.
     */
    const match = parseMatchingNetwork({
      line,
      targetAsns,
      targetLabel,
    },);
    if (match === NO_MATCHING_NETWORK)
      continue;
    /**
     Networks accumulator for the matching record's ASN.
     */
    const networks = networksByAsn.get(match.asn,);
    if (networks === undefined) {
      throw new AsnDatabaseError(
        `IPinfo Lite record for ${match.asn} is not a requested ASN.`,
      );
    }
    networks.push(match.network,);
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
 Streams IPinfo Lite once and collects networks assigned to every target ASN.
 
 @param targetAsns - Normalized ASNs to retain.
 
 @param token - IPinfo database token.
 
 @returns Matching network strings in database order keyed by requested ASN.
 
 @throws {@link AsnDatabaseError} for rejected responses and absent bodies.
 
 @example
 ```ts
 await fetchAsnNetworksForAsns({
   targetAsns: ['AS64500', 'AS64501'],
   token: 'token-value',
 });
 ```
 */
export async function fetchAsnNetworksForAsns(
  {
    targetAsns,
    token,
  }: {
    readonly targetAsns: readonly string[];
    readonly token: string;
  },
): Promise<ReadonlyMap<string, readonly string[]>> {
  /**
   Function-scoped logger for one streamed database request.
   */
  const fl = tagged({
    tag: fetchAsnNetworksForAsns.name,
    l,
  },);
  /**
   Target ASNs as one label in diagnostics.
   */
  const targetLabel = targetAsns.join(', ',);
  /**
   Set form of target ASNs used for fast line matching and record checks.
   */
  const targetSet = new Set(targetAsns,);
  /**
   Matching networks accumulated per requested ASN.
   */
  const networksByAsn = new Map<string, string[]>();
  for (const asn of targetAsns)
    networksByAsn.set(
      asn,
      [],
    );
  fl.debug(`requesting IPinfo Lite database for ${targetLabel}`,);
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
      targetAsns: targetSet,
      targetLabel,
      networksByAsn,
    },);
    // oxlint-disable-next-line eslint/no-await-in-loop -- ReadableStream readers are sequential pull sources.
    readState.current = await readOrStop({
      reader,
      signal,
      deadline,
      targetAsn: targetLabel,
    },);
  }
  /**
   Final decoder flush and unterminated trailing line.
   */
  const finalLine = textState.leftover + decoder.decode();
  if (finalLine !== '') {
    collectLines({
      lines: [finalLine,],
      targetAsns: targetSet,
      targetLabel,
      networksByAsn,
    },);
  }
  /**
   Network count over every requested ASN, named in the debug line.
   */
  const totalNetworks = (function countNetworks(): number {
    /**
     Accumulated network count over every requested ASN.
     */
    let count = 0;
    for (const networks of networksByAsn.values())
      count += networks.length;
    return count;
  })();
  fl.debug(`IPinfo Lite returned ${String(totalNetworks,)} network(s) for ${targetLabel}`,);
  return networksByAsn;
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
   Networks keyed by the one requested ASN, from the shared stream implementation.
   */
  const networksByAsn = await fetchAsnNetworksForAsns({
    targetAsns: [targetAsn,],
    token,
  },);
  return networksByAsn.get(targetAsn,) ?? [];
}
