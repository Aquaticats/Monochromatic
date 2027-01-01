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
  mkdtemp,
  writeFile,
} from 'node:fs/promises';
import {
  join,
} from 'node:path';
import {
  setTimeout as delay,
} from 'node:timers/promises';

import type {
  ElementMeasurement,
  SideMeasurement,
} from './measurement.ts';
import {
  callTool,
  freePort,
  mcpCall,
  screenshotPng,
} from './slint_mcp.ts';
import {
  elementsFromTree,
  type ViewerTree,
} from './slint_elements.ts';
import {
  controlSocketPathOf,
  stopSession,
  viewerArguments,
} from './slint_session.ts';
import type {
  Variant,
} from './variants.ts';

export {
  elementsFromTree,
} from './slint_elements.ts';
export type {
  ViewerTree,
} from './slint_elements.ts';

/**
 How long one viewer may take to answer its first MCP request, in milliseconds.
 */
const MCP_START_LIMIT_MS = 30_000;

/**
 Characters of compositor and viewer stderr kept for failure messages.
 */
const VIEWER_LOG_LIMIT = 20_000;

/**
 Characters of compositor and viewer stderr shown at the end of a failure message.
 */
const VIEWER_ERROR_TAIL_LENGTH = 2_000;

/**
 How long the viewer waits for a screen's animations to end before the bench reads its tree and picture.

 Measured from the player's longest written animation, DeckAsAButton's 50 ms delay plus 383 ms travel
 (`package/music-player/desktop-app/ui/deck_as_a_button.slint`), with room for the 150 ms check mark and the
 120 ms fades beside it.
 */
const SETTLE_WAIT_MS = 600;

