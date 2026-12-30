/**
 Logger the reviewer run boundary reports through.

 Standard output of this package carries the MCP protocol,
 so every diagnostic goes to standard error through the shared MCP diagnostic
 logger. The logger writes no file and no level reaches standard output.

 @module
 */

import { createDiagnosticLogger, } from '@monochromatic-dev/mcp-stdio/ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

//region Logger

/**
 Root logger of the reviewer run boundary, tagged with the package's role.
 */
export const diagnosticLogger: Logger = createDiagnosticLogger({
  tag: 'advisor-claude-code-mcp',
},);

//endregion Logger
