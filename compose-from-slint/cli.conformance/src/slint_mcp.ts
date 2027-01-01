/**
 The small JSON-RPC client the bench speaks to `slint-viewer`'s MCP server over loopback: a free port, one
 request call, one tool call and one screenshot answer.
 */

import {
  createServer,
} from 'node:net';

/**
 How long one MCP request may take, in milliseconds.
 */
const MCP_REQUEST_LIMIT_MS = 10_000;

/**
 One JSON-RPC answer from the viewer's MCP server.
 */
type JsonRpcAnswer = {
  /**
   Successful result payload, when present.
   */
  readonly result?: unknown;
  /**
   JSON-RPC error payload, when present.
   */
  readonly error?: unknown;
};

/**
 Picks a free loopback port for one viewer's MCP server.

 @returns the port number

 @example
 ```ts
 await freePort();
 ```
 */
export async function freePort(): Promise<number> {
  // oxlint-disable-next-line promise/avoid-new -- bridges node:net listen and close callbacks, resolving once per port
  return await new Promise(function reserve(
    resolve,
    reject,
  ) {
    /**
     Temporary server that finds a free port.
     */
    const server = createServer();
    server.once(
      'error',
      reject,
    );
    server.listen(
      0,
      '127.0.0.1',
      function onListening() {
      /**
       Bound loopback address.
       */
        const address = server.address();
      /**
       The picked port, or zero when the address is not an object.
       */
        const port = ((typeof address) === 'object') && (address !== null) ? address.port : 0;
        server.close(function afterClose() {
          resolve(port,);
        },);
      },
    );
  },);
}

/**
 Calls one MCP method over HTTP on loopback.

 @param port - the viewer's MCP port

 @param method - JSON-RPC method

 @param params - method parameters

 @param id - request number

 @returns the answer's result

 @throws Error when the server refuses or cannot be reached

 @example
 ```ts
 await mcpCall({ port, method: 'tools/list', params: {}, id: 1 });
 ```
 */
export async function mcpCall({
  port,
  method,
  params,
  id,
}: {
  readonly port: number;
  readonly method: string;
  readonly params: unknown;
  readonly id: number;
},): Promise<unknown> {
  /**
   HTTP answer from the viewer's MCP server.
   */
  const response = await fetch(
    `http://127.0.0.1:${String(port)}/mcp`,
    {
      method: 'POST',
      headers: { 'content-type': 'application/json', },
      body: JSON.stringify({
        jsonrpc: '2.0',
        id,
        method,
        params,
      },),
      signal: AbortSignal.timeout(MCP_REQUEST_LIMIT_MS,),
    },
  );
  if (!response.ok) {
    throw new Error(`MCP answered HTTP ${String(response.status)}`,);
  }
  /* oxlint-disable typescript/no-unsafe-type-assertion -- fetch response.json() returns any; the viewer's JSON-RPC answer shape is fixed by its MCP server. */
  /**
   Parsed JSON-RPC answer.
   */
  const body = await response.json() as JsonRpcAnswer;
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  if (body.error !== undefined) {
    throw new Error(`MCP error: ${JSON.stringify(body.error,)}`,);
  }
  return body.result;
}

/**
 Calls one MCP tool and returns its first text content, parsed as JSON when it looks like JSON.

 @param port - the viewer's MCP port

 @param name - tool name

 @param args - tool arguments

 @param id - request number

 @returns the tool's text or its parsed JSON

 @throws Error when the tool reported an error

 @example
 ```ts
 await callTool({ port, name: 'list_windows', args: {}, id: 2 });
 ```
 */
export async function callTool({
  port,
  name,
  args,
  id,
}: {
  readonly port: number;
  readonly name: string;
  readonly args: Record<string, unknown>;
  readonly id: number;
},): Promise<unknown> {
  /* oxlint-disable typescript/no-unsafe-type-assertion -- mcpCall returns unknown; the viewer's tools/call answer shape is fixed by its MCP server. */
  /**
   Raw tools/call result with its content parts.
   */
  const result = await mcpCall({
    port,
    method: 'tools/call',
    params: {
      name,
      arguments: args,
    },
    id,
  },) as {
    readonly content?: readonly {
      readonly type: string;
      readonly text?: string;
      readonly data?: string
    }[];
    readonly isError?: boolean;
  };
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  /**
   First text content part, or an empty string when absent.
   */
  const text = result.content
    ?.find(function isText(part,) {
      return part.type === 'text';
    },)
    ?.text
    ?? '';
  if (result.isError === true) {
    throw new Error(`${name} failed: ${text}`,);
  }
  /**
   Text with surrounding whitespace removed.
   */
  const trimmed = text.trim();
  if (trimmed.startsWith('{',) || trimmed.startsWith('[',)) {
    return JSON.parse(trimmed,) as unknown;
  }
  return text;
}

/**
 Reads one screenshot tool answer's base64 PNG bytes.

 @param port - viewer MCP port

 @param args - screenshot arguments

 @param id - request number

 @returns PNG bytes

 @throws Error when the answer carried no image

 @example
 ```ts
 await screenshotPng({ port, args: { windowHandle }, id: 6 });
 ```
 */
export async function screenshotPng({
  port,
  args,
  id,
}: {
  readonly port: number;
  readonly args: Record<string, unknown>;
  readonly id: number;
},): Promise<Buffer> {
  /* oxlint-disable typescript/no-unsafe-type-assertion -- mcpCall returns unknown; the viewer's screenshot answer shape is fixed by its MCP server. */
  /**
   Raw take_screenshot result with its content parts.
   */
  const result = await mcpCall({
    port,
    method: 'tools/call',
    params: {
      name: 'take_screenshot',
      arguments: args,
    },
    id,
  },) as {
    readonly content?: readonly {
      readonly type: string;
      readonly data?: string
    }[];
  };
  /* oxlint-enable typescript/no-unsafe-type-assertion */
  /**
   First image content part, when present.
   */
  const image = result.content
    ?.find(function isImage(part,) {
      return (part.type === 'image') && (part.data !== undefined);
    },);
  if (image?.data === undefined) {
    throw new Error('take_screenshot returned no image',);
  }
  return Buffer.from(
    image.data,
    'base64',
  );
}
