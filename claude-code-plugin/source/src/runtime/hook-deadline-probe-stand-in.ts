/**
 A minimal local Anthropic Messages stand-in for the hook deadline host probe.

 Kept apart from the probe entry so each file stays inside the code line limit.

 @module
 */

import type { ReadonlyDeep, } from 'type-fest';
import { createServer, } from 'node:http';

/**
 HTTP status of the stand-in's one streaming response.
 */
const HTTP_OK = 200;

/**
 Anthropic model named when the request carries none.
 */
const FALLBACK_MODEL = 'claude-sonnet-4-5-20250929';

/**
 Text the stand-in streams as the assistant answer.
 */
export const STAND_IN_TEXT = 'stand-in ok';

/**
 Sentinel returned when a line is not one JSON object.
 */
const NOT_A_RECORD = Symbol('hook-deadline-probe/line-is-not-a-json-object',);

/**
 First line of the streaming event the stand-in sends.
 */
const EVENT_MESSAGE_START_DATA = {
  type: 'message_start',
  message: {
    id: 'msg_stand_in',
    type: 'message',
    role: 'assistant',
    content: [],
    stop_reason: null,
    stop_sequence: null,
    usage: {
      input_tokens: 1,
      output_tokens: 1,
    },
  },
};

/**
 Second line of the streaming event the stand-in sends.
 */
const EVENT_CONTENT_BLOCK_START_DATA = {
  type: 'content_block_start',
  index: 0,
  content_block: {
    type: 'text',
    text: '',
  },
};

/**
 Third line of the streaming event the stand-in sends.
 */
const EVENT_CONTENT_BLOCK_DELTA_DATA = {
  type: 'content_block_delta',
  index: 0,
  delta: {
    type: 'text_delta',
    text: STAND_IN_TEXT,
  },
};

/**
 Fourth line of the streaming event the stand-in sends.
 */
const EVENT_CONTENT_BLOCK_STOP_DATA = {
  type: 'content_block_stop',
  index: 0,
};

/**
 Fifth line of the streaming event the stand-in sends.
 */
const EVENT_MESSAGE_DELTA_DATA = {
  type: 'message_delta',
  delta: {
    stop_reason: 'end_turn',
    stop_sequence: null,
  },
  usage: { output_tokens: 1, },
};

/**
 Sixth line of the streaming event the stand-in sends.
 */
const EVENT_MESSAGE_STOP_DATA = { type: 'message_stop', };

/**
 One streaming event line the stand-in writes.
 */
type StandInEvent = {
  readonly name: string;
  readonly data: Record<string, unknown>;
};

/**
 One tool call the stand-in answers on the host's first request.
 */
export type StandInToolCall = {
  readonly toolName: string;
  readonly toolUseId: string;
  readonly input: Record<string, unknown>;
};

/**
 Choices for one stand-in's streaming responses.
 */
export type StandInOptions = {
  /**
   First request answered with this tool call instead of text;
   later requests answer {@link STAND_IN_TEXT}.
   */
  readonly firstRequestToolCall?: StandInToolCall;
};

/**
 First streaming event of one stand-in response.

 @param model - model name echoed into the message start

 @returns the message_start event
 */
function messageStartEvent(model: string,): StandInEvent {
  return {
    name: 'message_start',
    data: {
      ...EVENT_MESSAGE_START_DATA,
      message: {
        ...EVENT_MESSAGE_START_DATA.message,
        model,
      },
    },
  };
}

/**
 Final streaming events of one stand-in response.

 @param stopReason - why the assistant turn ended

 @returns content block stop, message delta, and message stop events
 */
function messageEndEvents(stopReason: string,): readonly StandInEvent[] {
  return [
    {
      name: 'content_block_stop',
      data: EVENT_CONTENT_BLOCK_STOP_DATA,
    },
    {
      name: 'message_delta',
      data: {
        ...EVENT_MESSAGE_DELTA_DATA,
        delta: {
          ...EVENT_MESSAGE_DELTA_DATA.delta,
          stop_reason: stopReason,
        },
      },
    },
    {
      name: 'message_stop',
      data: EVENT_MESSAGE_STOP_DATA,
    },
  ];
}

/**
 Lines of one stand-in response, after the request model is known.

 @param model - model name echoed into the message start

 @returns ordered streaming events for one response
 */
function standInEvents(model: string,): readonly StandInEvent[] {
  return [
    messageStartEvent(model,),
    {
      name: 'content_block_start',
      data: EVENT_CONTENT_BLOCK_START_DATA,
    },
    {
      name: 'content_block_delta',
      data: EVENT_CONTENT_BLOCK_DELTA_DATA,
    },
    ...messageEndEvents('end_turn',),
  ];
}

/**
 Lines of one scripted tool-use response, after the request model is known.

 @param model - model name echoed into the message start

 @param toolCall - tool call the first request answers

 @returns ordered streaming events for one tool-use response
 */
