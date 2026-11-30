/**
 A stand-in for Neuralwatt's rate-limit endpoint, so a test of a start reaches a server the test started itself and no test reaches
 Neuralwatt.

 This is a stand-in and claims nothing about what the real endpoint answers: it writes the body the driver's reader parses
 (`{ models: [{ flex_floor: <n> }] }`), which is the shape the `rate-limit-fallback` plugin's own fixtures answer with
 (`src/quota-routing.unit.test.ts`, "Stand-in body for `GET /v1/rate_limits?model=…`").

 It counts the requests it was asked, so a test can say whether a start spent one.

 @module
 */

import { once, } from 'node:events';
import {
  createServer,
  type IncomingMessage,
  type Server,
  type ServerResponse,
} from 'node:http';

//region Types

/**
 What one stand-in answered, how often it was asked, and how to put it away.
 */
export type FlexFloorStandIn = {
  /**
   The URL a start is told to read, which is this server's own origin and path.
   */
  readonly url: string;

  /**
   The requests it was asked, as `model` query values, in the order they came.
   */
  readonly asked: readonly string[];

  /**
   Stops the server and lets the port go, which is also what `await using` calls.
   */
  readonly close: () => Promise<void>;

  /**
   Stops the server when the test's block ends, so no test leaves a port bound.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;

  /**
   The call this stand-in makes for a server that answers a body of its own on its next request, which is how one test asks for a
   second answer without a second server.
   */
  readonly answer: (next: AnswerOfTheStandIn,) => void;
};

/**
 The status a stand-in answers with when a test asks for none, which is the endpoint's own answer.
 */
const ANSWERED = 200;

/**
 What the stand-in answers on its next request.
 */
export type AnswerOfTheStandIn = {
  /**
   The HTTP status it answers with.
   */
  readonly status?: number;

  /**
   The account floor it publishes, when its body carries one.
   */
  readonly floor?: number;

  /**
   How long it holds the request open, in milliseconds, which is how a test reaches the read's bound.
   */
  readonly holdMilliseconds?: number;
};

//endregion Types

//region One server

/**
 One stand-in answer, and the response it goes out on.
 */
type AnsweredRequest = {
  /**
   The answer this request gets.
   */
  readonly given: AnswerOfTheStandIn;

  /**
   What the answer goes out on.
   */
  readonly response: ServerResponse;
};

/**
 Writes one answer: a body that carries the floor a test asked for, or none at all.

 @param given - the answer this request gets

 @param response - what the answer goes out on

 @example
 ```ts
 answerThrough({ given: { floor: 22 }, response, });
 ```
 */
function answerThrough({
  given,
  response,
}: AnsweredRequest,): void {
  response.writeHead(
    given.status ?? ANSWERED,
    { 'content-type': 'application/json', },
  );
  response.end(
    JSON.stringify((given.floor === undefined) ? { models: [], } : { models: [{ flex_floor: given.floor, },], },),
  );
}

/**
 Stops one stand-in server and lets its port go.

 @param server - the server to stop

 @returns the call that stops it

 @example
 ```ts
 await closeTheStandIn({ server, },)();
 ```
 */
function closeTheStandIn({ server, }: { readonly server: Server }): () => Promise<void> {
  return async function close(): Promise<void> {
    server.close();
    await once(
      server,
      'close',
    );
  };
}

/**
 Starts a server that answers as Neuralwatt's endpoint does, with the answer a test asks for.

 @param first - the answer of the first request, and of every request until another is asked for

 @returns the URL, the requests it was asked, the call that changes its answer, and the call that puts it away

 @example
 ```ts
 await using standIn = await startAFlexFloorStandIn({ floor: 22, },);
 ```
 */
export async function startAFlexFloorStandIn(first: AnswerOfTheStandIn,): Promise<FlexFloorStandIn> {
  /**
   The requests the server was asked, by the model each named.
   */
  const asked: string[] = [];
  /**
   The answer the next request gets.
   */
  const answer: { current: AnswerOfTheStandIn } = { current: first, };
  /**
   The server, which answers one request per call with the answer a test asked for.
   */
  const server = createServer(function answerOne(
    request: IncomingMessage,
    response: ServerResponse,
  ) {
    /**
     The model the request asked about, which the reader scopes its lookup with.
     */
    const model = new URL(
      request.url ?? '/',
      'http://127.0.0.1',
    ).searchParams
      .get('model',)
      ?? '';
    asked.push(model,);
    /**
     The answer this request gets.
     */
    const given = answer.current;
    if (given.holdMilliseconds === undefined) {
      answerThrough({
        given,
        response,
      },);
      return;
    }
    // A request the test holds open, which is how a read's bound is reached without a network that never answers.
    setTimeout(
      answerThrough,
      given.holdMilliseconds,
      {
        given,
        response,
      },
    );
  },);
  server.listen(
    0,
    '127.0.0.1',
  );
  await once(
    server,
    'listening',
  );
  /**
   The port the server was given.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string')) {
    throw new Error('the stand-in endpoint holds no port',);
  }
  /**
   Says what the next request is answered with, which a test asks when it needs a second answer without a second server.

   @param next - the answer the next request gets
   */
  function answerWith(next: AnswerOfTheStandIn,): void {
    answer.current = next;
  }
  return {
    url: `http://127.0.0.1:${String(address.port,)}/v1/rate_limits`,
    asked,
    answer: answerWith,
    close: closeTheStandIn({ server, },),
    [Symbol.asyncDispose]: closeTheStandIn({ server, },),
  };
}

//endregion One server
