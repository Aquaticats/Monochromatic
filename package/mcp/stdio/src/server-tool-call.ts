// Dispatches tools/call requests to registered tool handlers.

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';

import {
  JSON_RPC_INVALID_PARAMS,
  type JsonRpcOutbound,
  type JsonRpcRequest,
} from './json-rpc.ts';

import type {
  ToolCallResult,
  ToolHandler,
} from './protocol-tool.ts';

import type {
  Implementation,
  RequestMeta,
} from './protocol-meta.ts';

import { isPlainObject, } from './plain-object.ts';

import { buildToolCallResult, } from './server-result.ts';
import {
  respondError,
  respondSuccess,
} from './server-response.ts';
import type { RegisteredTool, } from './server-types.ts';
import {
  TOOL_ARGUMENTS_VALID,
  validateToolArguments,
} from './tool-schema.ts';

//region Logging

/**
 Logger for this module, re-tagged with the enclosing function name at each
 site.
 */
const toolCallLogger = tagged({
  l: diagnosticLogger,
  tag: 'tool-call',
},);

//endregion Logging

/**
 Narrows untrusted request `_meta` to the keyed-object shape a handler receives.
 
 @param value - Raw `params._meta` value from the request.
 
 @returns `true` when the value is a plain object that can carry metadata keys.
 
 @example
 ```ts
 isRequestMeta({ 'io.modelcontextprotocol/protocolVersion': '2026-07-28' });
 // true
 ```
 */
function isRequestMeta(value: unknown,): value is RequestMeta {
  return isPlainObject(value,);
}

/**
 Invokes a tool handler with only the optional arguments its entry asked for.

 @param handler - Registered tool handler

 @param toolArgs - Validated argument object from the request

 @param requestMeta - Request `_meta`, present only when the entry asks for it

 @param signal - Cancellation signal, present only when the entry asks for it

 @returns Handler result

 @example
 ```ts
 await invokeToolHandler({
   handler: async () => ({ content: [], }),
   toolArgs: {},
 });
 ```
 */
async function invokeToolHandler(
  {
    handler,
    toolArgs,
    requestMeta,
    signal,
  }: {
    readonly handler: ToolHandler;
    readonly toolArgs: Readonly<Record<string, unknown>>;
    readonly requestMeta?: RequestMeta;
    readonly signal?: AbortSignal;
  },
): Promise<ToolCallResult> {
  if ((signal !== undefined) && (requestMeta !== undefined))
    return await handler(
      toolArgs,
      requestMeta,
      signal,
    );
  if (signal !== undefined)
    return await handler(
      toolArgs,
      undefined,
      signal,
    );
  if (requestMeta !== undefined)
    return await handler(
      toolArgs,
      requestMeta,
    );
  return await handler(toolArgs,);
}

/**
 Dispatches a `tools/call` request to the registered handler.
 Validates tool name and arguments from untrusted client input before dispatch.
 
 @param toolMap - Immutable map of registered tools keyed by name.
 
 @param request - Request containing tool `name` and `arguments` in `params`.
 
 @param serverInfo - Identity stamped into result metadata.
 
 @param signal - Cancellation signal owned by the transport, passed only to a tool that asked for it.
 
 @returns Tool result wrapped in a JSON-RPC response via {@link respondSuccess}, or an error via {@link respondError} if the tool is unknown.
 
 @example
 ```ts
 const response = await handleToolCall({
   toolMap,
   request: { jsonrpc: '2.0', id: 1, method: 'tools/call', params: { name: 'get_diagnostics' } },
   serverInfo: { name: 'demo', version: '0.1.0' },
 });
 ```
 */
