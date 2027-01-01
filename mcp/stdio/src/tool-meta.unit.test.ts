/**
 Cases for a tool's definition `_meta` in `tools/list` and opt-in request `_meta` delivery
 to a `tools/call` handler.
 
 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import * as v from 'valibot';

import {
  createMcpServer,
  defineTool,
  isJsonRpcMessage,
  isPlainObject,
  JSON_RPC_INVALID_PARAMS,
  type JsonRpcErrorResponse,
  type JsonRpcInbound,
  type JsonRpcResponse,
  META_PROTOCOL_VERSION,
  PROTOCOL_VERSION,
  protocolVersionRequest,
  type RequestMeta,
  registerTools,
  strictArguments,
  type ToolEntry,
  type ToolMeta,
} from '@monochromatic-dev/mcp-stdio';

//region Fixtures

/** Permissive argument schema for tools whose cases exercise metadata delivery. */
const ANY_ARGUMENTS = v.object({},);

/** Identity every server in this file reports. */
const SERVER_IDENTITY = { name: 'srv', version: '0.1.0', };

/** Tool call identifier sent through request `_meta`, resembling a Claude Code call id. */
const TOOL_USE_ID = 'toolu_01TestToolUse';

/** Progress token sent alongside the tool use id. */
const PROGRESS_TOKEN = 'progress-token-1';

/**
 Made-up boundary value for oversized `_meta` payloads; exercises delivery without a
 shipped size limit.
 */
const LARGE_META_VALUE = 'x'.repeat(1_024 * 1_024,);

/**
 Made-up boundary text with JSON delimiters, escapes, a newline, and Unicode line separators;
 tests that serialization keeps values intact.
 */
const HOSTILE_TEXT = 'quote" backslash\\ newline\n tab\t </script> \u2028\u2029';

/**
 Names a tool may use for `_meta` cases.
 */
const ADVISOR_TOOL_NAME = 'advisor';

//endregion Fixtures

//region Helpers

/**
 Parses JSON text that must become a plain object.

 @param text - JSON text written by a test

 @returns parsed keyed object

 @example
 ```ts
 parseObject('{"a":1}');
 ```
 */
function parseObject(text: string,): Record<string, unknown> {
  const parsed: unknown = JSON.parse(text,);
  if (!isPlainObject(parsed,))
    throw new Error('test fixture JSON did not parse to an object',);
  return parsed;
}

/**
 Parses an inbound request line the way the stdio transport does.

 @param text - JSON-RPC request text

 @returns validated inbound message

 @example
 ```ts
 parseRequest('{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{}}');
 ```
 */
function parseRequest(text: string,): JsonRpcInbound {
  const parsed: unknown = JSON.parse(text,);
  if (!isJsonRpcMessage(parsed,))
    throw new Error('test fixture JSON did not parse to a JSON-RPC message',);
  return parsed;
}

/**
 Reads the tool entries out of a `tools/list` result after a JSON round trip.

 @param result - Serialized and reparsed `tools/list` result

 @returns tool entries as keyed objects

 @example
 ```ts
 await listedTools(result);
 ```
 */
function listedTools(result: unknown,): readonly Record<string, unknown>[] {
  if (!isPlainObject(result,))
    throw new Error('tools/list result is not an object',);
  const { tools, } = result;
  if (!Array.isArray(tools,))
    throw new Error('tools/list result carries no tools array',);
  return tools.map(function asObject(tool,) {
    if (!isPlainObject(tool,))
      throw new Error('tools/list entry is not an object',);
    return tool;
  },);
}

/**
 Builds a tool entry carrying a raw `_meta` value from plain JavaScript.

 @param rawMeta - Value a JavaScript caller could pass as `_meta`

 @returns entry whose `_meta` bypasses the declared type on purpose

 @example
 ```ts
 entryWithRawMeta(null);
 ```
 */
function entryWithRawMeta(rawMeta: unknown,): ToolEntry {
  return {
    name: 'bad-meta',
    description: 'Declares a non-object _meta.',
    schema: ANY_ARGUMENTS,
    _meta: rawMeta as ToolMeta,
    handler: () => ({ content: [], }),
  };
}

//endregion Helpers

