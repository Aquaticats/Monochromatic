/**
 Logger the stdio transport reports through.

 This package is a library an MCP client embeds, so it must not choose where the
 embedder's logs live. The default sink set would give it a file sink whose
 records go to whichever project directory the host runs from, and that sink
 writes `debug` records too, which the two per-frame traces use: every inbound and
 outbound JSON-RPC frame, tool payloads included, would be appended to disk
 without the embedder asking.

 The stderr sink alone puts nothing on disk.
 It writes every level to standard error through `process.stderr`,
 and standard output carries only the JSON-RPC frames,
 so no log record of any level can reach the frame stream.

 @module
 */

import { createLogger, } from '@monochromatic-dev/logger-core/ts/create-logger.ts';
import { createStderrSink, } from '@monochromatic-dev/logger-core/ts/sink/stderr.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

/**
 Logger over the stderr sink alone,
 so this library writes every level to standard error and creates no file.
 */
const { logger: stderrOnlyLogger, } = createLogger({
  sinks: [createStderrSink(),],
},);

//region Shared MCP diagnostic logger

/**
 Builds a tagged logger over the sink every MCP package reports through.
 The shared sink is chosen here once, so every MCP server writes its records
 through one routing decision that keeps standard output free for protocol frames.

 @param tag - prefix inserted before each message, naming the package or module

 @returns logger writing its records through the shared MCP diagnostic sink

 @example
 ```ts
 const l = createDiagnosticLogger({ tag: 'mcp-mvm' });
 l.info('listening');
 ```
 */
export function createDiagnosticLogger(
  { tag, }: {
    readonly tag: string;
  },
): Logger {
  return tagged({
    l: stderrOnlyLogger,
    tag,
  },);
}

/**
 Root logger of the transport, tagged so a line names this library.
 */
export const diagnosticLogger: Logger = createDiagnosticLogger({ tag: 'mcp-stdio', },);

//endregion Shared MCP diagnostic logger
