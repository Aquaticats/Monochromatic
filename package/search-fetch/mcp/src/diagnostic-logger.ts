/**
 Logger this MCP server reports through.

 The shared MCP diagnostic logger writes every level to standard error and
 creates no file, keeping standard output free for the JSON-RPC frame stream.

 @module
 */

import { createDiagnosticLogger, } from '@monochromatic-dev/mcp-stdio/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

/**
 Builds the search-fetch MCP server's root logger with the package tag.

 @returns root logger for this package, writing through the shared MCP logger
 */
function createSearchFetchDiagnosticLogger(): Logger {
  return createDiagnosticLogger({ tag: 'search-fetch-mcp', },);
}

/**
 Root logger for the search-fetch MCP server, tagged with the package name.
 */
export const diagnosticLogger: Logger = createSearchFetchDiagnosticLogger();
