/**
 The cache-class assertions `publish:verify` makes: the revalidating class on
 HTML, the immutable class on one fingerprinted asset, the not-found page's own
 digest and status, the error class on the origin, and one compressed response.

 Each class is read from a response's `Cache-Control`, which is the header the
 three edges are configured to send and the one an operator reads with `curl`.

 @module
 */

import { sha256Buffer, } from '../src/build/fingerprint-naming.ts';
import {
  ERROR_RESPONSE_CACHE_CONTROL,
  IMMUTABLE_CACHE_CONTROL,
  REVALIDATE_CACHE_CONTROL,
  type SiteBuildFileEntry,
} from '../src/build/publish-manifest.ts';

import {
  getOutcome,
  IDENTITY_ENCODING,
  NOT_FOUND_STATUS,
  OK_STATUS,
  ROOT_ROUTE,
  routeUrl,
  ZSTD_ENCODING,
} from './verify-read.ts';
import { NOT_FOUND_PROBE_PATH, } from './verify-routes.ts';
import {
  verifyLine,
  type VerifyLine,
} from './verify-lines.ts';

//region Names

/**
 Value a line reports when a response named no cache class at all.
 */
const NO_CACHE_CLASS = 'nothing';

//endregion Names

//region One class each

/**
 The assertion about one base's HTML cache class.

 @internal

 @param base - base address, without a trailing slash

 @param route - route whose response is read

 @param timeoutMs - deadline for the exchange, the transport's own when absent

 @returns one line

 @example
 ```ts
 const line = await revalidatingLine({ base: 'https://aquati.cat', route: '/' });
 ```
 */
export async function revalidatingLine(
  {
    base,
    route,
    timeoutMs,
  }: {
    readonly base: string;
    readonly route: string;
    readonly timeoutMs?: number;
  },
): Promise<VerifyLine> {
  /**
   What that route answered on this base.
   */
  const outcome = await getOutcome({
    url: routeUrl({
      base,
      route,
    },),
    acceptEncoding: IDENTITY_ENCODING,
    ...(timeoutMs === undefined ? {} : { timeoutMs, }),
  },);
  if (outcome.kind === 'failure') {
    return verifyLine({
      ok: false,
      message: `${base}${route} could not be read: ${outcome.message}`,
    },);
  }
  /**
   The cache class that response carried, empty when it carried none.
   */
  const cacheControl = outcome.response
    .headers
    .get('cache-control',)
    ?? '';
  return verifyLine({
    ok: cacheControl === REVALIDATE_CACHE_CONTROL,
    message: `${base}${route} answers Cache-Control ${cacheControl === '' ? NO_CACHE_CLASS : cacheControl}, expected ${REVALIDATE_CACHE_CONTROL}`,
  },);
}

/**
 The assertion about one fingerprinted asset on one base: the immutable class and
 the file's own digest.

 @internal

 @param base - base address, without a trailing slash

 @param assetName - file name the root page names

 @param entry - that file's manifest entry

 @param timeoutMs - deadline for the exchange, the transport's own when absent

 @returns one line

 @example
 ```ts
 const line = await assetLine({ base, assetName: 'styles.ff45fb5dc8.css', entry });
 ```
 */
export async function assetLine(
  {
    base,
    assetName,
    entry,
    timeoutMs,
  }: {
    readonly base: string;
    readonly assetName: string;
    readonly entry: SiteBuildFileEntry;
    readonly timeoutMs?: number;
  },
): Promise<VerifyLine> {
  /**
   The asset's own address on this base.
   */
  const url = `${base}/${assetName}`;
  /**
   What that address answered.
   */
  const outcome = await getOutcome({
    url,
    acceptEncoding: IDENTITY_ENCODING,
    ...(timeoutMs === undefined ? {} : { timeoutMs, }),
  },);
  if (outcome.kind === 'failure') {
    return verifyLine({
      ok: false,
      message: `${url} could not be read: ${outcome.message}`,
    },);
  }
  /**
   The cache class that response carried, empty when it carried none.
   */
  const cacheControl = outcome.response
    .headers
    .get('cache-control',)
    ?? '';
  /**
   Digest of the bytes that arrived.
   */
  const digest = sha256Buffer(outcome.response
    .body,);
  return verifyLine({
    ok: (outcome.response
      .status
      === OK_STATUS)
      && (cacheControl === IMMUTABLE_CACHE_CONTROL)
      && (digest === entry.sha256),
    message: `${url} answers status ${String(outcome.response
      .status,)}, Cache-Control ${cacheControl === '' ? NO_CACHE_CLASS : cacheControl}, sha256 ${digest}, expected ${IMMUTABLE_CACHE_CONTROL} and sha256 ${entry.sha256}`,
  },);
}

