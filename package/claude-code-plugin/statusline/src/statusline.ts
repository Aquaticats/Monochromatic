#!/usr/bin/env node
/**
 Claude Code statusline command entry point.
 
 @module
 */

import { realpath, } from 'node:fs/promises';
import { text as readStreamText, } from 'node:stream/consumers';
import { fileURLToPath, } from 'node:url';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts/tagged.ts';

import { diagnosticLogger, } from './diagnostic-logger.ts';
import { renderStatusline as renderStatuslineForMain, } from './render.ts';
import type { StatuslineInput, } from './types.ts';

/**
 Parses trusted Claude Code statusline JSON input.
 
 @param raw - raw stdin JSON payload
 
 @returns parsed statusline input
 
 @throws TypeError when the payload is not a JSON object
 
 @example
 ```ts
 parseStatuslineInput('{"model":{"display_name":"Opus"}}');
 ```
 */
function parseStatuslineInput(raw: string,): StatuslineInput {
  /**
   Parsed JSON value before its object shape is confirmed.
   */
  const parsed: unknown = JSON.parse(raw,);
  /**
   Whether JSON-owned text carries a statusline payload object.
   */
  const isObjectPayload = ((typeof parsed) === 'object')
    && (parsed !== null)
    && (!Array.isArray(parsed,));
  if (!isObjectPayload)
    throw new TypeError('statusline input must be a JSON object',);
  return parsed as StatuslineInput;
}

/**
 Sentinel returned when stdin carries no readable statusline payload.
 
 A unique symbol rather than `null`, so a caller distinguishes an unreadable
 input from an empty statusline object.
 */
const NO_STATUSLINE_INPUT: unique symbol = Symbol('claude-statusline/no-statusline-input-payload-was-unreadable',);

/**
 Parses stdin, naming a failure on stderr instead of throwing from the entry.
 
 @param raw - raw stdin text
 
 @returns parsed statusline input, or {@link NO_STATUSLINE_INPUT} when it is unreadable
 
 @example
 ```ts
 readStatuslineInput('{"model":{"display_name":"Opus"}}');
 ```
 */
function readStatuslineInput(raw: string,): StatuslineInput | typeof NO_STATUSLINE_INPUT {
  try {
    return parseStatuslineInput(raw,);
  }
  catch (error: unknown) {
    // A malformed or empty payload carries no statusline to render; the
    // process still succeeds so Claude Code shows an empty line, and the
    // parse failure is named on stderr when verbosity asks for it.
    tagged({
      tag: readStatuslineInput.name,
      l: diagnosticLogger,
    },)
      .debug(`statusline input is not a JSON object: ${caughtValueText(error,)}`,);
    return NO_STATUSLINE_INPUT;
  }
}

/**
 Reads stdin, renders the statusline, and writes one line to stdout.
 
 @example
 ```ts
 await main();
 ```
 */
async function main(): Promise<void> {
  /**
   Raw stdin text.
   */
  const raw = await readStreamText(process.stdin,);
  /**
   Parsed statusline payload from stdin.
   */
  const input = readStatuslineInput(raw,);
  if (input === NO_STATUSLINE_INPUT)
    return;
  /**
   Rendered statusline text.
   */
  const line = await renderStatuslineForMain({
    input,
    renderedAtMs: Date.now(),
  },);

  if (line.length > 0)
    console.log(line,);
}

/**
 Checks whether this module is the process entrypoint.
 
 @param metaUrl - current module URL
 
 @param entrypointPath - process entrypoint path
 
 @returns whether the module should execute the CLI
 
 @example
 ```ts
 await isDirectRun({ metaUrl: import.meta.url, entrypointPath: process.argv[1] });
 ```
 */
async function isDirectRun({
  metaUrl,
  entrypointPath,
}: Readonly<{
  metaUrl: string;
  entrypointPath: string;
}>,): Promise<boolean> {
  /**
   Path of this module, taken from its own file URL.
   */
  const metaPath = fileURLToPath(metaUrl,);
  /**
   Canonical forms of both paths, with symlinks resolved.
   */
  const [canonicalEntrypoint, canonicalMeta,] = await Promise.all([
    canonicalPath(entrypointPath,),
    canonicalPath(metaPath,),
  ],);
  return canonicalEntrypoint === canonicalMeta;
}

/**
 Resolves a path through the filesystem's symlinks, keeping the given path when
 nothing occupies it.
 
 @param path - path to canonicalize
 
 @returns the canonical path, or `path` when it does not exist
 
 @example
 ```ts
 await canonicalPath('/home/user/.local/bin/claude-code-statusline');
 ```
 */
async function canonicalPath(path: string,): Promise<string> {
  try {
    return await realpath(path,);
  }
  catch (error: unknown) {
    // A path that does not exist cannot be the running entrypoint, and its
    // raw spelling still compares against the module path.
    tagged({
      tag: canonicalPath.name,
      l: diagnosticLogger,
    },)
      .debug(`path has no canonical form: ${caughtValueText(error,)}`,);
    return path;
  }
}

/**
 Entrypoint path supplied by Node.
 */
const [, entrypointPath,] = process.argv;
if ((entrypointPath !== undefined) && (await isDirectRun({
  metaUrl: import.meta.url,
  entrypointPath,
},)))
  await main();

export {
  isDirectRun,
  main,
  parseStatuslineInput,
};

export { renderStatusline, } from './render.ts';

/**
 Exposed so built-artifact tests reach the activity word reader.
 
 @internal
 */
export {
  assistantTextOfLine,
  readActivityWord,
} from './activity.ts';

/**
 Exposed so built-artifact tests reach the gerund scanner.
 
 @internal
 */
export {
  findGerundInText,
  scanGerundMatches,
} from './gerund.ts';

/**
 Exposed so built-artifact tests reach the model display formatter.
 
 @internal
 */
export { formatModelDisplay, } from './model.ts';

/**
 Exposed so built-artifact tests reach the per-session activity memory.
 
 @internal
 */
export {
  memoryPathOf,
  readRememberedActivityWord,
} from './activity-memory.ts';
