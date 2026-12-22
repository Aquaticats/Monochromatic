/**
 Routes the two paid API hosts to loopback and answers the requests the two
 recordings send, with fixed sample embeddings and a sample description.

 @module
 */

import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';

/**
 Fixed stand-in values for the recordings.
 */
const STANDIN = {
  port: 8_787,
  loopback: '127.0.0.1',
  voyageHost: 'api.voyageai.com',
  geminiHost: 'generativelanguage.googleapis.com',
  voyagePath: '/v1/multimodalembeddings',
  voyageDimensions: 1_024,
  geminiDimensions: 3_072,
  cosine: 0.92,
  imagePixels: 64,
  totalTokens: 1,
  missingStatus: 404,
  description: 'Stand-in description: the after image adds a red bar along the top.',
} as const;

/**
 Fetch implementation the recording starts with.
 */
const originalFetch: typeof fetch = globalThis.fetch;

/**
 Sends requests for the two paid API hosts to the local stand-in service.
 */
globalThis.fetch = function routedFetch(
  input: RequestInfo | URL,
  init?: RequestInit,
): Promise<Response> {
  /**
   Parsed request URL.
   */
  const url = new URL(
    (typeof input) === 'string'
      ? input
      : (input instanceof URL)
        ? input.href
        : input.url,
  );
  if (
    (url.hostname !== STANDIN.voyageHost)
      && (url.hostname !== STANDIN.geminiHost)
  ) {
    return originalFetch(
      input,
      init,
    );
  }
  return originalFetch(
    `http://${STANDIN.loopback}:${String(STANDIN.port)}${url.pathname}${url.search}`,
    init,
  );
};


/**
 Builds one fixed unit vector.

 @param dimensions - length of the provider's vector

 @param second - whether this is the input at index one

 @returns unit vector of the given dimension
 */
function unitVector({
  dimensions,
  second,
}: {
  readonly dimensions: number;
  readonly second: boolean;
},): number[] {
  return Array.from(
    { length: dimensions, },
    function component(
      _,
      index,
    ): number {
      if (index === 0)
        return second ? STANDIN.cosine : 1;
      if (second && (index === 1))
        return Math.sqrt(1 - (STANDIN.cosine * STANDIN.cosine));
      return 0;
    },
  );
}

/**
 Service answering the recordings' read-only requests and diagnostics.
 */
const server = createServer(function handleRequest(
  req: IncomingMessage,
  res: ServerResponse,
): void {
  /**
   Request path the service answers.
   */
  const path = req.url ?? '';
  req.on(
    'end',
    function answerRequest(): void {
      if (path === '/health') {
        res.end('{"ok":true}',);
        return;
      }
      if (path === STANDIN.voyagePath) {
        process.stdout
          .write(
          `stand-in: answered POST ${path} with 1 embedding of ${String(STANDIN.voyageDimensions)} dimensions\n`,
          );
        res.end(
          JSON.stringify({
            data: [
              {
                index: 0,
                embedding: unitVector({
                  dimensions: STANDIN.voyageDimensions,
                  second: false,
                },),
              },
              {
                index: 1,
                embedding: unitVector({
                  dimensions: STANDIN.voyageDimensions,
                  second: true,
                },),
              },
            ],
            usage: {
              text_tokens: 0,
              image_pixels: STANDIN.imagePixels,
              total_tokens: STANDIN.totalTokens,
            },
          },),
        );
        return;
      }
      if (path.endsWith(':batchEmbedContents',)) {
        res.end(
          JSON.stringify({
            embeddings: [
              {
                values: unitVector({
                  dimensions: STANDIN.geminiDimensions,
                  second: false,
                },),
              },
              {
                values: unitVector({
                  dimensions: STANDIN.geminiDimensions,
                  second: true,
                },),
              },
            ],
          },),
        );
        return;
      }
      if (path.endsWith(':generateContent',)) {
        res.end(
          JSON.stringify({
            candidates: [
              {
                content: {
                  parts: [{ text: STANDIN.description, },],
                },
              },
            ],
          },),
        );
        return;
      }
      res.writeHead(STANDIN.missingStatus,);
      res.end(`stand-in: unexpected ${String(req.method,)} ${path}\n`,);
    },
  );
  req.resume();
},);

if ((process.argv[1] ?? '').endsWith('/service.ts',)) {
  server.listen(
    STANDIN.port,
    STANDIN.loopback,
    function reportListening(): void {
      process.stdout
        .write(
        `stand-in: listening on ${STANDIN.loopback}:${String(STANDIN.port,)}\n`,
        );
    },
  );
}
