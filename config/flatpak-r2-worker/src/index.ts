/**
 Cloudflare Worker serving the desktop music player's Flatpak repository from
 the `music-player-flatpak` R2 bucket.

 Routes:
 - `GET` and `HEAD` on `/<path>`: stream a stored repository file anonymously
   with the cache policy for its kind.
 - `PUT` on `/<path>`: store a file; needs the `FLATPAK_WRITE_TOKEN` secret as
   the HTTP Basic password, compared in constant time.

 @module
 */

import {
  type BasicCredentialResult,
  describeMissingCredential,
  parseBasicCredential,
  sharedSecretDecision,
} from '@monochromatic-dev/config-r2-bucket-worker-support/ts';
import {
  type Logger,
  tagged,
} from '@monochromatic-dev/logger-core/ts';

import type { WorkerEnv, } from './env.ts';
import {
  cacheControlForPath,
  isRepositoryPath,
  mediaTypeForPath,
} from './repository-path.ts';

export {
  cacheControlForPath,
  IMMUTABLE_CACHE_CONTROL,
  isRepositoryPath,
  mediaTypeForPath,
  NO_CACHE_CONTROL,
  NO_STORE_CACHE_CONTROL,
} from './repository-path.ts';
export type { ExecutionContextLike, } from '@monochromatic-dev/config-r2-bucket-worker-support/ts';
export type { WorkerEnv, } from './env.ts';

//region Status codes

/**
 HTTP status for an absent file or unmatched path.
 */
export const NOT_FOUND = 404;

/**
 HTTP status for a write without the write secret.
 */
export const UNAUTHORIZED = 401;

/**
 HTTP status for a write whose body is missing.
 */
export const BAD_REQUEST = 400;

/**
 HTTP status for a method the route does not support.
 */
export const METHOD_NOT_ALLOWED = 405;

//endregion Status codes

//region Write authorization

/**
 Parameters for {@link writeSecretAuthorized}.
 */
export type WriteSecretAuthorizedParams = {
  /**
   Inbound request whose `Authorization` header is inspected.
   */
  readonly request: Request;
  /**
   Configured upload secret; absent or blank refuses every write.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-nullish-union -- an unset Worker secret arrives as undefined, and this function's answer is what tells the two states apart
  readonly secret: string | undefined;
  /**
   Logger for the decision.
   */
  readonly l: Logger;
};

/**
 Whether a request carries the Worker's write secret as its HTTP Basic password.

 An absent, wrong or blank secret and an unconfigured secret all answer
 `false`; the log line names which check refused and never carries a password
 or the secret.

 @param request - inbound request whose `Authorization` header is inspected

 @param secret - configured upload secret

 @param l - logger for the decision

 @returns `true` when the caller may write files

 @example
 ```ts
 await writeSecretAuthorized({ request, secret: env.FLATPAK_WRITE_TOKEN, l });
 ```
 */
export function writeSecretAuthorized({
  request,
  secret,
  l,
}: WriteSecretAuthorizedParams,): boolean {
  /**
   Logger tagged with this function's name.
   */
  const wl = tagged({
    tag: writeSecretAuthorized.name,
    l,
  },);
  /**
   The request's Basic credential, or why it carried none.
   */
  const credential: BasicCredentialResult = parseBasicCredential({
    header: request.headers
      .get('Authorization',),
  },);
  if (credential.kind !== 'credential') {
    wl.warn(`refusing the write: ${describeMissingCredential({ kind: credential.kind, },)}`,);
    return false;
  }
  /**
   How the presented password stands against the shared write secret.
   */
  const decision = sharedSecretDecision({
    password: credential.password,
    secret,
  },);
  if (decision === 'match') {
    wl.info('the write secret was accepted',);
    return true;
  }
  if (decision === 'blank') {
    wl.warn('FLATPAK_WRITE_TOKEN is blank; refusing the write',);
    return false;
  }
  if (decision === 'absent') {
    wl.warn('FLATPAK_WRITE_TOKEN is not set; refusing the write',);
    return false;
  }
  wl.warn('the presented password is not the write secret; refusing the write',);
  return false;
}

