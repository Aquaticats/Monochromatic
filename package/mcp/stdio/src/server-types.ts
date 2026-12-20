// Type definitions for MCP server configuration, tool entries, the server handle,
// and the dispatch sentinel that distinguishes "no reply" from a real outbound message.

import type {
  CacheHint,
  ResourceDescriptor,
  ServerCapabilities,
} from './protocol.ts';

import type {
  ResourceContents,
  ToolAnnotations,
  ToolDefinition,
  ToolHandler,
  ToolMeta,
  ToolOutputSchema,
} from './protocol-tool.ts';

import type { ResourceNotFoundError, } from './server-resource-error.ts';
import type { ToolArgumentsSchema, } from './tool-schema.ts';

import type {
  JsonRpcInbound,
  JsonRpcOutbound,
} from './json-rpc.ts';

//region Dispatch outcome: outbound reply or the no-reply sentinel

/**
 Sentinel returned from message dispatch when an inbound notification yields no reply.
 A unique `Symbol` rather than `undefined`/`null`: notifications are a real protocol state
 ("handled, nothing to send"), distinct from any value the transport could mistake for a reply.
 */
export const NO_RESPONSE: unique symbol = Symbol('MCP notification produced no response message',);

/**
 Outcome of dispatching one inbound message: either an outbound JSON-RPC reply,
 or {@link NO_RESPONSE} when the message was a notification expecting no reply.
 */
export type DispatchResult = JsonRpcOutbound | typeof NO_RESPONSE;

//endregion

//region Tool entry: pairs a name with its options for immutable registration

/**
 Named tool entry passed to {@link createMcpServer}.
 Produced by {@link defineTool} to ensure consistent defaults.
 
 @example
 ```ts
 import { type ToolEntry, strictArguments, } from '\@monochromatic-dev/mcp-stdio';

 const entry: ToolEntry = {
   name: 'ping',
   description: 'Returns pong.',
   schema: strictArguments({}),
   handler: async () => ({ content: [{ type: 'text', text: 'pong' }] }),
 };
 ```
 */
export type ToolEntry = {
  readonly name: string;
  readonly title?: string;
  readonly description: string;
  readonly schema: ToolArgumentsSchema;
  readonly outputSchema?: ToolOutputSchema;
  readonly annotations?: ToolAnnotations;
  readonly _meta?: ToolMeta;
  readonly receivesRequestMeta?: boolean;
  readonly receivesAbortSignal?: boolean;
  readonly runsConcurrently?: boolean;
  readonly handler: ToolHandler;
};

//endregion

//region Registered tool: internal representation after normalization

/**
 Registered tool combining its wire-format definition with the runtime handler.
 Created internally from {@link ToolEntry} during server construction.
 
 @example
 ```ts
 import { type RegisteredTool, strictArguments, } from '\@monochromatic-dev/mcp-stdio';

 const tool: RegisteredTool = {
   definition: { name: 'ping', description: 'Returns pong.', inputSchema: { type: 'object' } },
   handler: async () => ({ content: [{ type: 'text', text: 'pong' }] }),
   schema: strictArguments({}),
 };
 ```
 */
export type RegisteredTool = {
  readonly definition: ToolDefinition;
  readonly handler: ToolHandler;

  /**
   Schema the definition was derived from, reused to gate each call against exactly what
   was advertised.
   */
  readonly schema: ToolArgumentsSchema;

  /**
   Whether the handler asks to receive the calling request's `_meta`.
   */
  readonly receivesRequestMeta?: boolean;

  /**
   Whether the handler asks to receive its call's cancellation signal.
   */
  readonly receivesAbortSignal?: boolean;

  /**
   Whether this tool asks for its calls to start on arrival and run side by side.
   */
  readonly runsConcurrently?: boolean;
};

//endregion

//region Resource provider: optional dynamic resource surface

/**
 Provider answering `resources/list` and `resources/read` for one server.
 `read` throws {@link ResourceNotFoundError} for unknown URIs so the dispatcher reports
 them as invalid parameters instead of smuggling absence through a nullable return.
 Every other throw is a server-side failure the dispatcher reports as an internal error.
 
 @example
 ```ts
 const provider: ResourceProvider = {
   list: () => [{ uri: 'search-fetch://response/abc', name: 'full response' }],
   read: async (uri) => ({ uri, text: 'full response text' }),
 };
 ```
 */
export type ResourceProvider = {
  /**
   Lists every currently readable resource.
   */
  readonly list: () => readonly ResourceDescriptor[] | Promise<readonly ResourceDescriptor[]>;
  /**
   Reads one resource by URI.
   */
  readonly read: (uri: string) => Promise<ResourceContents>;
};

//endregion

//region Server configuration: identity and discovery payload

/**
 Configuration for creating an MCP server.
 `instructions` reaches the model as natural-language guidance about this server,
 so it should explain what tool descriptions cannot rather than repeat them.
 Both cache hints default to {@link DEFAULT_CACHE_HINT}.
 
 @example
 ```ts
 const config: McpServerConfig = {
   name: 'my-server',
   version: '1.0.0',
   instructions: 'Prefer list_vms before acting on a VM by name.',
 };
 ```
 */
export type McpServerConfig = {
  readonly name: string;
  readonly version: string;
  readonly title?: string;
  readonly instructions?: string;
  readonly capabilities?: ServerCapabilities;
  readonly discoverCache?: CacheHint;
  readonly toolsCache?: CacheHint;
  /**
   Freshness hint for `resources/list` and `resources/read` payloads.
   */
  readonly resourcesCache?: CacheHint;
};

//endregion

//region Server handle: returned by createMcpServer

/**
 Options for dispatching one inbound message.
 */
export type DispatchOptions = {
  /**
   Cancellation signal for a running tool that asked to receive one.
   */
  readonly signal?: AbortSignal;
};

/**
 Immutable MCP server handle exposing only the message dispatch function.
 Created by {@link createMcpServer} and consumed by {@link serve}.
 
 @example
 ```ts
 const server: McpServerHandle = createMcpServer({ config, tools });
 const response = await server.handleMessage(inboundMessage);
 ```
 */
export type McpServerHandle = {
  readonly handleMessage: (
    message: JsonRpcInbound,
    options?: DispatchOptions,
  ) => DispatchResult | Promise<DispatchResult>;

  /**
   Reports whether this message calls a tool that asked for side-by-side calls.
   @param message - Inbound message to classify
   @returns `true` only for a `tools/call` naming a tool with `runsConcurrently`
   */
  readonly requestRunsConcurrently?: (message: JsonRpcInbound,) => boolean;
};

//endregion
