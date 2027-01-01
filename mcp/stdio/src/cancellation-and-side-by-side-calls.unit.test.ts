/**
 Cases for opt-in cancellation signals and side-by-side tool calls over `serve`.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  settleWithin,
} from '@monochromatic-dev/async-time-core/ts';
import * as v from 'valibot';

import {
  createMcpServer,
  createSerialRequestQueue,
  defineTool,
  type JsonRpcId,
  type JsonRpcOutbound,
  protocolVersionRequest,
  serve,
  strictArguments,
  type StdoutWriter,
  type ToolCallResult,
  type ToolEntry,
} from '@monochromatic-dev/mcp-stdio';

//region Fixtures and helpers

/** Identity every server in this file reports. */
const SERVER_IDENTITY = { name: 'srv', version: '0.1.0', };

/** Permissive argument schema for tools whose cases exercise cancellation or lanes. */
const ANY_ARGUMENTS = strictArguments({},);

/** Bound on a probe waiting for another call to start or settle. */
const PROBE_TIMEOUT_MS = 1_000;

/**
 Creates a byte input stream from newline-delimited JSON-RPC lines.
 
 @param lines - Serialized messages to send in order
 
 @returns Async byte iterable simulating stdin
 */
async function* bytesFromLines(lines: AsyncIterable<string>,): AsyncGenerator<Uint8Array> {
  /**
   Reused encoder for each line.
   */
  const encoder = new TextEncoder();
  for await (const line of lines)
    yield encoder.encode(`${line}\n`,);
}

/**
 Reads lines from one in-memory list and closes the stream.
 
 @param lines - Serialized messages to send in order
 
 @returns Async byte iterable simulating stdin
 */
function stdinFromLines(lines: readonly string[],): AsyncIterable<Uint8Array> {
  return bytesFromLines((async function* listed(): AsyncGenerator<string> {
    for (const line of lines)
      yield line;
  })(),);
}

/**
 Collects every line written to stdout.
 
 @param onLine - Optional observer called after a line is collected
 
 @returns Writer and the collected lines in write order
 */
function collectingWriter(
  onLine?: (line: string,) => void,
): { readonly writer: StdoutWriter; readonly lines: string[]; } {
  /**
   Decoder turning written bytes back into text.
   */
  const decoder = new TextDecoder();
  /**
   Lines collected so far, in write order.
   */
  const lines: string[] = [];
  const writer: StdoutWriter = {
    write(data: Uint8Array,): number {
      /**
       Decoded chunk written by the server.
       */
      const text = decoder.decode(data,);
      /**
       Non-empty lines in this chunk, dropping the trailing newline's empty split.
       */
      const parts = text.split('\n',).filter((part, index, array,) =>
        (index < (array.length - 1)) || (part.length > 0)
      );
      lines.push(...parts,);
      for (const part of parts)
        onLine?.(part,);
      return data.length;
    },
  };
  return { writer, lines, };
}

/**
 Builds a `tools/call` request line for one tool.
 
 @param id - Request id echoed in the reply
 
 @param tool - Registered tool name to call
 
 @param args - Tool arguments object
 
 @returns Serialized JSON-RPC request line
 */
function callLine(
  { id, tool, args = {}, }: {
    readonly id: JsonRpcId;
    readonly tool: string;
    readonly args?: Readonly<Record<string, unknown>>;
  },
): string {
  return JSON.stringify(
    protocolVersionRequest({
      id,
      method: 'tools/call',
      params: {
        name: tool,
        arguments: args,
      },
    },),
  );
}

/**
 Builds a `notifications/cancelled` line naming one request.
 
 @param requestId - Request id to cancel
 
 @returns Serialized notification line
 */
function cancelLine(requestId: JsonRpcId,): string {
  return JSON.stringify({
    jsonrpc: '2.0',
    method: 'notifications/cancelled',
    params: { requestId, },
  },);
}

