/**
 Keeps a timed page inside its built files: every request outside them (and outside the inline `data:` and `blob:`
 URLs a self-contained page may carry) is blocked, recorded and later fails the test.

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
 Thrown when the page under test requested anything outside its built files, or the control requested anything at all.
 */
export class PageRequestedOutsideBuiltFilesError extends Error {
  /**
   Builds the error naming what was timed and every request made elsewhere.

   @param what - what was timed, in the words the comparison uses

   @param urls - every URL requested outside the allowed folder
   */
  constructor({
    what,
    urls,
  }: {
    readonly what: string;
    readonly urls: readonly string[];
  },) {
    super(`${what} requested something outside its built files: ${urls.join(', ',)}`,);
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
 Whether a URL reads the built files, an inline URL, an empty document or a file a served folder answers rather than
 the network.

 @param url - URL a page requested

 @param allowedFolders - folders whose built files the page may read

 @param servedFolders - remote URL prefixes whose requests a local folder answers

 @returns true when the request stays inside the built page or a served folder

 @example
 ```ts
 isInsideBuiltFiles({
   url: 'file:///work/package/wc/app/dist/final/index.html',
   allowedFolders: ['/work/package/wc/app/dist/final'],
   servedFolders: [],
 },);
 ```
 */
function isInsideBuiltFiles({
  url,
  allowedFolders,
  servedFolders,
}: {
  readonly url: string;
  readonly allowedFolders: readonly string[];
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
 Watches one browser context and page: blocks every request outside the built files, records it, and keeps the browser
 off the network.

 @param context - context every page of one turn is opened in

 @param page - page whose WebSocket requests are watched too

 @param allowedFolders - folders whose built files the turn may read

 @param urlsRequestedElsewhere - list every blocked URL is added to

 @param servedFolders - remote URL prefixes whose requests a local folder answers instead of the network

 @throws when the context cannot be set offline or have its requests intercepted

 @example
 ```ts
 await blockRequestsOutsideABuiltPage({ context, page, allowedFolders, urlsRequestedElsewhere, servedFolders, });
 ```
 */
export async function blockRequestsOutsideABuiltPage({
  context,
  page,
  allowedFolders,
  urlsRequestedElsewhere,
  servedFolders,
}: {
  readonly context: BrowserContext;
  readonly page: Page;
  readonly allowedFolders: readonly string[];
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
    if (!isInsideBuiltFiles({
      url,
      allowedFolders,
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
  await context.setOffline(true,);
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
      if (isInsideBuiltFiles({
        url,
        allowedFolders,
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
