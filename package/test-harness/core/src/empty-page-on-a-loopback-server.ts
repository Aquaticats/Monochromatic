/**
 Serves the minimal empty control page over loopback HTTP, so a page loaded from a server is timed against a control
 that pays for the same way of loading.

 The server listens on a free loopback port, answers every request with an empty HTML document, and closes with its
 open connections when its scope ends.

 @module
 */

import {
  once,
} from 'node:events';
import {
  createServer,
  type Server,
} from 'node:http';
import type {
  AddressInfo,
} from 'node:net';

import { closeAResourceAtScopeEnd, } from './close-a-resource-at-scope-end.ts';

//region Constants

/**
 Minimal empty HTML document: no script, no stylesheet, no request.
 */
export const EMPTY_PAGE_HTML = '<!doctype html><html><head><meta charset="utf-8"></head><body></body></html>';

/**
 Loopback address the control server listens on, so no request leaves the machine.
 */
const LOOPBACK_HOST = '127.0.0.1';

/**
 Port asking the operating system for a free one.
 */
const ANY_FREE_PORT = 0;

/**
 Content type of the empty HTML document.
 */
const HTML_CONTENT_TYPE = 'text/html; charset=utf-8';

//endregion Constants

//region Server

/**
 A running loopback server that answers every request with the empty control page.
 */
export type EmptyPageServer = {
  /**
   URL of the empty control page, on the running server.
   */
  readonly url: string;
  /**
   Scope that closes the server and its connections.
   */
  readonly closeAtScopeEnd: AsyncDisposable;
};

/**
 Closes one HTTP server and every connection still open to it.

 @param server - server to close

 @returns when the server has closed

 @example
 ```ts
 await closeServerAndConnections(server,);
 ```
 */
async function closeServerAndConnections(server: Server,): Promise<void> {
  /**
   Promise that resolves once the server reports its close.
   */
  const closed = once(
    server,
    'close',
  );
  server.close();
  server.closeAllConnections();
  await closed;
}

/**
 Starts a loopback server on a free port that answers every request with the empty HTML page.

 @returns URL of the empty page and the scope that closes the server

 @throws when the server cannot listen on the loopback address

 @example
 ```ts
 await using emptyPage = await startEmptyPageServer();
 const page = await browser.newPage();
 await page.goto(emptyPage.url,);
 ```
 */
export async function startEmptyPageServer(): Promise<EmptyPageServer> {
  /**
   Server that answers every request with the empty document.
   */
  const server = createServer(function answerWithEmptyPage(request, response,) {
    request.resume();
    response.writeHead(
      200,
      { 'content-type': HTML_CONTENT_TYPE, },
    );
    response.end(EMPTY_PAGE_HTML,);
  },);
  server.listen(
    ANY_FREE_PORT,
    LOOPBACK_HOST,
  );
  await once(
    server,
    'listening',
  );
  /**
   Address the server bound, known to be a TCP address on loopback.
   */
  const address = server.address() as AddressInfo;
  return {
    url: `http://${LOOPBACK_HOST}:${String(address.port,)}/`,
    closeAtScopeEnd: closeAResourceAtScopeEnd({
      close: function closeEmptyPageServer(): Promise<void> {
        return closeServerAndConnections(server,);
      },
    },),
  };
}

//endregion Server