/**
 Draws one example in one variant with Slint and measures it.

 @param example - example folder name

 @param slintFile - absolute path to the Slint source

 @param component - exported component to draw

 @param width - window width in logical pixels

 @param height - window height in logical pixels

 @param variant - text scale, scheme and direction to draw

 @param workDir - work folder for sockets, data files and logs

 @param picturePath - where to write the drawing's PNG

 @param state - optional state to put the screen into before drawing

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
  edition,
  experimentalFeatures,
}: {
  readonly example: string;
  readonly slintFile: string;
  readonly component: string;
  readonly width: number;
  readonly height: number;
  readonly variant: Variant;
  readonly workDir: string;
  readonly picturePath: string;
  readonly edition?: string;
  readonly experimentalFeatures?: readonly string[];
  readonly state?: {
    readonly kind: 'pressed' | 'hovered' | 'focused';
    readonly element: string
  };
},): Promise<SideMeasurement> {
  /**
   When this drawing started.
   */
  const startedAt = performance.now();
  /**
   This drawing's own scratch folder for its socket, data file and log.
   */
  const folder = join(
    workDir,
    'slint-run',
    example,
    variant.name,
  );
  await mkdir(
    folder,
    { recursive: true, },
  );
  /**
   Private runtime folder this drawing's compositor creates its Wayland socket in.

   The compositor creates `wayland-0` below `XDG_RUNTIME_DIR`, so it needs a short private folder even on a
   runner that sets no `XDG_RUNTIME_DIR`; the control socket already uses the short `s` folder of `workDir`.
   */
  const runtimeDir = await mkdtemp(join(
    workDir,
    'r-',
  ),);
  /**
   Data file handed to the viewer for the bench properties.
   */
  const dataPath = join(
    folder,
    'data.json',
  );
  await writeFile(
    dataPath,
    JSON.stringify({
      'bench-dark': variant.dark,
      'bench-text-scale': variant.textScale,
      'bench-rtl': variant.rtl,
    },),
    'utf8',
  );
  /**
   Loopback port the viewer's MCP server listens on.
   */
  const port = await freePort();
  /**
   Control socket path short enough for the Unix socket path limit.
   */
  const socketPath = await controlSocketPathOf(workDir,);
  /**
   What the compositor and viewer printed, kept for an error message.
   */
  const log = { text: '', };
  /**
   Compositor and viewer session for this drawing.
   */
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
      ...(experimentalFeatures === undefined ? [] : [`SLINT_ENABLE_EXPERIMENTAL_FEATURES=${experimentalFeatures.join(',',)}`,]),
      'slint-viewer',
      ...viewerArguments({
        component,
        dataPath,
        slintFile,
        ...(edition === undefined ? {} : { edition, }),
      },),
    ],
    {
      cwd: folder,
      detached: true,
      env: {
        ...process.env,
        XDG_RUNTIME_DIR: runtimeDir,
      },
      stdio: [
        'ignore',
        'ignore',
        'pipe',
      ],
    },
  );
  /**
   Promise that settles when the session exits.
   */
  const exited = once(
    session,
    'exit',
  );
  /**
   Collects one stderr chunk of the compositor and viewer.

   @param chunk - one stderr chunk
   */
  function collectStderr(chunk: Buffer,): void {
    if (log.text
      .length
      < VIEWER_LOG_LIMIT) log.text += chunk.toString();
  }
  session.stderr
    ?.on(
    'data',
    collectStderr,
    );
  try {
    /**
     Latest moment at which the viewer may answer its first request.
     */
    const deadline = performance.now() + MCP_START_LIMIT_MS;
    /**
     Whether the viewer's MCP port has answered initialize.
     */
    const readiness = { initialized: false, };
    /* oxlint-disable eslint/no-await-in-loop -- the viewer's port is polled until its first answer or the start deadline. */
    while (performance.now() < deadline) {
      try {
        await mcpCall({
          port,
          method: 'initialize',
          params: {
            protocolVersion: '2024-11-05',
            capabilities: {},
            clientInfo: {
              name: 'compose-from-slint-bench',
              version: '1',
            },
          },
          id: 0,
        },);
        readiness.initialized = true;
        break;
      } catch (error) {
        if ((session.exitCode !== null) || (session.signalCode !== null)) break;
        await delay(100,);
      }
    }
    /* oxlint-enable eslint/no-await-in-loop */
    if (!readiness.initialized) {
      throw new Error(`slint-viewer did not open its MCP port on ${slintFile}: ${log.text
        .slice(-VIEWER_ERROR_TAIL_LENGTH,)}`,);
    }
    /* oxlint-disable typescript/no-unsafe-type-assertion -- callTool returns unknown; the viewer's response shape is fixed by slint-viewer's MCP server. */
    /**
     The viewer's list of open windows.
     */
    const windows = await callTool({
      port,
      name: 'list_windows',
      args: {},
      id: 1,
    },) as {
      readonly windowHandles?: readonly {
        readonly index: string;
        readonly generation: string
      }[];
    };
    /* oxlint-enable typescript/no-unsafe-type-assertion */
    /**
     Handle of the first open window.
     */
    const windowHandle = windows.windowHandles?.[0];
    if (windowHandle === undefined) {
      throw new Error(`slint-viewer opened no window for ${slintFile}`,);
    }
    /* oxlint-disable typescript/no-unsafe-type-assertion -- callTool returns unknown; the viewer's response shape is fixed by slint-viewer's MCP server. */
    /**
     Properties of the open window, including its root element handle.
     */
    const properties = await callTool({
      port,
      name: 'get_window_properties',
      args: { windowHandle, },
      id: 2,
    },) as {
      readonly rootElementHandle?: {
        readonly index: string;
        readonly generation: string
      };
    };
    /* oxlint-enable typescript/no-unsafe-type-assertion */
    /**
     Handle of the window's root element.
     */
    const rootHandle = properties.rootElementHandle;
    if (rootHandle === undefined) {
      throw new Error(`slint-viewer offered no root element for ${slintFile}`,);
    }
    if (state !== undefined) {
      /* oxlint-disable typescript/no-unsafe-type-assertion -- callTool returns unknown; the viewer's response shape is fixed by slint-viewer's MCP server. */
      /**
       Matching elements for the state's named id.
       */
      const found = await callTool({
        port,
        name: 'find_elements_by_id',
        args: {
          windowHandle,
          elementsId: `${component}::${state.element}`,
        },
        id: 3,
      },) as { readonly elements?: readonly {
        readonly index: string;
        readonly generation: string
      }[] };
      /* oxlint-enable typescript/no-unsafe-type-assertion */
      /**
       Handle of the element the state applies to.
       */
      const stateHandle = found.elements?.[0];
      if (stateHandle === undefined) {
        throw new Error(`Slint example asked for state ${state.kind} on ${state.element}, which has no such id`,);
      }
      if (state.kind === 'hovered') {
        await callTool({
          port,
          name: 'hover_element',
          args: { elementHandle: stateHandle, },
          id: 4,
        },);
      } else if (state.kind === 'pressed') {
        await callTool({
          port,
          name: 'element_click',
          args: { elementHandle: stateHandle, },
          id: 4,
        },);
      } else {
        await callTool({
          port,
          name: 'dispatch_key_event',
          args: {
            windowHandle,
            eventType: 'PressAndRelease',
            text: 'Tab',
          },
          id: 4,
        },);
      }
    }
    // Let every animation the example started end, so the tree and picture are the settled screen.
    await delay(SETTLE_WAIT_MS,);
    /* oxlint-disable typescript/no-unsafe-type-assertion -- callTool returns unknown; the viewer's response shape is fixed by slint-viewer's MCP server. */
    /**
     Full element tree of the root.
     */
    const tree = await callTool({
      port,
      name: 'get_element_tree',
      args: {
        elementHandle: rootHandle,
        maxElements: 1_000,
      },
      id: 5,
    },) as ViewerTree;
    /* oxlint-enable typescript/no-unsafe-type-assertion */
    if (tree.truncated === true) {
      throw new Error(`Slint example ${slintFile} has more than 1000 elements; the bench compares every named one`,);
    }
    /**
     PNG bytes of the drawing.
     */
    const png = await screenshotPng({
      port,
      args: { windowHandle, },
      id: 6,
    },);
    await writeFile(
      picturePath,
      png,
    );
    /**
     The measured drawing as the comparison reads it.
     */
    const measurement: SideMeasurement = {
      example,
      variant: variant.name,
      width,
      height,
      elements: elementsFromTree(tree,),
      elapsedMs: performance.now() - startedAt,
    };
    await stopSession({
      session,
      exited,
    },);
    return measurement;
  } catch (error) {
    await writeFile(
      `${picturePath}.error.txt`,
      String(error,),
      'utf8',
    );
    await stopSession({
      session,
      exited,
    },);
    throw error;
  }
}
