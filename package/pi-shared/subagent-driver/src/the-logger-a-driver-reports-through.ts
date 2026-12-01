/**
 The logger the driver's own lines go through.

 The console sink alone, never the default sink set: under Node that set adds a file sink, which writes records beside the nearest
 `node_modules` of the folder the process runs in, or under the account's state folder. A run's driver would then add a log file to
 whichever checkout the run works in, and a record nobody asked for would outlive the run. What a reader of a run needs is already
 the run's own: `feed.jsonl`, `summary.json`, and the files in its folder. `package/mcp/stdio/src/diagnostic-logger.ts` builds the
 same way for the same reason.

 The console sink writes an `error` record to the process's standard error and an `info` record to its standard output. A caller
 reads a run's answer on its standard output, and Pi's RPC runs on the streams the driver and Pi share, so this package logs
 nothing at `info` or below: everything it says goes to standard error, which is its unit's journal (`AGENTS.md` rule `TLG`).

 A module of this package tags its lines with the name of the function that writes them, so the sink's `[level] [iso]` prefix is
 followed by the name a reader greps for (`AGENTS.md` rule `LG1`).

 This module is internal: `index.ts` does not export it, because no caller of this library chooses where the driver's own lines go.

 @module
 */

import { createLogger, } from '@monochromatic-dev/logger-core/ts/create-logger.ts';
import { createConsoleSink, } from '@monochromatic-dev/logger-core/ts/sink/console.ts';
import type { Logger, } from '@monochromatic-dev/logger-core/ts/types.ts';

/**
 Logger over the console sink alone: an `error` record reaches the process's standard error, and no record reaches a file.
 */
const { logger: consoleOnlyLogger, } = createLogger({ sinks: [createConsoleSink(),], },);

/**
 The logger this package's own lines go through, which a module tags with its function's name.
 */
export const driverLogger: Logger = consoleOnlyLogger;