//endregion Write authorization

//region Request path

/**
 Decode a request pathname into a bucket key, or empty text when the path is
 not valid percent-encoding.

 @param pathname - request URL pathname with its leading slash

 @param l - logger for a decoding failure

 @returns decoded bucket key, or empty text

 @example
 ```ts
 repositoryPathOf({ pathname: '/repo/summary.idx', l });
 ```
 */
function repositoryPathOf({
  pathname,
  l,
}: {
  readonly pathname: string;
  readonly l: Logger;
},): string {
  /**
   Request pathname without its leading slash.
   */
  const withoutSlash = pathname.startsWith('/',) ? pathname.slice(1,) : pathname;
  try {
    return decodeURIComponent(withoutSlash,);
  }
  catch (error) {
    l.info(`path ${pathname} did not decode: ${String(error,)}`,);
    return '';
  }
}

//endregion Request path

//region File routes

/**
 Parameters for {@link serveFile}.
 */
export type ServeFileParams = {
  /**
   Repository path used as the bucket key.
   */
  readonly path: string;
  /**
   Worker env exposing the bucket.
   */
  readonly env: WorkerEnv;
  /**
   `true` for GET, `false` for HEAD.
   */
  readonly includeBody: boolean;
  /**
   Logger for the serve decision.
   */
  readonly l: Logger;
};

/**
 Headers shared by GET and HEAD answers for one file.

 @param path - repository path

 @param size - byte length of the file

 @returns content type, content length and cache policy

 @example
 ```ts
 fileHeaders({ path: 'repo/summary.idx', size: 1713 });
 ```
 */
function fileHeaders({
  path,
  size,
}: {
  readonly path: string;
  readonly size: number;
},): Headers {
  return new Headers({
    'Content-Type': mediaTypeForPath(path,),
    'Content-Length': String(size,),
    'Cache-Control': cacheControlForPath(path,),
  },);
}

/**
 Stream one stored file back, answer HEAD with its headers alone, or 404 when
 the bucket does not hold it.

 @param path - repository path used as the bucket key

 @param env - Worker env exposing the bucket

 @param includeBody - `true` for GET, `false` for HEAD

 @param l - logger for the serve decision

 @returns 200 with body (GET), 200 without body (HEAD), or 404

 @example
 ```ts
 serveFile({ path: 'repo/summary.idx', env, includeBody: true, l });
 ```
 */
export async function serveFile({
  path,
  env,
  includeBody,
  l,
}: ServeFileParams,): Promise<Response> {
  /**
   Logger tagged with this function's name.
   */
  const sl = tagged({
    tag: serveFile.name,
    l,
  },);
  if (!includeBody) {
    /**
     HEAD needs only the size, so it never reads the body.
     */
    const head = await env.BUCKET
      .head(path,);
    if (head === null) {
      sl.info(`${path} absent on HEAD`,);
      return new Response(
        'Not found',
        { status: NOT_FOUND, },
      );
    }
    sl.debug(`${path} HEAD, ${head.size} bytes`,);
    return new Response(
      null,
      {
        status: 200,
        headers: fileHeaders({
          path,
          size: head.size,
        },),
      },
    );
  }
  /**
   Stored object with its body stream, or `null` when absent.
   */
  const object = await env.BUCKET
    .get(path,);
  if (object === null) {
    sl.info(`${path} absent on GET`,);
    return new Response(
      'Not found',
      { status: NOT_FOUND, },
    );
  }
  sl.debug(`${path} GET, ${object.size} bytes`,);
  return new Response(
    object.body,
    {
      status: 200,
      headers: fileHeaders({
        path,
        size: object.size,
      },),
    },
  );
}

/**
 Parameters for {@link storeFile}.
 */
export type StoreFileParams = {
  /**
   Repository path used as the bucket key.
   */
  readonly path: string;
  /**
   Upload PUT whose body is the file bytes.
   */
  readonly request: Request;
  /**
   Worker env exposing the bucket and the write secret.
   */
  readonly env: WorkerEnv;
  /**
   Logger for the store decision.
   */
  readonly l: Logger;
};

