/**
 Logger the stdio transport reports through.

 This package is a library an MCP client embeds, so it must not choose where the
 embedder's logs live. The default sink set would give it a file sink whose
 records go to whichever project directory the host runs from, and that sink
 writes `debug` records too, which the two per-frame traces use: every inbound and
 outbound JSON-RPC frame, tool payloads included, would be appended to disk
 without the embedder asking.

 The console sink alone puts nothing on disk.
 It writes `debug`, `warn` and `error` records to stderr,
 and `info` records to stdout through `console.info`.
 Stdout carries the frames themselves,
 so this package logs nothing at `info`.

 @module
 */

import { createLogger, } from '@monochromatic-dev/logger-core/ts/create-logger.ts';
import { createConsoleSink, } from '@monochromatic-dev/logger-core/ts/sink/console.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

/**
 Logger over the console sink alone,
 so this library writes to the embedder's console streams and to no file.
 */
const { logger: consoleOnlyLogger, } = createLogger({ sinks: [createConsoleSink(),], },);

//region Shared MCP diagnostic logger

/**
 Builds a tagged logger over the sink every MCP package reports through.
 The shared sink is chosen here once, so every MCP server writes its records
 through one routing decision.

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
    l: consoleOnlyLogger,
    tag,
  },);
}

/**
 Root logger of the transport, tagged so a line names this library.
 */
export const diagnosticLogger: Logger = createDiagnosticLogger({ tag: 'mcp-stdio', },);

//endregion Shared MCP diagnostic logger
