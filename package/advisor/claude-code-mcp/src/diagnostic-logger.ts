/**
 Logger the reviewer run boundary reports through.

 Standard output of this package carries a protocol once the MCP server grows
 around this piece,
 so every diagnostic goes to standard error through the stderr sink alone.
 The sink writes no log file and `info` never reaches standard output.

 @module
 */

import { createLogger, } from '@monochromatic-dev/logger-core/ts/create-logger.ts';
import { createStderrSink, } from '@monochromatic-dev/logger-core/ts/sink/stderr.ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

//region Logger

/**
 Logger over the stderr sink alone,
 so this library writes nothing to standard output and creates no file.
 */
const { logger: stderrOnlyLogger, } = createLogger({
  sinks: [createStderrSink(),],
},);

/**
 Root logger of the reviewer run boundary, tagged with the package's role.
 */
const diagnosticLogger: Logger = tagged({
  l: stderrOnlyLogger,
  tag: 'advisor-claude-code-mcp',
},);

//endregion Logger

export { diagnosticLogger, };