function toolUseEvents(
  {
    model,
    toolCall,
  }: {
    readonly model: string;
    readonly toolCall: ReadonlyDeep<StandInToolCall>;
  },
): readonly StandInEvent[] {
  return [
    messageStartEvent(model,),
    {
      name: 'content_block_start',
      data: {
        type: 'content_block_start',
        index: 0,
        content_block: {
          type: 'tool_use',
          id: toolCall.toolUseId,
          name: toolCall.toolName,
          input: {},
        },
      },
    },
    {
      name: 'content_block_delta',
      data: {
        type: 'content_block_delta',
        index: 0,
        delta: {
          type: 'input_json_delta',
          partial_json: JSON.stringify(toolCall.input,),
        },
      },
    },
    ...messageEndEvents('tool_use',),
  ];
}

/**
 A minimal local Anthropic Messages stand-in that answers one streaming text
 response, so the Claude Code host can complete without a model provider.
 */
export type StandIn = {
  readonly baseUrl: string;
  readonly requestCount: () => number;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Parses one JSON line into an object, or returns {@link NOT_A_RECORD}.

 @param line - line to parse

 @returns the parsed object, or the sentinel

 @example
 ```ts
 parseJsonObject('{"type":"result"}');
 ```
 */
function parseJsonObject(line: string,): Readonly<Record<string, unknown>> | typeof NOT_A_RECORD {
  try {
    /**
     Parsed JSON value before its shape is checked.
     */
    const parsed: unknown = JSON.parse(line,);
    if (((typeof parsed) !== 'object') || (parsed === null)) return NOT_A_RECORD;
    return Object.fromEntries(Object.entries(parsed,),);
  } catch (error) {
    if (error instanceof SyntaxError) return NOT_A_RECORD;
    throw error;
  }
}

/**
 Reads the model name from a parsed request object, or the fallback.

 @param parsed - parsed request body

 @returns the requested model, or the fallback

 @example
 ```ts
 requestedModel({});
 ```
 */
function requestedModel(parsed: Readonly<Record<string, unknown>>,): string {
  /**
   Model field the request carried, when it is a non-empty string.
   */
  const {model} = parsed;
  return (((typeof model) === 'string') && (model !== '')) ? model : FALLBACK_MODEL;
}

/**
 Starts the local stand-in on an ephemeral loopback port.

 @param options - first-request script choice

 @returns base URL, request count reader, and async disposer

 @example
 ```ts
 await using standIn = await startStandIn();
 ```
 */
export async function startStandIn(options: ReadonlyDeep<StandInOptions> = {},): Promise<StandIn> {
  /**
   Requests answered so far, mutable across the server callbacks.
   */
  const counter = { requests: 0, };
  /**
   Tool call answered on the first request, when the caller gave one.
   */
  const {firstRequestToolCall} = options;
  /**
   Local HTTP server answering the host's Anthropic Messages request.
   */
  const server = createServer(function handle(
    request,
    response,
  ): void {
    /**
     Request body chunks, joined when the stream ends.
     */
    const body = { text: '', };
    request.on(
      'data',
      function onChunk(chunk: Buffer,): void {
        body.text += String(chunk,);
      },
    );
    request.on(
      'end',
      function onEnd(): void {
        if ((request.method !== 'POST') || (request.url === undefined)
          || (!request.url
            .startsWith('/v1/messages',))) {
          response.writeHead(
            HTTP_OK,
            { 'content-type': 'application/json', },
          );
          response.end('{}',);
          return;
        }
        counter.requests += 1;
      /**
       Parsed request, or the sentinel for a body that is not a JSON object.
       */
        const parsed = parseJsonObject(body.text || '{}',);
      /**
       Model echoed into the streaming response.
       */
        const model = (parsed === NOT_A_RECORD) ? FALLBACK_MODEL : requestedModel(parsed,);
        /**
         Streaming events this request's answer carries.
         */
        const events = (counter.requests === 1) && (firstRequestToolCall !== undefined)
          ? toolUseEvents({
            model,
            toolCall: firstRequestToolCall,
          },)
          : standInEvents(model,);
        response.writeHead(
          HTTP_OK,
          {
            'content-type': 'text/event-stream',
            'cache-control': 'no-cache',
            connection: 'keep-alive',
          },
        );
        for (const event of events) {
          response.write(`event: ${event.name}\ndata: ${JSON.stringify(event.data,)}\n\n`,);
        }
        response.end();
      },
    );
  },);
  /**
   Listening notification resolved once the server has an address.
   */
  const listening = Promise.withResolvers<void>();
  server.listen(
    0,
    '127.0.0.1',
    function listeningCallback(): void {
      listening.resolve();
    },
  );
  await listening.promise;
  /**
   Bound address of the listening stand-in.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string')) {
    throw new Error('the stand-in has no TCP address',);
  }
  return {
    baseUrl: `http://127.0.0.1:${String(address.port,)}`,
    requestCount: function count(): number {
      return counter.requests;
    },
    [Symbol.asyncDispose]: function dispose(): Promise<void> {
      /**
       Closing notification resolved once the server has stopped.
       */
      const closed = Promise.withResolvers<void>();
      server.close(function closedCallback(): void {
        closed.resolve();
      },);
      return closed.promise;
    },
  };
}
