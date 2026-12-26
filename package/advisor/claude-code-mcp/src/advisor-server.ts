/**
 The stdio MCP server exposing the one `advisor` tool.

 The server carries the model-facing description and MCP instructions naming
 the owner's three decision points, hands every call its request `_meta` and
 cancellation signal, runs calls side by side, and delegates each call to the
 advisor call composition with its configured deadline.

 @module
 */

import { readFile, } from 'node:fs/promises';
import {
  createMcpServer,
  defineTool,
  strictArguments,
  type McpServerHandle,
} from '@monochromatic-dev/mcp-stdio/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import * as v from 'valibot';

import { runAdvisorCall, } from './advisor-call.ts';
import { diagnosticLogger, } from './diagnostic-logger.ts';
import {
  ADVISOR_QUESTION_DESCRIPTION,
  ADVISOR_SERVER_INSTRUCTIONS,
  ADVISOR_SERVER_NAME,
  ADVISOR_SERVER_TITLE,
  ADVISOR_TOOL_DESCRIPTION,
  ADVISOR_TOOL_META,
  ADVISOR_TOOL_NAME,
} from './advisor-server-text.ts';

//region Types

/**
 Inputs for constructing the advisor MCP server.
 */
export type CreateAdvisorServerOptions = Readonly<{
  /**
   Deadline in milliseconds shared by every reviewer attempt and size retry of
   one call.
   */
  readonly deadlineMs: number;
  /**
   Optional reviewer effort level passed as `--effort` to every attempt,
   omitted when absent.
   */
  readonly effort?: string;
  /**
   Server environment, defaulting to the process environment.
   */
  readonly environment?: NodeJS.ProcessEnv;
  /**
   Home folder override for settings, ledger and session lookup.
   */
  readonly home?: string;
  /**
   Server working folder, used when `CLAUDE_PROJECT_DIR` is absent.
   */
  readonly cwd?: string;
  /**
   Optional reviewer executable override; defaults to `claude` on `PATH`.
   */
  readonly executable?: string;
  /**
   Wall-clock milliseconds when the server started; defaults to construction time.
   */
  readonly serverStartedAtMs?: number;
}>;

//endregion Types

//region Package manifest: version read from this package's manifest

/**
 Read this package's version from `package.json` beside the source entry or
 the built entry.

 @returns version string from the package manifest

 @throws Error when the manifest cannot be read or carries no string version

 @example
 ```ts
 const version = await readPackageVersion();
 ```
 */
async function readPackageVersion(): Promise<string> {
  /**
   Manifest location beside the source entry.
   */
  const manifestFromSource = new URL(
    '../package.json',
    import.meta.url,
  );
  /**
   Manifest location beside the built entry under `dist/final/node`.
   */
  const manifestFromBuilt = new URL(
    '../../../package.json',
    import.meta.url,
  );
  /**
   Whether the running module is the built entry under `dist/final/node`.
   */
  const runningFromBuiltEntry = import.meta
    .url
    .includes('/dist/final/node/',);
  /**
   Manifest location for the entry that is running this module.
   */
  const manifestUrl = runningFromBuiltEntry ? manifestFromBuilt : manifestFromSource;
  /**
   Manifest text read from the package root.
   */
  const manifestText = await readFile(
    manifestUrl,
    'utf8',
  );
  /**
   Parsed manifest value.
   */
  const manifest: unknown = JSON.parse(manifestText,);
  if (((typeof manifest) !== 'object')
    || (manifest === null)
    || (!('version' in manifest))
    || ((typeof manifest.version) !== 'string'))
    throw new Error(`Package manifest at ${manifestUrl.pathname} has no string version`,);
  return manifest.version;
}

/**
 Version this package's manifest declares.
 */
const ADVISOR_SERVER_VERSION = await readPackageVersion();

//endregion Package manifest

//region Tool argument schema

/**
 Schema of the advisor tool's one optional question argument.
 */
const AdvisorToolArguments = strictArguments({
  question: v.optional(v.pipe(
    v.string(),
    v.description(ADVISOR_QUESTION_DESCRIPTION,),
  ),),
},);

//endregion Tool argument schema

//region Public API

/**
 Construct the advisor MCP server with one tool.

 @param options - deadline, effort, environment, home, working folder and executable overrides

 @returns MCP server handle dispatching JSON-RPC over stdio

 @example
 ```ts
 const server = createAdvisorServer({ deadlineMs: 600_000 });
 ```
 */
export function createAdvisorServer(
  options: CreateAdvisorServerOptions,
): McpServerHandle {
  /**
   Environment the server reads Claude Code's session variables from.
   */
  const environment = options.environment ?? process.env;
  /**
   Working folder used when `CLAUDE_PROJECT_DIR` is absent.
   */
  const cwd = options.cwd ?? process.cwd();
  /**
   Wall-clock milliseconds when this server started.
   */
  const serverStartedAtMs = options.serverStartedAtMs ?? Date.now();
  return createMcpServer({
    config: {
      name: ADVISOR_SERVER_NAME,
      version: ADVISOR_SERVER_VERSION,
      title: ADVISOR_SERVER_TITLE,
      instructions: ADVISOR_SERVER_INSTRUCTIONS,
    },
    tools: [
      defineTool({
        name: ADVISOR_TOOL_NAME,
        entry: {
          description: ADVISOR_TOOL_DESCRIPTION,
          schema: AdvisorToolArguments,
          _meta: ADVISOR_TOOL_META,
          receivesRequestMeta: true,
          receivesAbortSignal: true,
          runsConcurrently: true,
          handler: async function handleAdvisor(
            args,
            requestMeta,
            signal,
          ) {
            /**
             Logger tagged for the tool handler boundary.
             */
            const l = tagged({
              tag: handleAdvisor.name,
              l: diagnosticLogger,
            },);
            /**
             Whether the call supplied a focus question.
             */
            const hasQuestion = (typeof args.question) === 'string';
            /**
             Signal handed to the tool call, unaborted when no transport signal exists.
             */
            const callSignal = signal ?? new AbortController().signal;
            l.debug(`advisor tool called${hasQuestion ? ' with a focus question' : ''}`,);
            /**
             Call result returned to the MCP transport.
             */
            const result = await runAdvisorCall({
              ...((typeof args.question) === 'string' ? { question: args.question, } : {}),
              ...(requestMeta === undefined ? {} : { requestMeta, }),
              signal: callSignal,
              environment,
              cwd,
              deadlineMs: options.deadlineMs,
              ...(options.home === undefined ? {} : { home: options.home, }),
              ...(options.effort === undefined ? {} : { effort: options.effort, }),
              ...(options.executable === undefined ? {} : { executable: options.executable, }),
              serverStartedAtMs,
            },);
            l.debug(`advisor tool call returned${result.isError === true ? ' a refusal' : ' an answer'}`,);
            return result;
          },
        },
      },),
    ],
  },);
}

//endregion Public API
