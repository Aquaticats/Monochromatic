/**
 Keeps a timed page inside the place it may load from: its built files for a file page, or its loopback origin for a
 served page. Every other request (short of the inline `data:` and `blob:` URLs a self-contained page may carry) is
 blocked, recorded and later fails the test.

 @module
 */

import type {
  BrowserContext,
  Page,
} from '@playwright/test';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import { sep, } from 'node:path';
import { fileURLToPath, } from 'node:url';

import {
  answerServedRequest,
  NO_SERVED_FOLDER,
  servedFromFolderFor,
  type RequestPrefixServedFromFolder,
} from './serve-page-requests-from-folders.ts';

//region Constants

/**
 URL protocols whose resources are already inside the page or the browser and never reach the network.
 */
const IN_PAGE_PROTOCOLS: ReadonlySet<string> = new Set([
  'about:',
  'blob:',
  'data:',
],);

/**
 Logger for a file URL this system cannot decode.
 */
const loggerForPageSpeed = tagged({ tag: 'block-requests-outside-a-built-page', },);

//endregion Constants

//region Errors

/**
 Thrown when the page under test requested anything outside its built files or loopback origin, or the control
 requested anything at all.
 */
export class PageRequestedOutsideBuiltFilesError extends Error {
  /**
   Builds the error naming what was timed and every request made elsewhere.

   @param what - what was timed, in the words the comparison uses

   @param urls - every URL requested outside the allowed folders and origins
   */
  constructor({
    what,
    urls,
  }: {
    readonly what: string;
    readonly urls: readonly string[];
  },) {
    super(`${what} requested something outside its built files or loopback server: ${urls.join(', ',)}`,);
    this.name = 'PageRequestedOutsideBuiltFilesError';
  }
}

//endregion Errors

//region Requests

/**
 Sentinel a file URL carries back when this system cannot decode its path.
 */
const FILE_URL_NOT_DECODABLE: unique symbol = Symbol('file URL could not be decoded',);

/**
 Turns a file URL into its path on disk, logging a URL this system cannot decode.

 @param url - file URL to decode

 @returns path on disk, or the sentinel when the URL cannot be decoded
 */
function filePathOf(url: URL,): string | typeof FILE_URL_NOT_DECODABLE {
  try {
    return fileURLToPath(url,);
  }
  catch (error) {
    loggerForPageSpeed.debug(`file URL ${url.href} could not be decoded: ${String(error,)}`,);
    return FILE_URL_NOT_DECODABLE;
  }
}

/**
 Whether a URL reads an allowed built folder, an allowed loopback origin, an inline URL, an empty document or a file a
 served folder answers rather than the network.

 @param url - URL a page requested

 @param allowedFolders - folders whose built files the page may read

 @param allowedOrigins - origins of servers the page may request

 @param servedFolders - remote URL prefixes whose requests a local folder answers

 @returns true when the request stays inside the allowed files and servers or a served folder

 @example
 ```ts
 isInsideAllowedPlace({
   url: 'http://127.0.0.1:4123/dist/client/inbox.js',
   allowedFolders: [],
   allowedOrigins: ['http://127.0.0.1:4123'],
   servedFolders: [],
 },);
 ```
 */
function isInsideAllowedPlace({
  url,
  allowedFolders,
  allowedOrigins,
  servedFolders,
}: {
  readonly url: string;
  readonly allowedFolders: readonly string[];
  readonly allowedOrigins: readonly string[];
  readonly servedFolders: readonly RequestPrefixServedFromFolder[];
},): boolean {
  if (servedFromFolderFor({
    url,
    servedFolders,
  },) !== NO_SERVED_FOLDER) return true;
  if (!URL.canParse(url,)) return false;
  /**
   Parsed URL, known to be valid after {@link URL.canParse}.
   */
  const parsed = new URL(url,);
  if (IN_PAGE_PROTOCOLS.has(parsed.protocol,)) return true;
  if (allowedOrigins.includes(parsed.origin,)) return true;
  if (parsed.protocol !== 'file:') return false;
  /**
   Path on disk the file URL names.
   */
  const path = filePathOf(parsed,);
  if (path === FILE_URL_NOT_DECODABLE) return false;
  return allowedFolders.some(function holds(folder,): boolean {
    return (path === folder) || path.startsWith(`${folder}${sep}`);
  },);
}

/**
 Watches one browser context and page: blocks every request outside the allowed files and origins, records it, and
 keeps a file page off the network; a served page stays online for its loopback origin, which the same route allows
 and every other request is still aborted by.

 @param context - context every page of one turn is opened in

 @param page - page whose WebSocket requests are watched too

 @param allowedFolders - folders whose built files the turn may read

 @param allowedOrigins - origins of servers the turn may request

 @param urlsRequestedElsewhere - list every blocked URL is added to

 @param servedFolders - remote URL prefixes whose requests a local folder answers instead of the network

 @throws when the context cannot be set offline or have its requests intercepted

 @example
 ```ts
 await blockRequestsOutsideABuiltPage({
   context,
   page,
   allowedFolders,
   allowedOrigins,
   urlsRequestedElsewhere,
   servedFolders,
 });
 ```
 */
export async function blockRequestsOutsideABuiltPage({
  context,
  page,
  allowedFolders,
  allowedOrigins = [],
  urlsRequestedElsewhere,
  servedFolders,
}: {
  readonly context: BrowserContext;
  readonly page: Page;
  readonly allowedFolders: readonly string[];
  readonly allowedOrigins?: readonly string[];
  readonly urlsRequestedElsewhere: string[];
  readonly servedFolders: readonly RequestPrefixServedFromFolder[];
},): Promise<void> {
  /**
   Records a request that goes anywhere the turn does not allow.

   @param url - requested URL

   @example
   ```ts
   recordRequest('https://example.com/a.js',);
   ```
   */
  function recordRequest(url: string,): void {
    if (!isInsideAllowedPlace({
      url,
      allowedFolders,
      allowedOrigins,
      servedFolders,
    },)) urlsRequestedElsewhere.push(url,);
  }
  context.on(
    'request',
    function collectRequest(request,): void {
      recordRequest(request.url(),);
    },
  );
  page.on(
    'websocket',
    function collectWebSocket(webSocket,): void {
      recordRequest(webSocket.url(),);
    },
  );
  // A file page needs no network at all, so the context goes offline too; a served page needs its loopback origin.
  await context.setOffline(allowedOrigins.length === 0,);
  await context.route(
    '**/*',
    async function routeRequest(route,): Promise<void> {
      /**
       URL the page asked for.
       */
      const url = route.request()
        .url();
      /**
       Served folder whose prefix answers the request, when one does.
       */
      const servedFolder = servedFromFolderFor({
        url,
        servedFolders,
      },);
      if (servedFolder !== NO_SERVED_FOLDER) {
        await answerServedRequest({
          route,
          url,
          servedFolder,
        },);
        return;
      }
      if (isInsideAllowedPlace({
        url,
        allowedFolders,
        allowedOrigins,
        servedFolders,
      },)) {
        await route.continue();
        return;
      }
      await route.abort('blockedbyclient',);
    },
  );
}

//endregion Requests
