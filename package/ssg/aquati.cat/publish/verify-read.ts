/**
 Reading a base's own answers: the constants every assertion shares, one request
 that turns its failure into a message, and one base's build manifest.

 Kept apart from the assertions so the two can be read on their own: this module
 knows how to ask, and the modules beside it know what the answer must be.

 @module
 */

import { SITE_BUILD_MANIFEST_FILE, } from '../src/build/site-build-walk.ts';
import { parseSiteBuildManifest, } from '../src/build/site-build-manifest-read.ts';
import type { SiteBuildManifest, } from '../src/build/publish-manifest.ts';

import {
  httpGet,
  type HttpResponse,
} from './http-get.ts';

//region Names

/**
 Trailing slash a base address may be written with, dropped so every appended
 path is exact.
 */
const TRAILING_SLASH = '/';

/**
 Encoding every content request asks for, so the body is the file's own bytes.
 */
export const IDENTITY_ENCODING = 'identity';

/**
 Encoding one request asks for, which proves the probe can tell compressed from
 plain.
 */
export const ZSTD_ENCODING = 'zstd';

/**
 Status a served page and a served asset answer with.
 */
export const OK_STATUS = 200;

/**
 Status the not-found page answers with.
 */
export const NOT_FOUND_STATUS = 404;

/**
 The not-found page every base must serve for a missing path.
 */
export const NOT_FOUND_KEY = '404.html';

/**
 Key of the root index, whose own entry a compressed response is compared with.
 */
export const ROOT_INDEX_KEY = 'index.html';

/**
 Route whose markup names the fingerprinted asset the check follows.
 */
export const ROOT_ROUTE = '/';

/**
 What one request answered: the response, or the reason there is none.
 */
export type GetOutcome =
  | {
    readonly kind: 'response';
    readonly response: HttpResponse
  }
    | {
      readonly kind: 'failure';
      readonly message: string
    };

/**
 One base's build manifest, or the reason it could not be read.
 */
export type BaseManifest =
  | {
    readonly kind: 'manifest';
    readonly manifest: SiteBuildManifest
  }
    | {
      readonly kind: 'failure';
      readonly message: string
    };

//endregion Names

//region Reading

/**
 Drop the trailing slashes a base address may be written with.

 @internal

 @param base - base address as the command line gave it

 @returns the same address without trailing slashes

 @example
 ```ts
 withoutTrailingSlash('https://aquati.cat/'); // 'https://aquati.cat'
 ```
 */
export function withoutTrailingSlash(base: string,): string {
  if (!base.endsWith(TRAILING_SLASH,))
    return base;
  return withoutTrailingSlash(base.slice(
    0,
    -TRAILING_SLASH.length,
  ),);
}

/**
 The address one route answers on one base.

 @internal

 @param base - base address, without a trailing slash

 @param route - the route, starting with a slash

 @returns the absolute address

 @example
 ```ts
 routeUrl({ base: 'https://aquati.cat', route: '/en/about' }); // 'https://aquati.cat/en/about'
 ```
 */
export function routeUrl(
  {
    base,
    route,
  }: {
    readonly base: string;
    readonly route: string;
  },
): string {
  return `${base}${route}`;
}

/**
 Read one address, turning a transport failure into a message a line can carry.

 @internal

 @param url - address to read

 @param acceptEncoding - value for `Accept-Encoding`; none when absent

 @param timeoutMs - deadline for the exchange, the transport's own when absent

 @returns the response, or why there is none
 */
export async function getOutcome(
  {
    url,
    acceptEncoding,
    timeoutMs,
  }: {
    readonly url: string;
    readonly acceptEncoding?: string;
    readonly timeoutMs?: number;
  },
): Promise<GetOutcome> {
  try {
    return {
      kind: 'response',
      response: await httpGet({
        url,
        ...(acceptEncoding === undefined ? {} : { acceptEncoding, }),
        ...(timeoutMs === undefined ? {} : { timeoutMs, }),
      },),
    };
  }
  catch (error) {
    return {
      kind: 'failure',
      message: String(error,),
    };
  }
}

/**
 Read one base's build manifest.

 @internal

 @param base - base address, without a trailing slash

 @param timeoutMs - deadline for the exchange, the transport's own when absent

 @returns the manifest, or why there is none
 */
export async function readBaseManifest(
  {
    base,
    timeoutMs,
  }: {
    readonly base: string;
    readonly timeoutMs?: number;
  },
): Promise<BaseManifest> {
  /**
   The manifest's own address on that base.
   */
  const url = `${base}/${SITE_BUILD_MANIFEST_FILE}`;
  /**
   What the request answered.
   */
  const outcome = await getOutcome({
    url,
    ...(timeoutMs === undefined ? {} : { timeoutMs, }),
  },);
  if (outcome.kind === 'failure') {
    return {
      kind: 'failure',
      message: `${url} could not be read: ${outcome.message}`,
    };
  }
  if (outcome.response
    .status
    !== OK_STATUS) {
    return {
      kind: 'failure',
      message: `${url} answered ${String(outcome.response
        .status,)}`,
    };
  }
  try {
    return {
      kind: 'manifest',
      manifest: parseSiteBuildManifest({
        text: outcome.response
          .body
          .toString('utf8',),
        source: url,
      },),
    };
  }
  catch (error) {
    return {
      kind: 'failure',
      message: String(error,),
    };
  }
}

//endregion Reading