/**
 Reads a tool-call reply's content text and error flag.
 
 @param response - Parsed response line
 
 @returns Text from the first content item and whether the tool reported an error
 */
function replyOutcome(response: JsonRpcOutbound,): {
  readonly text?: string;
  readonly isError: boolean;
} {
  /**
   Tool payload carried by a successful JSON-RPC response.
   */
  const { result, } = response as { result?: {
    content?: readonly { type: string; text?: string; }[];
    isError?: boolean;
  }; };
  /**
   First content item of the tool payload, when present.
   */
  const [firstContent,] = result?.content ?? [];
  /**
   Text of the first content item, when present.
   */
  const text = firstContent?.text;
  return {
    ...((text === undefined) ? {} : { text, }),
    isError: result?.isError === true,
  };
}

/**
 Parses collected response lines.
 
 @param lines - Serialized response lines
 
 @returns Parsed JSON-RPC outbound messages
 */
function parseResponses(lines: readonly string[],): JsonRpcOutbound[] {
  return lines.map(function parseLine(line,): JsonRpcOutbound {
    return JSON.parse(line,) as JsonRpcOutbound;
  },);
}

/**
 Creates a tool entry whose handler waits for its call's signal to abort.
 
 @param signals - Collected signals handed to the handler
 
 @returns Tool that asks for a cancellation signal
 */
function cancellableTool(signals: AbortSignal[],): ToolEntry {
  return defineTool({
    name: 'cancel-me',
    entry: {
      description: 'Waits until its call is cancelled.',
      schema: ANY_ARGUMENTS,
      receivesAbortSignal: true,
      handler: async (_args, _requestMeta, signal,) => {
        if (signal === undefined)
          throw new Error('handler received no cancellation signal',);
        signals.push(signal,);
        if (!signal.aborted) {
          /**
           Resolver released by the signal's abort event.
           */
          const aborted = Promise.withResolvers<void>();
          signal.addEventListener(
            'abort',
            function onAbort() {
              aborted.resolve();
            },
            { once: true, },
          );
          await aborted.promise;
        }
        return { content: [{ type: 'text', text: 'late reply', },], };
      },
    },
  },);
}

//endregion Fixtures and helpers