await describe({
  name: '',
  children: [
    //region Tool definition _meta: returned with the tool by tools/list

    describe({
      name: 'tool definition _meta',
      children: [
        it({
          name: 'returns a tool\'s _meta alongside the tool in tools/list',
          fn: async () => {
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [
                defineTool({
                  name: ADVISOR_TOOL_NAME,
                  entry: {
                    description: 'Reviews the current conversation.',
                    schema: strictArguments({},),
                    _meta: { 'anthropic/alwaysLoad': true, },
                    handler: () => ({ content: [], }),
                  },
                },),
              ],
            },);
            const response = await server.handleMessage(
              protocolVersionRequest({ id: 1, method: 'tools/list', },),
            ) as JsonRpcResponse;
            const tools = listedTools(response.result,);
            expect(tools,).toHaveLength(1,);
            expect(tools[0]?._meta,).toEqual({ 'anthropic/alwaysLoad': true, },);
          },
        },),
        it({
          name: 'omits _meta when the tool declares none',
          fn: async () => {
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [{
                name: 'plain',
                description: 'Declares no _meta.',
                schema: ANY_ARGUMENTS,
                handler: () => ({ content: [], }),
              },],
            },);
            const response = await server.handleMessage(
              protocolVersionRequest({ id: 2, method: 'tools/list', },),
            ) as JsonRpcResponse;
            const tools = listedTools(response.result,);
            expect(Object.hasOwn(tools[0] ?? {}, '_meta',),).toBe(false,);
          },
        },),
        it({
          name: 'keeps hostile keys and escapes intact through tools/list serialization',
          fn: async () => {
            const hostileMeta = parseObject(
              `{"__proto__":{"polluted":true},"constructor":"constructor value","text":${
                JSON.stringify(HOSTILE_TEXT,)
              }}`,
            );
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [{
                name: 'hostile-meta',
                description: 'Carries hostile metadata keys.',
                schema: ANY_ARGUMENTS,
                _meta: hostileMeta,
                handler: () => ({ content: [], }),
              },],
            },);
            const response = await server.handleMessage(
              protocolVersionRequest({ id: 3, method: 'tools/list', },),
            ) as JsonRpcResponse;
            const roundTripped = parseObject(JSON.stringify(response.result,),);
            const tools = listedTools(roundTripped,);
            const listedMeta = tools[0]?._meta;
            if (!isPlainObject(listedMeta,))
              throw new Error('tools/list dropped the tool _meta object',);
            expect(Object.hasOwn(listedMeta, '__proto__',),).toBe(true,);
            expect(
              Object.getOwnPropertyDescriptor(listedMeta, '__proto__',)?.value,
            ).toEqual({ polluted: true, },);
            expect(Object.hasOwn(listedMeta, 'constructor',),).toBe(true,);
            expect(
              Object.getOwnPropertyDescriptor(listedMeta, 'constructor',)?.value,
            ).toBe('constructor value',);
            expect(listedMeta.text,).toBe(HOSTILE_TEXT,);
            const unrelated: Record<string, unknown> = {};
            expect(unrelated.polluted,).toBeUndefined();
          },
        },),
        it({
          name: 'returns an oversized tool _meta unchanged in tools/list',
          fn: async () => {
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [{
                name: 'large-meta',
                description: 'Carries an oversized metadata value.',
                schema: ANY_ARGUMENTS,
                _meta: { payload: LARGE_META_VALUE, },
                handler: () => ({ content: [], }),
              },],
            },);
            const response = await server.handleMessage(
              protocolVersionRequest({ id: 4, method: 'tools/list', },),
            ) as JsonRpcResponse;
            const tools = listedTools(response.result,);
            const listedMeta = tools[0]?._meta;
            if (!isPlainObject(listedMeta,))
              throw new Error('tools/list dropped the tool _meta object',);
            expect(listedMeta.payload,).toBe(LARGE_META_VALUE,);
          },
        },),
        it({
          name: 'refuses a tool whose _meta is not a JSON object',
          fn: async () => {
            const hostileValues: readonly unknown[] = [null, [], 'text', 42, true,];
            for (const hostileValue of hostileValues) {
              expect(
                () => registerTools({ tools: [entryWithRawMeta(hostileValue,),], },),
              ).toThrow('_meta',);
            }
          },
        },),
      ],
    },),

    //endregion Tool definition _meta

    //region Request _meta delivery: only tools that ask receive it beside their arguments

    describe({
      name: 'request _meta delivery',
      children: [
        it({
          name: 'delivers request _meta with claudecode/toolUseId and progressToken to a handler that asks',
          fn: async () => {
            const received: {
              readonly args: Readonly<Record<string, unknown>>;
              readonly requestMeta?: RequestMeta;
            }[] = [];
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [
                defineTool({
                  name: ADVISOR_TOOL_NAME,
                  entry: {
                    description: 'Records request metadata.',
                    schema: strictArguments({ question: v.optional(v.string(),), },),
                    receivesRequestMeta: true,
                    handler: (args, requestMeta,) => {
                      received.push({
                        args,
                        ...((requestMeta === undefined) ? {} : { requestMeta, }),
                      });
                      return { content: [{ type: 'text', text: 'ok', },], };
                    },
                  },
                },),
              ],
            },);
            const requestMeta: RequestMeta = {
              [META_PROTOCOL_VERSION]: PROTOCOL_VERSION,
              'claudecode/toolUseId': TOOL_USE_ID,
              progressToken: PROGRESS_TOKEN,
            };
            const response = await server.handleMessage({
              jsonrpc: '2.0',
              id: 5,
              method: 'tools/call',
              params: {
                name: ADVISOR_TOOL_NAME,
                arguments: { question: 'Why?', },
                _meta: requestMeta,
              },
            },) as JsonRpcResponse;
            expect(received,).toHaveLength(1,);
            expect(received[0]?.args,).toEqual({ question: 'Why?', },);
            expect(received[0]?.requestMeta,).toEqual(requestMeta,);
            expect((response.result as { content: unknown; }).content,).toEqual([
              { type: 'text', text: 'ok', },
            ],);
          },
        },),
        it({
          name: 'passes only validated arguments to a handler that did not ask for request _meta',
          fn: async () => {
            const received: {
              readonly args: unknown;
              readonly extra: readonly unknown[];
            }[] = [];
            const plainTool: ToolEntry = {
              name: 'plain',
              description: 'Records what it receives.',
              schema: strictArguments({ text: v.string(), },),
              handler: (...values: unknown[]) => {
                const [args, ...extra] = values;
                received.push({ args, extra, });
                return { content: [], };
              },
            };
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [plainTool,],
            },);
            await server.handleMessage({
              jsonrpc: '2.0',
              id: 6,
              method: 'tools/call',
              params: {
                name: 'plain',
                arguments: { text: 'hello', },
                _meta: {
                  [META_PROTOCOL_VERSION]: PROTOCOL_VERSION,
                  'claudecode/toolUseId': TOOL_USE_ID,
                  progressToken: PROGRESS_TOKEN,
                },
              },
            },);
            expect(received,).toEqual([
              { args: { text: 'hello', }, extra: [], },
            ],);
          },
        },),
        it({
          name: 'refuses non-object request _meta for a handler that asks for it',
          fn: async () => {
            const calls: unknown[] = [];
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [{
                name: ADVISOR_TOOL_NAME,
                description: 'Records calls.',
                schema: ANY_ARGUMENTS,
                receivesRequestMeta: true,
                handler: () => {
                  calls.push('ran',);
                  return { content: [], };
                },
              },],
            },);
            const hostileMetas: readonly unknown[] = [null, [], 'text', 42, true,];
            const responses = await Promise.all(hostileMetas.map(function send(hostileMeta,) {
              return server.handleMessage({
                jsonrpc: '2.0',
                id: 7,
                method: 'tools/call',
                params: {
                  name: ADVISOR_TOOL_NAME,
                  arguments: {},
                  _meta: hostileMeta,
                },
              },);
            },),);
            for (const response of responses) {
              const errorResponse = response as JsonRpcErrorResponse;
              expect(errorResponse.error.code,).toBe(JSON_RPC_INVALID_PARAMS,);
            }
            expect(calls,).toEqual([],);
          },
        },),
        it({
          name: 'delivers __proto__, constructor, and escaped text from request _meta without pollution',
          fn: async () => {
            const receivedMetas: RequestMeta[] = [];
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [{
                name: 'inspect',
                description: 'Records request metadata.',
                schema: ANY_ARGUMENTS,
                receivesRequestMeta: true,
                handler: (_args, requestMeta,) => {
                  if (requestMeta === undefined)
                    throw new Error('handler received no request metadata',);
                  receivedMetas.push(requestMeta,);
                  return { content: [], };
                },
              },],
            },);
            const hostileMetaText = `{"${
              META_PROTOCOL_VERSION
            }":${JSON.stringify(PROTOCOL_VERSION,)},"__proto__":{"polluted":true},"constructor":"constructor value","text":${
              JSON.stringify(HOSTILE_TEXT,)
            }}`;
            const request = parseRequest(
              `{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"inspect","arguments":{},"_meta":${hostileMetaText}}}`,
            );
            await server.handleMessage(request,);
            const [received,] = receivedMetas;
            if (received === undefined)
              throw new Error('handler did not receive request metadata',);
            expect(Object.hasOwn(received, '__proto__',),).toBe(true,);
            expect(
              Object.getOwnPropertyDescriptor(received, '__proto__',)?.value,
            ).toEqual({ polluted: true, },);
            expect(Object.hasOwn(received, 'constructor',),).toBe(true,);
            expect(
              Object.getOwnPropertyDescriptor(received, 'constructor',)?.value,
            ).toBe('constructor value',);
            expect(received.text,).toBe(HOSTILE_TEXT,);
            const unrelated: Record<string, unknown> = {};
            expect(unrelated.polluted,).toBeUndefined();
          },
        },),
        it({
          name: 'delivers an oversized request _meta object unchanged',
          fn: async () => {
            const receivedMetas: RequestMeta[] = [];
            const server = createMcpServer({
              config: SERVER_IDENTITY,
              tools: [{
                name: 'large-request-meta',
                description: 'Records request metadata.',
                schema: ANY_ARGUMENTS,
                receivesRequestMeta: true,
                handler: (_args, requestMeta,) => {
                  if (requestMeta === undefined)
                    throw new Error('handler received no request metadata',);
                  receivedMetas.push(requestMeta,);
                  return { content: [], };
                },
              },],
            },);
            await server.handleMessage({
              jsonrpc: '2.0',
              id: 9,
              method: 'tools/call',
              params: {
                name: 'large-request-meta',
                arguments: {},
                _meta: {
                  [META_PROTOCOL_VERSION]: PROTOCOL_VERSION,
                  payload: LARGE_META_VALUE,
                },
              },
            },);
            const [received,] = receivedMetas;
            expect(received?.payload,).toBe(LARGE_META_VALUE,);
          },
        },),
      ],
    },),
    //endregion Request _meta delivery
  ],
},);
