/**
 Logger the session-transcript parser reports skipped lines and unknown record kinds through.
 
 The package is a library embedded by an MCP server and a hook, so it writes to the
 embedder's console streams through the console sink alone and never creates log files.
 
 @module
 */

import { createLogger, } from '@monochromatic-dev/logger-core/ts/create-logger.ts';
import { createConsoleSink, } from '@monochromatic-dev/logger-core/ts/sink/console.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

/**
 Logger over the console sink alone, so a parsed session never writes a log file.
 */
const { logger: consoleOnlyLogger, } = createLogger({ sinks: [createConsoleSink(),], },);

/**
 Root logger of the session-transcript parser, tagged with the package's role.
 */
const diagnosticLogger: Logger = tagged({
  l: consoleOnlyLogger,
  tag: 'claude-code-plugin-session-transcript',
},);

export { diagnosticLogger, };
