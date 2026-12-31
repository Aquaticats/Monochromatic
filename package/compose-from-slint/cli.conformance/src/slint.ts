/**
 The Slint side of the bench: starts one headless nested Wayland compositor per drawing, runs `slint-viewer`
 inside it with the MCP server on, and reads back the element tree, its accessibility facts, and its picture.
 Numbers and pictures both come from the one viewer run, with the same font file the example imports.
 */

import {
  spawn,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  mkdir,
  writeFile,
} from 'node:fs/promises';
import {
  createServer,
} from 'node:net';
import {
  join,
} from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

import {
  normalizeRole,
} from './compare.ts';
import type {
  ElementMeasurement,
  SideMeasurement,
} from './measurement.ts';
import type {
  Variant,
} from './variants.ts';

/** How long one viewer may take to answer its first MCP request, in milliseconds. */
const MCP_START_LIMIT_MS = 30_000;

/** How long one MCP request may take, in milliseconds. */
const MCP_REQUEST_LIMIT_MS = 10_000;

/** How long a started session is given to end before it is killed outright, in milliseconds. */
const SESSION_STOP_LIMIT_MS = 2_000;

/**
 One JSON-RPC answer from the viewer's MCP server.
 */
type JsonRpcAnswer = {
  readonly result?: unknown;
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
async function freePort(): Promise<number> {
  return await new Promise(function reserve(resolve, reject) {
    const server = createServer();
    server.once('error', reject,);
    server.listen(0, '127.0.0.1', () => {
      const address = server.address();
      const port = typeof address === 'object' && address !== null ? address.port : 0;
      server.close(() => {
        resolve(port,);
      },);
    },);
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
 await mcpCall(port, 'tools/list', {}, 1);
 ```
 */
async function mcpCall(
  port: number,
  method: string,
  params: unknown,
  id: number,
): Promise<unknown> {
  const response = await fetch(`http://127.0.0.1:${String(port)}/mcp`, {
    method: 'POST',
    headers: { 'content-type': 'application/json', },
    body: JSON.stringify({ jsonrpc: '2.0', id, method, params, },),
    signal: AbortSignal.timeout(MCP_REQUEST_LIMIT_MS,),
  },);
  if (!response.ok) {
    throw new Error(`MCP answered HTTP ${String(response.status)}`,);
  }
  const body = await response.json() as JsonRpcAnswer;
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
 await callTool(port, 'list_windows', {}, 2);
 ```
 */
async function callTool(
  port: number,
  name: string,
  args: Record<string, unknown>,
  id: number,
): Promise<unknown> {
  const result = await mcpCall(port, 'tools/call', { name, arguments: args, }, id,) as {
    readonly content?: readonly { readonly type: string; readonly text?: string; readonly data?: string; }[];
    readonly isError?: boolean;
  };
  const text = result.content?.find(function isText(part,) {
    return part.type === 'text';
  },)?.text ?? '';
  if (result.isError === true) {
    throw new Error(`${name} failed: ${text}`,);
  }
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

 * @throws Error when the answer carried no image
 */
async function screenshotPng(port: number, args: Record<string, unknown>, id: number,): Promise<Buffer> {
  const result = await mcpCall(port, 'tools/call', { name: 'take_screenshot', arguments: args, }, id,) as {
    readonly content?: readonly { readonly type: string; readonly data?: string; }[];
  };
  const image = result.content?.find(function isImage(part,) {
    return part.type === 'image' && part.data !== undefined;
  },);
  if (image?.data === undefined) {
    throw new Error('take_screenshot returned no image',);
  }
  return Buffer.from(image.data, 'base64',);
}

/**
 The element-tree answer as the viewer writes it.
 */
type ViewerTree = {
  readonly truncated?: boolean;
  readonly elements?: readonly {
    readonly absolutePosition?: { readonly x?: number; readonly y?: number };
    readonly size?: { readonly width?: number; readonly height?: number };
    readonly accessibleRole?: string;
    readonly accessibleLabel?: string;
    readonly accessibleValue?: string | number;
    readonly accessibleDescription?: string;
    readonly accessibleEnabled?: boolean;
    readonly accessibleChecked?: boolean;
    readonly accessibleItemSelected?: boolean;
    readonly typeNamesAndIds?: readonly { readonly id?: string; readonly typeName?: string }[];
  }[];
};

/**
 Screen-reader actions a role offers, as far as this bench compares them.

 @param role - normalized role

 @returns sorted action names

 @example
 ```ts
 actionsForRole('button'); // ['click']
 ```
 */
function actionsForRole(role: string | null,): string[] {
  if (role === 'button' || role === 'checkbox' || role === 'switch' || role === 'tab') {
    return ['click',];
  }
  return [];
}

/**
 Turns the viewer's flat element tree into named elements in tree order.

 @param tree - the viewer's answer

 @returns named element measurements

 @example
 ```ts
 elementsFromTree(tree);
 ```
 */
export function elementsFromTree(tree: ViewerTree,): ElementMeasurement[] {
  /** Named elements collected in tree order. */
  const elements: ElementMeasurement[] = [];
  for (const element of tree.elements ?? []) {
    const ids = element.typeNamesAndIds ?? [];
    const typeName = ids[0]?.typeName ?? '';
    if (typeName === 'Window') continue;
    const idEntry = ids.find(function hasId(entry,) {
      return entry.id !== undefined && !entry.id.endsWith('::root',);
    },);
    const label = element.accessibleLabel ?? null;
    const localId = idEntry?.id?.split('::',).at(-1,);
    const name = localId ?? label;
    if (name === null || name === undefined || name === '') continue;
    const role = normalizeRole(element.accessibleRole ?? null,);
    elements.push({
      name,
      kind: typeName,
      x: element.absolutePosition?.x ?? 0,
      y: element.absolutePosition?.y ?? 0,
      width: element.size?.width ?? 0,
      height: element.size?.height ?? 0,
      role,
      label,
      value: element.accessibleValue === undefined ? null : String(element.accessibleValue,),
      description: element.accessibleDescription ?? null,
      checked: element.accessibleChecked ?? null,
      enabled: element.accessibleEnabled ?? true,
      selected: element.accessibleItemSelected ?? null,
      actions: actionsForRole(role,),
    },);
  }
  return elements;
}

/**
 Stops a session and everything its group started, bounded.

 @param session - the compositor process started for one drawing

 @param exited - promise that settles when it exits

 @returns after it is gone or the bounded wait has passed

 @example
 ```ts
 await stopSession(session, exited);
 ```
 */
async function stopSession(
  session: ReturnType<typeof spawn>,
  exited: Promise<unknown>,
): Promise<void> {
  if (session.exitCode === null && session.signalCode === null) {
    try {
      if (session.pid !== undefined) process.kill(-session.pid, 'SIGKILL',);
    } catch {
      try {
        session.kill('SIGKILL',);
      } catch {
        // Already gone.
      }
    }
    await Promise.race([exited, delay(SESSION_STOP_LIMIT_MS,),],);
  }
}

/**
 Draws one example in one variant with Slint and measures it.

 @param input - the example, variant, window size and output folder

 @returns Slint's side measurement, with the picture written beside the work folder

 @throws Error when the viewer could not start or answer

 @example
 ```ts
 await measureSlint({ example: 'right', slintFile, component: 'Right', width: 320, height: 160, variant, workDir, picturePath });
 ```
 */
export async function measureSlint({
  example,
  slintFile,
  component,
  width,
  height,
  variant,
  workDir,
  picturePath,
  state,
}: {
  readonly example: string;
  readonly slintFile: string;
  readonly component: string;
  readonly width: number;
  readonly height: number;
  readonly variant: Variant;
  readonly workDir: string;
  readonly picturePath: string;
  readonly state?: { readonly kind: 'pressed' | 'hovered' | 'focused'; readonly element: string };
},): Promise<SideMeasurement> {
  const startedAt = performance.now();
  /** This drawing's own scratch folder for its socket, data file and log. */
  const folder = join(workDir, 'slint-run', example, variant.name,);
  await mkdir(folder, { recursive: true, },);
  const dataPath = join(folder, 'data.json',);
  await writeFile(
    dataPath,
    JSON.stringify({
      'bench-dark': variant.dark,
      'bench-text-scale': variant.textScale,
      'bench-rtl': variant.rtl,
    },),
    'utf8',
  );
  const port = await freePort();
  const socketPath = join(folder, 'control.sock',);
  /** What the compositor and viewer printed, kept for an error message. */
  let log = '';
  const session = spawn(
    'monochromatic-nested-wayland-session',
    [
      '--headless',
      '--gpu',
      'software',
      '--size',
      `${String(width)}x${String(height)}`,
      '--socket',
      socketPath,
      '--',
      'env',
      'SLINT_BACKEND=winit-femtovg',
      'SLINT_EMIT_DEBUG_INFO=1',
      `SLINT_MCP_PORT=${String(port)}`,
      'slint-viewer',
      '--component',
      component,
      '--load-data',
      dataPath,
      slintFile,
    ],
    { cwd: folder, detached: true, stdio: ['ignore', 'ignore', 'pipe',], },
  );
  const exited = once(session, 'exit',);
  session.stderr?.on('data', (chunk: Buffer,) => {
    if (log.length < 20_000) log += chunk.toString();
  },);
  try {
    const deadline = performance.now() + MCP_START_LIMIT_MS;
    let initialized = false;
    while (performance.now() < deadline) {
      try {
        await mcpCall(port, 'initialize', {
          protocolVersion: '2024-11-05',
          capabilities: {},
          clientInfo: { name: 'compose-from-slint-bench', version: '1', },
        }, 0,);
        initialized = true;
        break;
      } catch {
        if (session.exitCode !== null || session.signalCode !== null) break;
        await delay(100,);
      }
    }
    if (!initialized) {
      throw new Error(`slint-viewer did not open its MCP port on ${slintFile}: ${log.slice(-2000,)}`,);
    }
    const windows = await callTool(port, 'list_windows', {}, 1,) as {
      readonly windowHandles?: readonly { readonly index: string; readonly generation: string }[];
    };
    const windowHandle = windows.windowHandles?.[0];
    if (windowHandle === undefined) {
      throw new Error(`slint-viewer opened no window for ${slintFile}`,);
    }
    const properties = await callTool(port, 'get_window_properties', { windowHandle, }, 2,) as {
      readonly rootElementHandle?: { readonly index: string; readonly generation: string };
    };
    const rootHandle = properties.rootElementHandle;
    if (rootHandle === undefined) {
      throw new Error(`slint-viewer offered no root element for ${slintFile}`,);
    }
    if (state !== undefined) {
      const found = await callTool(port, 'find_elements_by_id', {
        windowHandle,
        elementsId: `${component}::${state.element}`,
      }, 3,) as { readonly elements?: readonly { readonly index: string; readonly generation: string }[] };
      const stateHandle = found.elements?.[0];
      if (stateHandle === undefined) {
        throw new Error(`Slint example asked for state ${state.kind} on ${state.element}, which has no such id`,);
      }
      if (state.kind === 'hovered') {
        await callTool(port, 'hover_element', { elementHandle: stateHandle, }, 4,);
      } else if (state.kind === 'pressed') {
        await callTool(port, 'element_click', { elementHandle: stateHandle, }, 4,);
      } else {
        await callTool(port, 'dispatch_key_event', { windowHandle, eventType: 'PressAndRelease', text: 'Tab', }, 4,);
      }
    }
    const tree = await callTool(port, 'get_element_tree', { elementHandle: rootHandle, maxElements: 1000, }, 5,) as ViewerTree;
    if (tree.truncated === true) {
      throw new Error(`Slint example ${slintFile} has more than 1000 elements; the bench compares every named one`,);
    }
    const png = await screenshotPng(port, { windowHandle, }, 6,);
    await writeFile(picturePath, png,);
    return {
      example,
      variant: variant.name,
      width,
      height,
      elements: elementsFromTree(tree,),
      elapsedMs: performance.now() - startedAt,
    };
  } finally {
    await stopSession(session, exited,);
  }
}
