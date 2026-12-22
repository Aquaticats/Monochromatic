/**
 Local stand-in for the Anthropic token counting API in this README's recordings.

 It answers only the two sample file texts with invented token counts, accepts
 only the two model names the scenarios use, and prints `stand-in` in its own
 output.
 */

import {
  createServer,
  type IncomingMessage,
  type ServerResponse,
} from 'node:http';

/**
 One sample file text and the invented token count the stand-in returns for it.
 */
type StandinCount = {
  readonly content: string;
  readonly inputTokens: number;
};

/**
 Sample file texts and their invented token counts, matching the sample files
 the scenarios place in the invented home folder.
 */
const STANDIN_COUNTS: readonly StandinCount[] = [
  {
    content: '# Project notes\n\nRun the checks before every commit.\n',
    inputTokens: 42,
  },
  {
    content: '# Demo project\n\nA small project readme used to show the token counter.\n',
    inputTokens: 17,
  },
];

/**
 Model names the scenarios pass; the stand-in refuses others.
 */
const KNOWN_MODELS: ReadonlySet<string> = new Set([
  'claude-sonnet-4-6',
  'claude-haiku-4-5',
]);

/**
 Loopback address the stand-in listens on.
 */
const STANDIN_HOST = '127.0.0.1';

/**
 Loopback port the stand-in listens on.
 */
const STANDIN_PORT = 8_787;

/**
 API path the Anthropic SDK posts token counting requests to.
 */
const COUNT_TOKENS_PATH = '/v1/messages/count_tokens';

/**
 Whether a value is a plain object record.

 @param value - value to check

 @returns whether value is a non-array object
 */
function isRecord(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Whether a value is an array of unknown items.

 @param value - value to check

 @returns whether value is an array
 */
function isUnknownArray(value: unknown,): value is readonly unknown[] {
  return Array.isArray(value,);
}

/**
 Reads one request body as text.

 @param request - incoming request

 @returns request body text
 */
function readRequestBody(request: IncomingMessage,): Promise<string> {
  /**
   Deferred body text.
   */
  const result = Promise.withResolvers<string>();
  /**
   Body chunks in arrival order.
   */
  const chunks: string[] = [];
  request.setEncoding('utf8',);
  request.on(
    'data',
    function onData(chunk: string,): void {
      chunks.push(chunk,);
    },
  );
  request.on(
    'end',
    function onEnd(): void {
      result.resolve(chunks.join('',),);
    },
  );
  request.on(
    'error',
    function onError(error): void {
      result.reject(error,);
    },
  );
  return result.promise;
}

/**
 Sends one JSON response.

 @param response - server response

 @param status - HTTP status code

 @param payload - JSON value to send
 */
function sendJson({
  response,
  status,
  payload,
}: {
  readonly response: ServerResponse;
  readonly status: number;
  readonly payload: unknown;
},): void {
  response.writeHead(
    status,
    { 'content-type': 'application/json', },
  );
  response.end(JSON.stringify(payload,),);
}

/**
 Answers one token counting request as the stand-in Anthropic API.

 @param request - incoming request

 @param response - server response
 */
async function answerRequest({
  request,
  response,
}: {
  readonly request: IncomingMessage;
  readonly response: ServerResponse;
},): Promise<void> {
  /**
   Request body text.
   */
  const text = await readRequestBody(request,);
  if ((request.method !== 'POST') || (request.url !== COUNT_TOKENS_PATH)) {
    sendJson({
      response,
      status: 404,
      payload: { error: { message: 'stand-in: unknown route', }, },
    },);
    return;
  }
  /**
   Authorization header value the SDK sends with the generated key.
   */
  const { authorization = '', } = request.headers;
  if ((!authorization.startsWith('Bearer ',)) || (authorization === 'Bearer ')) {
    sendJson({
      response,
      status: 401,
      payload: { error: { message: 'stand-in: no API key', }, },
    },);
    return;
  }
  /**
   Parsed request body.
   */
  const parsed: unknown = JSON.parse(text,);
  /**
   Request body record when the parsed value is an object.
   */
  const body = isRecord(parsed,) ? parsed : {};
  /**
   Model name the request asks for.
   */
  const model = ((typeof body.model) === 'string') ? body.model : '';
  /**
   Message list from the request body when present.
   */
  const { messages, } = body;
  /**
   First message from the request body when present.
   */
  const firstMessage = isUnknownArray(messages,) ? messages[0] : undefined;
  /**
   User content text from the first message when present.
   */
  const content = (isRecord(firstMessage,) && ((typeof firstMessage.content) === 'string'))
    ? firstMessage.content
    : undefined;
  /**
   Matching sample entry for the request content, absent for other content.
   */
  const matchingCount = content === undefined
    ? undefined
    : STANDIN_COUNTS.find(function sameContent(candidate,): boolean {
      return candidate.content === content;
    },);
  /**
   Invented token count for the sample content, absent for other content.
   */
  const count = matchingCount?.inputTokens;
  if ((!KNOWN_MODELS.has(model,)) || (count === undefined)) {
    sendJson({
      response,
      status: 400,
      payload: { error: { message: 'stand-in: only the scenario sample content is known', }, },
    },);
    return;
  }
  console.log(`Anthropic API stand-in answered model=${model} input_tokens=${String(count,)}`,);
  sendJson({
    response,
    status: 200,
    payload: { input_tokens: count, },
  },);
}

/**
 Stand-in HTTP server.
 */
const server = createServer(function handle(
  request,
  response,
): void {
  void (async function answerSafely(): Promise<void> {
    try {
      await answerRequest({
        request,
        response,
      },);
    }
    catch (error) {
      console.error(
        'Anthropic API stand-in failed:',
        error,
      );
      sendJson({
        response,
        status: 500,
        payload: { error: { message: 'stand-in: internal error', }, },
      },);
    }
  })();
},);

server.listen(
  STANDIN_PORT,
  STANDIN_HOST,
  function reportListening(): void {
    console.log(`Anthropic API stand-in listening on ${STANDIN_HOST}:${String(STANDIN_PORT,)}`,);
  },
);
