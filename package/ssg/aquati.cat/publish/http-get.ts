/**
 One GET request, answered as the bytes that crossed the wire.

 The publish check compares a response's decoded body against the manifest's
 digest, and one assertion separately proves the probe can tell a compressed
 response from a plain one. `fetch` cannot do the second: it sets its own
 `Accept-Encoding` and decodes the body, so the length it reports is the decoded
 one. So this module speaks HTTP over `node:http`/`node:https` and hands back the
 bytes as they arrived, with the `Content-Encoding` the edge chose.

 The request carries a deadline, because a check that waits forever cannot report
 which name is wrong: it is ended, not left hanging.

 @module
 */

import {
  request as httpRequest,
  type ClientRequest,
  type IncomingMessage,
} from 'node:http';
import { request as httpsRequest, } from 'node:https';

import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

//region Deadline and shapes

/**
 Deadline for one request, in milliseconds.

 Taken from the runbook's own reach check, which gives a release fetch
 `curl --location --max-time 20` on the server: an edge that has not answered a
 static file within that time has failed, and the check says so rather than
 waiting for the runner's six-hour limit.
 */
export const REMOTE_REQUEST_TIMEOUT_MS = 20_000;

/**
 `User-Agent` every request sends.

 The CloudFront distribution's web ACL answers 403 to a request that carries none
 (AWS managed rule group `AWSManagedRulesCommonRuleSet`, rule `NoUserAgent_HEADER`;
 measured 2026-12-04 on amazon.aquati.cat: `curl --user-agent ''` answered 403 and plain `curl` 200),
 and Node sends none of its own. A browser always sends one, so no visitor meets that answer.
 */
export const REQUEST_USER_AGENT = 'aquati.cat-publish-verify';

/**
 Header name's value when Node reports a name with no value, which it does not,
 so a reader still gets a defined value rather than an absent one.
 */
const NO_HEADER_VALUE = '';

/**
 One response: the status, the headers as the edge sent them, and the bytes that
 crossed the wire.
 */
export type HttpResponse = {
  readonly status: number;
  readonly headers: ReadonlyMap<string, string>;
  readonly body: Buffer;
};

/**
 A request that could not be made, or that its own deadline ended.
 */
export class HttpRequestError extends Error {
  /**
   Address the request was for.
   */
  readonly url: string;

  /**
   Build one request failure.

   @internal

   @param url - address the request was for, named in the message

   @param message - what went wrong, in the transport's own words where it spoke

   @param options - standard error options; `cause` chains the transport's error
   */
  constructor(
    url: string,
    message: string,
    options?: Readonly<ErrorOptions>,
  ) {
    super(
      `${url}: ${message}`,
      options,
    );
    this.name = 'HttpRequestError';
    this.url = url;
  }
}

//endregion Deadline and shapes

//region Headers

/**
 Fold Node's flat header list into one map, one entry per name.

 Node reports a name once per value it arrived with, so a name sent twice is
 joined: a reader that asked for one header must see everything the edge sent
 under it rather than the last of them.

 @internal

 @param rawHeaders - names and values alternating, as `IncomingMessage` holds them

 @returns header names in lowercase, mapped to their value

 @example
 ```ts
 headersFromRawHeaders(['Content-Type', 'text/html', 'Cache-Control', 'no-cache']);
 // Map { 'content-type' => 'text/html', 'cache-control' => 'no-cache' }
 ```
 */
export function headersFromRawHeaders(rawHeaders: readonly string[],): ReadonlyMap<string, string> {
  /**
   The map being filled, one entry per name the edge sent.
   */
  const headers = new Map<string, string>();
  for (const [position, name,] of rawHeaders.entries()) {
    // Every second word is a value, and it is folded into the name before it.
    if ((position % 2) === 1)
      continue;
    /**
     Value that arrived under this name, empty when the list ends on a name.
     */
    const value = rawHeaders[position + 1] ?? NO_HEADER_VALUE;
    /**
     Name in lowercase, because HTTP header names carry no case.
     */
    const headerName = name.toLowerCase();
    /**
     Value already recorded under this name, when the edge sent it twice.
     */
    const existing = headers.get(headerName,);
    headers.set(
      headerName,
      (existing === undefined) ? value : `${existing}, ${value}`,
    );
  }
  return headers;
}

//endregion Headers

//region The request

/**
 Read one address with a GET request, answering the raw response.

 @internal

 @param url - absolute address, `http:` or `https:`

 @param acceptEncoding - value for `Accept-Encoding`, left to the edge when absent

 @param timeoutMs - deadline for the whole exchange

 @returns the status, headers and transferred bytes

 @throws HttpRequestError when the request cannot be made or the deadline passes

 @example
 ```ts
 const response = await httpGet({
   url: 'https://aquati.cat/en/about',
   acceptEncoding: 'zstd',
 });
 response.headers.get('content-encoding'); // 'zstd'
 ```
 */
export function httpGet(
  {
    url,
    acceptEncoding,
    timeoutMs = REMOTE_REQUEST_TIMEOUT_MS,
  }: {
    readonly url: string;
    readonly acceptEncoding?: string;
    readonly timeoutMs?: number;
  },
): Promise<HttpResponse> {
  /**
   The address, whose protocol decides which transport sends the request.
   */
  const target = new URL(url,);
  /**
   The exchange, settled once by the first of its own outcomes.
   */
  const {
    promise,
    resolve: resolveResponse,
    reject: rejectResponse,
  } = Promise
    .withResolvers<HttpResponse>();
  /**
   Collects the body's chunks, which are only ever appended to.
   */
  const chunks: Buffer[] = [];
  /**
   Called once the response's headers are in, and again for every body chunk.

   @internal

   @param response - the response Node handed to the request, borrowed as it arrives
   */
  function onResponse(response: ForeignBorrowed<IncomingMessage>,): void {
    response.on(
      'data',
      function collectChunk(chunk: Buffer,) {
        chunks.push(chunk,);
      },
    );
    response.once(
      'end',
      function answerWhenComplete() {
        resolveResponse({
          status: response.statusCode ?? 0,
          headers: headersFromRawHeaders(response.rawHeaders,),
          body: Buffer.concat(chunks,),
        },);
      },
    );
    response.once(
      'error',
      function failOnBodyFailure(cause: unknown,) {
        rejectResponse(new HttpRequestError(
          url,
          'the body could not be read',
          { cause, },
        ),);
      },
    );
  }
  /**
   Method and headers both transports send: the user agent always, `Accept-Encoding` when asked for.
   */
  const requestOptions = {
    method: 'GET',
    headers: {
      'user-agent': REQUEST_USER_AGENT,
      ...(acceptEncoding === undefined ? {} : { 'accept-encoding': acceptEncoding, }),
    },
  };
  /**
   The request itself, whose error and whose deadline both end the exchange.
   */
  const request: ClientRequest = (target.protocol === 'https:')
    ? httpsRequest(
      target,
      requestOptions,
      onResponse,
    )
    : httpRequest(
      target,
      requestOptions,
      onResponse,
    );
  request.once(
    'error',
    function failOnTransportFailure(cause: unknown,) {
      rejectResponse(new HttpRequestError(
        url,
        'the request could not be made',
        { cause, },
      ),);
    },
  );
  request.setTimeout(
    timeoutMs,
    function endAtDeadline() {
      request.destroy(new HttpRequestError(
        url,
        `did not answer within ${String(timeoutMs,)} ms`,
      ),);
    },
  );
  request.end();
  return promise;
}

//endregion The request