await describe({
  name: '',
  children: [
    //region Cancellation signal delivery

    describe({
      name: 'cancellation signal delivery',
      children: [
        it({
          name: 'aborts the signal given to a running tool that asked and withholds its reply',
          fn: async () => {
            /**
             Signals received by the tool handler.
             */
            const signals: AbortSignal[] = [];
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [cancellableTool(signals,),],
            },);
            const { writer, lines, } = collectingWriter();

            await serve({
              server,
              input: stdinFromLines([
                callLine({ id: 1, tool: 'cancel-me', },),
                cancelLine(1,),
              ],),
              output: writer,
            },);

            expect(signals,).toHaveLength(1,);
            expect(signals[0]?.aborted,).toBe(true,);
            expect(lines,).toEqual([],);
          },
        },),
        it({
          name: 'ignores a cancellation for a call that has already ended',
          fn: async () => {
            /**
             Signals received by the quick tool handler.
             */
            const signals: AbortSignal[] = [];
            const quickTool: ToolEntry = defineTool({
              name: 'quick',
              entry: {
                description: 'Answers immediately.',
                schema: ANY_ARGUMENTS,
                receivesAbortSignal: true,
                handler: (_args, _requestMeta, signal,) => {
                  if (signal !== undefined)
                    signals.push(signal,);
                  return { content: [{ type: 'text', text: 'handled', },], };
                },
              },
            },);
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [quickTool,],
            },);
            /**
             Resolved once the first reply reaches the writer.
             */
            const firstReplied = Promise.withResolvers<void>();
            const { writer, lines, } = collectingWriter(function onLine(line,) {
              if ((JSON.parse(line,) as { id: JsonRpcId; }).id === 'finished')
                firstReplied.resolve();
            },);

            await serve({
              server,
              input: bytesFromLines((async function* scripted(): AsyncGenerator<string> {
                yield callLine({ id: 'finished', tool: 'quick', },);
                await firstReplied.promise;
                yield cancelLine('finished',);
                yield callLine({ id: 'after', tool: 'quick', },);
              })(),),
              output: writer,
            },);

            const responses = parseResponses(lines,);
            expect(responses.map(function idOf(response,) {
              return response.id;
            },),).toEqual(['finished', 'after',],);
            expect(signals,).toHaveLength(2,);
            expect(signals.every(function notAborted(signal,) {
              return !signal.aborted;
            },),).toBe(true,);
          },
        },),
        it({
          name: 'ignores a cancellation naming an id that never existed',
          fn: async () => {
            /**
             Signals received by the quick tool handler.
             */
            const signals: AbortSignal[] = [];
            const quickTool: ToolEntry = defineTool({
              name: 'quick',
              entry: {
                description: 'Answers immediately.',
                schema: ANY_ARGUMENTS,
                receivesAbortSignal: true,
                handler: (_args, _requestMeta, signal,) => {
                  if (signal !== undefined)
                    signals.push(signal,);
                  return { content: [{ type: 'text', text: 'handled', },], };
                },
              },
            },);
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [quickTool,],
            },);
            const { writer, lines, } = collectingWriter();

            await serve({
              server,
              input: stdinFromLines([
                cancelLine('never-seen',),
                callLine({ id: 'seen', tool: 'quick', },),
              ],),
              output: writer,
            },);

            const responses = parseResponses(lines,);
            expect(responses.map(function idOf(response,) {
              return response.id;
            },),).toEqual(['seen',],);
            expect(signals[0]?.aborted,).toBe(false,);
          },
        },),
        it({
          name: 'treats a second cancellation of a running call as harmless',
          fn: async () => {
            /**
             Signals received by the tool handler.
             */
            const signals: AbortSignal[] = [];
            /**
             Number of abort events observed on the handler's signal.
             */
            const abortEvents: number[] = [];
            /**
             Release held so both cancellations are read while the call still runs.
             */
            const release = Promise.withResolvers<void>();
            const waitingTool: ToolEntry = defineTool({
              name: 'waiting',
              entry: {
                description: 'Waits for a test release.',
                schema: ANY_ARGUMENTS,
                receivesAbortSignal: true,
                handler: async (_args, _requestMeta, signal,) => {
                  if (signal === undefined)
                    throw new Error('handler received no cancellation signal',);
                  signals.push(signal,);
                  signal.addEventListener(
                    'abort',
                    function countAbort() {
                      abortEvents.push(1,);
                    },
                    { once: true, },
                  );
                  await release.promise;
                  return { content: [{ type: 'text', text: 'late reply', },], };
                },
              },
            },);
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [waitingTool,],
            },);
            const { writer, lines, } = collectingWriter();

            await serve({
              server,
              input: bytesFromLines((async function* scripted(): AsyncGenerator<string> {
                yield callLine({ id: 'twice', tool: 'waiting', },);
                yield cancelLine('twice',);
                yield cancelLine('twice',);
                release.resolve();
              })(),),
              output: writer,
            },);

            expect(signals[0]?.aborted,).toBe(true,);
            expect(abortEvents,).toHaveLength(1,);
            expect(lines,).toEqual([],);
          },
        },),
        it({
          name: 'delivers an unaborted signal only to a tool that asked, after request meta',
          fn: async () => {
            /**
             Optional arguments recorded from each handler call.
             */
            const received: {
              readonly requestMeta: unknown;
              readonly signal?: AbortSignal;
            }[] = [];
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [
                defineTool({
                  name: 'both',
                  entry: {
                    description: 'Receives request meta and a signal.',
                    schema: ANY_ARGUMENTS,
                    receivesRequestMeta: true,
                    receivesAbortSignal: true,
                    handler: (_args, requestMeta, signal,) => {
                      received.push({
                        requestMeta,
                        ...((signal === undefined) ? {} : { signal, }),
                      },);
                      return { content: [], };
                    },
                  },
                },),
                defineTool({
                  name: 'signal-only',
                  entry: {
                    description: 'Receives a signal without request meta.',
                    schema: ANY_ARGUMENTS,
                    receivesAbortSignal: true,
                    handler: (_args, requestMeta, signal,) => {
                      received.push({
                        requestMeta,
                        ...((signal === undefined) ? {} : { signal, }),
                      },);
                      return { content: [], };
                    },
                  },
                },),
              ],
            },);

            await server.handleMessage(
              protocolVersionRequest({
                id: 1,
                method: 'tools/call',
                params: { name: 'both', arguments: {}, },
              },),
            );
            await server.handleMessage(
              protocolVersionRequest({
                id: 2,
                method: 'tools/call',
                params: { name: 'signal-only', arguments: {}, },
              },),
            );

            expect(received,).toHaveLength(2,);
            expect(received[0]?.requestMeta,).toMatchObject({
              'io.modelcontextprotocol/protocolVersion': '2026-07-28',
            },);
            expect(received[0]?.signal,).toBeInstanceOf(AbortSignal,);
            expect(received[0]?.signal?.aborted,).toBe(false,);
            expect(received[1]?.requestMeta,).toBeUndefined();
            expect(received[1]?.signal,).toBeInstanceOf(AbortSignal,);
            expect(received[1]?.signal?.aborted,).toBe(false,);
          },
        },),
      ],
    },),

    //endregion Cancellation signal delivery

    //region Side-by-side calls

    describe({
      name: 'side-by-side calls',
      children: [
        it({
          name: 'overlaps two calls of a side-by-side tool and replies to each id',
          fn: async () => {
            /**
             Order in which the handlers started and ended.
             */
            const events: string[] = [];
            /**
             Release held until the second call has started.
             */
            const releaseSlow = Promise.withResolvers<void>();
            const parallelTool: ToolEntry = defineTool({
              name: 'parallel',
              entry: {
                description: 'Runs calls side by side.',
                schema: strictArguments({ label: v.string(), },),
                runsConcurrently: true,
                handler: async (args,) => {
                  /**
                   Label distinguishing the two calls.
                   */
                  const label = String(args.label,);
                  events.push(`start:${label}`,);
                  if (label === 'slow') {
                    await releaseSlow.promise;
                    events.push('end:slow',);
                  }
                  else {
                    events.push('end:fast',);
                  }
                  return {
                    content: [{ type: 'text', text: `reply:${label}`, },],
                  };
                },
              },
            },);
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [parallelTool,],
            },);
            const { writer, lines, } = collectingWriter();

            await serve({
              server,
              input: bytesFromLines((async function* scripted(): AsyncGenerator<string> {
                yield callLine({
                  id: 'slow',
                  tool: 'parallel',
                  args: { label: 'slow', },
                },);
                yield callLine({
                  id: 'fast',
                  tool: 'parallel',
                  args: { label: 'fast', },
                },);
                releaseSlow.resolve();
              })(),),
              output: writer,
            },);

            expect(events.indexOf('start:fast',),)
              .toBeLessThan(events.indexOf('end:slow',),);
            expect(events.indexOf('end:fast',),)
              .toBeLessThan(events.indexOf('end:slow',),);
            const responses = parseResponses(lines,);
            expect(responses,).toHaveLength(2,);
            /**
             Reply text keyed by the request id each response named.
             */
            const repliesById = new Map(responses.map(function entryOf(response,) {
              return [response.id, replyOutcome(response,),] as const;
            },),);
            expect(repliesById.get('slow',),).toEqual({
              text: 'reply:slow',
              isError: false,
            },);
            expect(repliesById.get('fast',),).toEqual({
              text: 'reply:fast',
              isError: false,
            },);
          },
        },),
        it({
          name: 'keeps a default tool serial in arrival order while a side-by-side tool runs',
          fn: async () => {
            /**
             Side-by-side handler still running when a default handler starts.
             */
            const sawSideRunning: string[] = [];
            /**
             Whether two default handlers ever overlapped.
             */
            const serialOverlaps: string[] = [];
            /**
             Serial tool handler starts and ends, in order.
             */
            const serialEvents: string[] = [];
            /**
             Release for the side-by-side call, held until both default calls finish.
             */
            const releaseSide = Promise.withResolvers<void>();
            /**
             Release for the first default call.
             */
            const releaseOne = Promise.withResolvers<void>();
            /**
             Signalled when the first default call has started.
             */
            const firstDefaultStarted = Promise.withResolvers<void>();
            /**
             Signalled when the second default call has ended.
             */
            const secondDefaultEnded = Promise.withResolvers<void>();
            /**
             Whether the side-by-side handler is still awaiting its release.
             */
            const side = { running: false, };
            /**
             Whether a default handler is still awaiting its release.
             */
            const serial = { running: false, };
            const sideTool: ToolEntry = defineTool({
              name: 'side',
              entry: {
                description: 'Runs side by side.',
                schema: ANY_ARGUMENTS,
                runsConcurrently: true,
                handler: async () => {
                  side.running = true;
                  await releaseSide.promise;
                  side.running = false;
                  return { content: [{ type: 'text', text: 'reply:side', },], };
                },
              },
            },);
            const serialTool: ToolEntry = defineTool({
              name: 'serial',
              entry: {
                description: 'Runs one call at a time.',
                schema: strictArguments({ label: v.string(), },),
                handler: async (args,) => {
                  /**
                   Label distinguishing the two default calls.
                   */
                  const label = String(args.label,);
                  if (side.running)
                    sawSideRunning.push(label,);
                  if (serial.running)
                    serialOverlaps.push(label,);
                  serial.running = true;
                  serialEvents.push(`start:${label}`,);
                  if (label === 'one') {
                    firstDefaultStarted.resolve();
                    await releaseOne.promise;
                  }
                  serialEvents.push(`end:${label}`,);
                  serial.running = false;
                  if (label === 'two')
                    secondDefaultEnded.resolve();
                  return {
                    content: [{ type: 'text', text: `reply:${label}`, },],
                  };
                },
              },
            },);
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [sideTool, serialTool,],
            },);
            const { writer, lines, } = collectingWriter();

            await serve({
              server,
              input: bytesFromLines((async function* scripted(): AsyncGenerator<string> {
                yield callLine({ id: 'side', tool: 'side', },);
                yield callLine({
                  id: 'one',
                  tool: 'serial',
                  args: { label: 'one', },
                },);
                yield callLine({
                  id: 'two',
                  tool: 'serial',
                  args: { label: 'two', },
                },);
                await settleWithin({
                  promise: firstDefaultStarted.promise,
                  ms: PROBE_TIMEOUT_MS,
                },);
                releaseOne.resolve();
                await settleWithin({
                  promise: secondDefaultEnded.promise,
                  ms: PROBE_TIMEOUT_MS,
                },);
                releaseSide.resolve();
              })(),),
              output: writer,
            },);

            expect(serialOverlaps,).toEqual([],);
            expect(sawSideRunning,).toEqual(['one', 'two',],);
            expect(serialEvents,).toEqual([
              'start:one',
              'end:one',
              'start:two',
              'end:two',
            ],);
            const responses = parseResponses(lines,);
            /**
             Reply text keyed by the request id each response named.
             */
            const repliesById = new Map(responses.map(function entryOf(response,) {
              return [response.id, replyOutcome(response,),] as const;
            },),);
            expect(responses,).toHaveLength(3,);
            expect(repliesById.get('side',),).toEqual({
              text: 'reply:side',
              isError: false,
            },);
            expect(repliesById.get('one',),).toEqual({
              text: 'reply:one',
              isError: false,
            },);
            expect(repliesById.get('two',),).toEqual({
              text: 'reply:two',
              isError: false,
            },);
          },
        },),
        it({
          name: 'leaves another side-by-side call untouched when one fails',
          fn: async () => {
            const parallelTool: ToolEntry = defineTool({
              name: 'parallel',
              entry: {
                description: 'One call throws, another answers.',
                schema: strictArguments({ label: v.string(), },),
                runsConcurrently: true,
                handler: (args,): ToolCallResult => {
                  if (String(args.label,) === 'fails')
                    throw new Error('side-by-side boom',);
                  return { content: [{ type: 'text', text: 'reply:ok', },], };
                },
              },
            },);
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [parallelTool,],
            },);
            const { writer, lines, } = collectingWriter();

            await serve({
              server,
              input: stdinFromLines([
                callLine({
                  id: 'bad',
                  tool: 'parallel',
                  args: { label: 'fails', },
                },),
                callLine({
                  id: 'good',
                  tool: 'parallel',
                  args: { label: 'ok', },
                },),
              ],),
              output: writer,
            },);

            const responses = parseResponses(lines,);
            /**
             Reply outcome keyed by the request id each response named.
             */
            const repliesById = new Map(responses.map(function entryOf(response,) {
              return [response.id, replyOutcome(response,),] as const;
            },),);
            expect(responses,).toHaveLength(2,);
            expect(repliesById.get('good',),).toEqual({
              text: 'reply:ok',
              isError: false,
            },);
            expect(repliesById.get('bad',)?.isError,).toBe(true,);
            expect(repliesById.get('bad',)?.text,).toContain('side-by-side boom',);
          },
        },),
        it({
          name: 'keeps a failed side-by-side producer from touching another queue entry',
          fn: async () => {
            /**
             Frames written, in order.
             */
            const written: string[] = [];
            const queue = createSerialRequestQueue({
              write: async (frame: string,) => {
                written.push(frame,);
              },
            },);
            queue.enqueue({
              id: 1,
              concurrent: true,
              produce: () => Promise.reject(new Error('side producer failed',),),
            },);
            queue.enqueue({
              id: 2,
              concurrent: true,
              produce: () => Promise.resolve('healthy frame',),
            },);

            await queue.idle();

            expect(written,).toEqual(['healthy frame',],);
          },
        },),
        it({
          name: 'classifies only calls to a tool that asked for side-by-side calls',
          fn: async () => {
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [
                {
                  name: 'side',
                  description: 'Runs side by side.',
                  schema: ANY_ARGUMENTS,
                  runsConcurrently: true,
                  handler: () => ({ content: [], }),
                },
                {
                  name: 'serial',
                  description: 'Runs serially.',
                  schema: ANY_ARGUMENTS,
                  handler: () => ({ content: [], }),
                },
              ],
            },);
            expect(server.requestRunsConcurrently?.(
              protocolVersionRequest({
                id: 1,
                method: 'tools/call',
                params: { name: 'side', arguments: {}, },
              },),
            ),).toBe(true,);
            expect(server.requestRunsConcurrently?.(
              protocolVersionRequest({
                id: 2,
                method: 'tools/call',
                params: { name: 'serial', arguments: {}, },
              },),
            ),).toBe(false,);
            expect(server.requestRunsConcurrently?.(
              protocolVersionRequest({
                id: 3,
                method: 'tools/call',
                params: { name: 'missing', arguments: {}, },
              },),
            ),).toBe(false,);
            expect(server.requestRunsConcurrently?.(
              protocolVersionRequest({
                id: 4,
                method: 'tools/call',
                params: { name: 42, arguments: {}, },
              },),
            ),).toBe(false,);
            expect(server.requestRunsConcurrently?.(
              protocolVersionRequest({ id: 5, method: 'tools/list', },),
            ),).toBe(false,);
          },
        },),
      ],
    },),
    //endregion Side-by-side calls
  ],
},);
