/**
 Logger this package's tool responses report through.

 These are libraries an MCP client embeds, so they must not choose where the
 embedder's logs live: the default sink set would add a file sink writing into
 whichever project directory the host runs from.

 The shared MCP diagnostic logger puts nothing on disk.
 It writes `debug`, `warn` and `error` records to stderr,
 and `info` records to stdout through `console.info`.
 Stdout carries the JSON-RPC frames,
 so this package logs nothing at `info`.

 @module
 */

import { createDiagnosticLogger, } from '@monochromatic-dev/mcp-stdio/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

/**
 Root logger of this package, tagged so a line names it.
 */
export const diagnosticLogger: Logger = createDiagnosticLogger({ tag: 'mcp-mvm', },);