export async function handleToolCall(
  {
    toolMap,
    request,
    serverInfo,
    signal,
  }: {
    readonly toolMap: ReadonlyMap<string, RegisteredTool>;
    readonly request: JsonRpcRequest;
    readonly serverInfo: Implementation;
    readonly signal?: AbortSignal;
  },
): Promise<JsonRpcOutbound> {
  /**
   Echoed back in the response so the client can correlate the call with the result.
   */
  const {
    id,
    params,
  } = request;

  /**
   Tool name extracted from untrusted params; `undefined` triggers an invalid-params error below.
   */
  const toolName = ((typeof params?.name) === 'string') ? params.name : undefined;
  if (toolName === undefined) {
    return respondError({
      id,
      code: JSON_RPC_INVALID_PARAMS,
      message: 'Missing or non-string tool name in tools/call',
    },);
  }

  /**
   Raw `arguments` value from params, validated below before being handed to the tool.
   */
  const rawArgs = params?.arguments;
  // A null, array, or primitive `arguments` value is a malformed call, not an empty one:
  // silently substituting `{}` would run the tool with every argument missing and report
  // the resulting failure as if the caller had asked for it.
  if ((rawArgs !== undefined)
    && ((rawArgs === null)
      || ((typeof rawArgs) !== 'object')
      || Array.isArray(rawArgs,))) {
    return respondError({
      id,
      code: JSON_RPC_INVALID_PARAMS,
      message: `Arguments for tool "${toolName}" must be a JSON object when present`,
    },);
  }
  /**
   Validated argument bag; empty when the client sent no `arguments` at all.
   */
  const toolArgs: Record<string, unknown> = (rawArgs === undefined)
    ? {}
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- narrowed from unknown to non-array, non-null object by the guard above
    : (rawArgs as Record<string, unknown>);

  /**
   Tool entry resolved from the registry; `undefined` means the client requested an unknown tool.
   */
  const registered = toolMap.get(toolName,);
  if (registered === undefined) {
    return respondError({
      id,
      code: JSON_RPC_INVALID_PARAMS,
      message: `Unknown tool: ${toolName}`,
    },);
  }

  /**
   Verdict from the same schema advertised for this tool.
   */
  const validation = validateToolArguments({
    schema: registered.schema,
    args: toolArgs,
  },);
  // Arguments contradicting the advertised schema are a caller error, so they answer with
  // invalid-params rather than reaching the handler and failing partway through its work.
  if (validation !== TOOL_ARGUMENTS_VALID) {
    return respondError({
      id,
      code: JSON_RPC_INVALID_PARAMS,
      message: `Invalid arguments for tool "${toolName}": ${validation}`,
    },);
  }

  /**
   Whether this tool asks to receive the calling request's `_meta` as a second argument.
   */
  const receivesRequestMeta = registered.receivesRequestMeta === true;
  /**
   Raw request `_meta` before the keyed-object guard below.
   */
  const rawRequestMeta = request.params
    ?._meta;
  /**
   Validated request `_meta`, present only when the client sent an object.
   */
  const requestMeta = isRequestMeta(rawRequestMeta,) ? rawRequestMeta : undefined;
  if (receivesRequestMeta && (requestMeta === undefined)) {
    return respondError({
      id,
      code: JSON_RPC_INVALID_PARAMS,
      message: `Request metadata for tool "${toolName}" must be a JSON object`,
    },);
  }

  /**
   Whether this tool asks to be told when its running call is cancelled.
   */
  const receivesAbortSignal = registered.receivesAbortSignal === true;
  /**
   Signal handed to a handler that asked for one; an unaborted signal keeps a
   direct `handleMessage` call well-formed when no transport cancellation exists.
   */
  const abortSignal = receivesAbortSignal
    ? (signal ?? new AbortController().signal)
    : undefined;

  // Deliberate catch-and-return: a failure originating inside a tool belongs in the result
  // with `isError` set, not in a JSON-RPC error response. A protocol error hides the failure
  // from the model, which then cannot see what went wrong and correct its next call.
  try {
    /**
     Tool handler output, wrapped below into a JSON-RPC success response.
     */
    const result: ToolCallResult = await invokeToolHandler({
      handler: registered.handler,
      toolArgs,
      ...((receivesRequestMeta && (requestMeta !== undefined)) ? { requestMeta, } : {}),
      ...((abortSignal === undefined) ? {} : { signal: abortSignal, }),
    },);
    return respondSuccess({
      id,
      result: buildToolCallResult({
        result,
        serverInfo,
      },),
    },);
  }
  catch (error: unknown) {
    /**
     Human-readable error text; falls back to `String(error)` when the thrown value is not an `Error`.
     */
    const message = caughtValueText(error,);
    tagged({
      tag: handleToolCall.name,
      l: toolCallLogger,
    },)
      .error(`tool "${toolName}" threw: ${message}`,);
    return respondSuccess({
      id,
      result: buildToolCallResult({
        result: {
          content: [{
            type: 'text',
            text: `Tool execution failed: ${message}`,
          },],
          isError: true,
        },
        serverInfo,
      },),
    },);
  }
}
