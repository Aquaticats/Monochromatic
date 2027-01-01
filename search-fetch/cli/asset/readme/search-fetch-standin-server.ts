/**
 Local labelled stand-in for the search and fetch services.

 It answers only the requests these recordings need, with invented sample
 data, and names itself in every answer. It listens as an HTTP CONNECT proxy
 on loopback so the recorded CLI keeps its real HTTPS URLs and TLS checks.

 @module
 */

import {
  once,
} from 'node:events';
import {
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';
import type {
  Duplex,
} from 'node:stream';
import {
  createSecureContext,
  TLSSocket,
} from 'node:tls';

/**
 HTTP status of an answered stand-in request.
 */
const HTTP_OK = 200;

/**
 HTTP status of a request with no sample answer.
 */
const HTTP_NOT_FOUND = 404;

/**
 HTTP status of a plain request that is not an HTTPS proxy tunnel.
 */
const HTTP_METHOD_NOT_ALLOWED = 405;

/**
 Loopback port the stand-in listens on as an HTTP CONNECT proxy.
 */
const STANDIN_PORT = 18_080;

/**
 Loopback host the stand-in binds.
 */
const STANDIN_HOST = '127.0.0.1';

/**
 Store the stand-in listens on for HTTP CONNECT requests.
 */
const SEARCH_ANSWER = {
  results: [
    {
      title: 'Stand-in sample: deploy checklist',
      url: 'https://docs.example.invalid/deploy',
      snippet: 'Sample data returned by the local stand-in.',
    },
    {
      title: 'Stand-in sample: release notes',
      url: 'https://docs.example.invalid/releases',
      snippet: 'More sample data returned by the local stand-in.',
    },
  ],
};

/**
 Stand-in page text returned for the recorded fetch URL.
 */
const FETCH_ANSWER = {
  title: 'Stand-in sample: deploy checklist',
  content: [
    '# Deploy checklist (stand-in sample)',
    '',
    '1. Run the test suite.',
    '2. Tag the release.',
    '3. Publish the archive.',
    '',
  ].join('\n',),
};

/**
 Writes one JSON response for the stand-in request.

 @param response - request response to write on

 @param status - HTTP status to send

 @param body - JSON value serialized as the response body

 @example
 ```ts
 answerJson({ response, body: { results: [] } });
 ```
 */
function answerJson({
  response,
  status = HTTP_OK,
  body,
}: {
  readonly response: ServerResponse;
  readonly status?: number;
  readonly body: unknown;
}): void {
  /**
   Serialized JSON response body.
   */
  const text = JSON.stringify(body,) ?? 'null';
  response.writeHead(
    status,
    { 'content-type': 'application/json', },
  );
  response.end(text,);
}

/**
 TLS private key made for this recording.
 */
const key = await readFile(
  new URL(
    'key.pem',
    import.meta.url,
  ),
);
/**
 TLS certificate made for this recording.
 */
const cert = await readFile(
  new URL(
    'cert.pem',
    import.meta.url,
  ),
);
/**
 TLS context answering CONNECT tunnels with the recording certificate.
 */
const secureContext = createSecureContext({
  key,
  cert,
});
/**
 HTTP server that answers the decrypted provider requests.
 */
const requestServer = createServer(function handleRequest(
  request: IncomingMessage,
  response: ServerResponse,
): void {
  request.resume();
  request.on(
    'end',
    function onEnd(): void {
      if ((request.method === 'POST') && (request.url === '/v1/tools/search')) {
        answerJson({
          response,
          body: SEARCH_ANSWER,
        },);
        return;
      }
      if ((request.method === 'POST') && (request.url === '/v1/tools/fetch')) {
        answerJson({
          response,
          body: FETCH_ANSWER,
        },);
        return;
      }
      answerJson({
        response,
        status: HTTP_NOT_FOUND,
        body: { message: 'stand-in has no sample answer for this request', },
      },);
    },
  );
},);
/**
 Proxy server that accepts CONNECT tunnels and rejects plain requests.
 */
const proxyServer = createServer(function rejectPlainRequest(
  _request: IncomingMessage,
  response: ServerResponse,
): void {
  response.writeHead(HTTP_METHOD_NOT_ALLOWED,);
  response.end('stand-in answers only HTTPS proxy requests',);
},);
proxyServer.on(
  'connect',
  function handleConnect(
    _request: IncomingMessage,
    clientSocket: Duplex,
    head: Buffer,
  ): void {
    clientSocket.write('HTTP/1.1 200 Connection Established\r\n\r\n',);
    if (head.length > 0)
      clientSocket.unshift(head,);
    /**
     Decrypted tunnel fed to the provider request server.
     */
    const tlsSocket = new TLSSocket(
      clientSocket,
      {
        isServer: true,
        secureContext,
      },
    );
    requestServer.emit(
      'connection',
      tlsSocket,
    );
  },
);
proxyServer.listen(
  STANDIN_PORT,
  STANDIN_HOST,
);
await once(
  proxyServer,
  'listening',
);
await writeFile(
  new URL(
    'ready',
    import.meta.url,
  ),
  '',
);