/**
 The assertions about one base's not-found response, and, on the origin, the
 error response's own cache class.

 @internal

 @param base - base address, without a trailing slash

 @param entry - the not-found page's manifest entry

 @param assertsNoStore - whether this base is the origin, the only base whose
   error class is asserted

 @param timeoutMs - deadline for the exchange, the transport's own when absent

 @returns one line, and a second on the origin

 @example
 ```ts
 const lines = await notFoundLines({ base, entry, assertsNoStore: true });
 ```
 */
export async function notFoundLines(
  {
    base,
    entry,
    assertsNoStore,
    timeoutMs,
  }: {
    readonly base: string;
    readonly entry: SiteBuildFileEntry;
    readonly assertsNoStore: boolean;
    readonly timeoutMs?: number;
  },
): Promise<readonly VerifyLine[]> {
  /**
   The address of a path no build holds.
   */
  const url = routeUrl({
    base,
    route: NOT_FOUND_PROBE_PATH,
  },);
  /**
   What that address answered.
   */
  const outcome = await getOutcome({
    url,
    acceptEncoding: IDENTITY_ENCODING,
    ...(timeoutMs === undefined ? {} : { timeoutMs, }),
  },);
  if (outcome.kind === 'failure') {
    return [verifyLine({
      ok: false,
      message: `${url} could not be read: ${outcome.message}`,
    },),];
  }
  /**
   Digest of the body that arrived, which must be the not-found page.
   */
  const digest = sha256Buffer(outcome.response
    .body,);
  /**
   The status and the body's assertion, always reported.
   */
  const statusLine = verifyLine({
    ok: (outcome.response
      .status
      === NOT_FOUND_STATUS)
      && (digest === entry.sha256),
    message: `${url} answers status ${String(outcome.response
      .status,)} with sha256 ${digest}, expected ${String(NOT_FOUND_STATUS,)} with ${entry.sha256}`,
  },);
  if (!assertsNoStore)
    return [statusLine,];
  /**
   The cache class of that error response, empty when it carried none.
   */
  const cacheControl = outcome.response
    .headers
    .get('cache-control',)
    ?? '';
  return [
    statusLine,
    verifyLine({
      ok: cacheControl === ERROR_RESPONSE_CACHE_CONTROL,
      message: `${url} answers Cache-Control ${cacheControl === '' ? NO_CACHE_CLASS : cacheControl}, expected ${ERROR_RESPONSE_CACHE_CONTROL} on the origin`,
    },),
  ];
}

/**
 The assertion that the probe can tell a compressed response from a plain one,
 made on the origin's root page.

 @internal

 @param origin - the origin, without a trailing slash

 @param entry - the root index's manifest entry

 @param timeoutMs - deadline for the exchange, the transport's own when absent

 @returns one line

 @example
 ```ts
 const line = await compressedLine({ origin: 'https://aquati.cat', entry });
 ```
 */
export async function compressedLine(
  {
    origin,
    entry,
    timeoutMs,
  }: {
    readonly origin: string;
    readonly entry: SiteBuildFileEntry;
    readonly timeoutMs?: number;
  },
): Promise<VerifyLine> {
  /**
   The root page's own address on the origin.
   */
  const url = routeUrl({
    base: origin,
    route: ROOT_ROUTE,
  },);
  /**
   What that address answered when asked for zstd.
   */
  const outcome = await getOutcome({
    url,
    acceptEncoding: ZSTD_ENCODING,
    ...(timeoutMs === undefined ? {} : { timeoutMs, }),
  },);
  if (outcome.kind === 'failure') {
    return verifyLine({
      ok: false,
      message: `${url} could not be read: ${outcome.message}`,
    },);
  }
  /**
   The encoding the response named, empty when it named none.
   */
  const encoding = outcome.response
    .headers
    .get('content-encoding',)
    ?? '';
  /**
   The bytes that crossed the wire, which must be fewer than the file's own.
   */
  const transferred = outcome.response
    .body
    .byteLength;
  return verifyLine({
    ok: (encoding === ZSTD_ENCODING) && (transferred < entry.bytes),
    message: `${url} with Accept-Encoding: zstd answers Content-Encoding ${encoding === '' ? NO_CACHE_CLASS : encoding} in ${String(transferred,)} bytes, expected ${ZSTD_ENCODING} in fewer than ${String(entry.bytes,)}`,
  },);
}

//endregion One class each
