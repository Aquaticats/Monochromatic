/**
 Logger this MCP server reports through.

 The shared MCP diagnostic logger keeps records on stderr, off the standard
 output stream that carries JSON-RPC frames.

 @module
 */

import { createDiagnosticLogger, } from '@monochromatic-dev/mcp-stdio/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

/**
 Root logger for the search-fetch MCP server, tagged with the package name.
 */
export const diagnosticLogger: Logger = createDiagnosticLogger({ tag: 'search-fetch-mcp', },);