/**
 Store the request body under its path after checking the write secret.

 @param path - repository path used as the bucket key

 @param request - upload PUT whose body is the file bytes

 @param env - Worker env exposing the bucket and the write secret

 @param l - logger for the store decision

 @returns empty 200 on success, 401 when unauthorized, or 400 when the PUT
   carries no body

 @example
 ```ts
 await storeFile({ path: 'repo/objects/ab/cdef.filez', request, env, l });
 ```
 */
export async function storeFile({
  path,
  request,
  env,
  l,
}: StoreFileParams,): Promise<Response> {
  /**
   Logger tagged with this function's name.
   */
  const sl = tagged({
    tag: storeFile.name,
    l,
  },);
  if (!writeSecretAuthorized({
    request,
    secret: env.FLATPAK_WRITE_TOKEN,
    l: sl,
  },)) {
    return new Response(
      'Unauthorized',
      { status: UNAUTHORIZED, },
    );
  }
  /**
   Upload body; a PUT without one has nothing to store.
   */
  const { body, } = request;
  if (body === null) {
    sl.warn(`PUT for ${path} carried no body`,);
    return new Response(
      'Missing body',
      { status: BAD_REQUEST, },
    );
  }
  try {
    await env.BUCKET
      .put(
      path,
      body,
      );
  }
  catch (error) {
    sl.error(`PUT for ${path} failed: ${String(error,)}`,);
    throw error;
  }
  sl.info(`stored ${path}`,);
  return new Response(
    null,
    { status: 200, },
  );
}

//endregion File routes

//region Request routing

/**
 Parameters for {@link handleRequest}.
 */
export type HandleRequestParams = {
  /**
   Inbound HTTP request from a Flatpak client or the release step.
   */
  readonly request: Request;
  /**
   Worker env exposing the bucket and the write secret.
   */
  readonly env: WorkerEnv;
  /**
   Logger for the routing decision.
   */
  readonly l: Logger;
};

/**
 Route one request to the serve or store handler.

 @param request - inbound HTTP request

 @param env - Worker env exposing the bucket and the write secret

 @param l - logger for the routing decision

 @returns response for the matched route; 404 for an invalid path; 405 for a
   method the route does not support

 @example
 ```ts
 handleRequest({ request, env, l });
 ```
 */
export async function handleRequest({
  request,
  env,
  l: parentLogger,
}: HandleRequestParams,): Promise<Response> {
  /**
   Logger tagged with this function's name.
   */
  const hl = tagged({
    tag: handleRequest.name,
    l: parentLogger,
  },);
  /**
   Parsed request URL.
   */
  const url = new URL(request.url,);
  hl.debug(`${request.method} ${url.pathname}`,);
  /**
   The pathname without its leading slash, decoded once, which is also the
   bucket key, or empty text when it does not decode.
   */
  const path = repositoryPathOf({
    pathname: url.pathname,
    l: hl,
  },);
  if (path === '') {
    hl.info(`undecodable path for ${request.method} ${url.pathname}`,);
    return new Response(
      'Not found',
      { status: NOT_FOUND, },
    );
  }
  if (!isRepositoryPath(path,)) {
    hl.info(`no repository file for ${request.method} ${url.pathname}`,);
    return new Response(
      'Not found',
      { status: NOT_FOUND, },
    );
  }
  if (request.method === 'GET') {
    return await serveFile({
      path,
      env,
      includeBody: true,
      l: hl,
    },);
  }
  if (request.method === 'HEAD') {
    return await serveFile({
      path,
      env,
      includeBody: false,
      l: hl,
    },);
  }
  if (request.method === 'PUT') {
    return await storeFile({
      path,
      request,
      env,
      l: hl,
    },);
  }
  hl.info(`${request.method} not allowed on ${url.pathname}`,);
  return new Response(
    'Method not allowed',
    {
      status: METHOD_NOT_ALLOWED,
      headers: { Allow: 'GET, HEAD, PUT', },
    },
  );
}

//endregion Request routing
