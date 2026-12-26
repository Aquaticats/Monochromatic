import {
  mkdtemp,
  readdir,
  readFile,
  rm,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  findRootCached,
  PNPM_WORKSPACE,
} from '@monochromatic-dev/fs-path-core/ts';
import {
  JSON_RPC_INVALID_PARAMS,
  JSON_RPC_UNSUPPORTED_PROTOCOL_VERSION,
  PROTOCOL_VERSION,
} from '@monochromatic-dev/mcp-stdio/ts';
import spawn, { type SubprocessError, } from 'nano-spawn';

/** Workspace root for spawn cwd, so the built bin path is invariant to the task's launch directory. */
const REPO_ROOT = await findRootCached({ marker: PNPM_WORKSPACE, },);

/** Built bin path, resolved from the monorepo root. */
const BIN_PATH = 'package/mcp/mvm/dist/final/node/index.mjs';

/**
 Reports whether one stderr line carries the tagged logger's level, time, and tag prefix.
 
 @param line - one line without its newline
 
 @returns true when the line starts with `[level] [time] [tag] `
 */
function isTaggedLogLine(line: string,): boolean {
  /** Offset just past the closing bracket and space of the level field. */
  const levelEnd = line.indexOf('] ',);
  if (levelEnd === (-1))
    return false;
  /** Level word between the opening bracket and its closing bracket. */
  const level = line.slice(1, levelEnd,);
  if ((level !== 'debug') && (level !== 'warn') && (level !== 'error'))
    return false;
  /** Offset where the time field's opening bracket must sit. */
  const timeOpen = levelEnd + 2;
  if (line.charAt(timeOpen,) !== '[')
    return false;
  /** Offset just past the closing bracket and space of the time field. */
  const timeEnd = line.indexOf('] ', timeOpen,);
  if (timeEnd === (-1))
    return false;
  /** Offset where the tag field's opening bracket must sit. */
  const tagOpen = timeEnd + 2;
  if (line.charAt(tagOpen,) !== '[')
    return false;
  return line.includes('] ', tagOpen,);
}

/**
 Checks the diagnostic stream of one server run.
 
 Anything the tagged logger did not write, such as a bare shutdown error or an
 unhandled rejection, fails the test instead of passing unexamined.
 
 @param stderr - Standard error captured from the subprocess
 
 @example
 ```ts
 assertLoggedDiagnostics(stderr);
 ```
 */
function assertLoggedDiagnostics(stderr: string,): void {
  const unexpected = stderr
    .split('\n',)
    .filter(function isUnexpectedLine(line,): boolean {
      return (line.length > 0) && (!isTaggedLogLine(line,));
    },);
  if (unexpected.length > 0)
    throw new Error(`server wrote non-diagnostic stderr:\n${stderr}`,);
}

/**
 Spawns the built bin with stdin closed (EOF) and returns its exit code and stderr.
 
 @returns Numeric exit code and captured standard error; the code is 0 when the server
 constructs and the transport loop ends cleanly
 
 @example
 ```ts
 const { exitCode, stderr } = await runWithClosedStdin();
 // exitCode === 0
 ```
 */
async function runWithClosedStdin(): Promise<{ readonly exitCode: number; readonly stderr: string; }> {
  try {
    const { stderr, } = await spawn('node', [BIN_PATH,], { cwd: REPO_ROOT, stdin: 'ignore', },);
    return {
      exitCode: 0,
      stderr,
    };
  }
  catch (error: unknown) {
    return {
      exitCode: (error as SubprocessError).exitCode ?? 1,
      stderr: (error as SubprocessError).stderr ?? '',
    };
  }
}

/**
 Drives the built bin over stdio with newline-delimited JSON-RPC and returns its replies.
 Exercises the real artifact across the transport boundary, the way a client reaches it.
 
 @param requests - Messages written to the subprocess stdin, in order.
 
 @returns Parsed replies read from subprocess stdout.
 
 @example
 ```ts
 const replies = await exchange({ requests: [{ jsonrpc: '2.0', id: 1, method: 'server/discover' }] });
 ```
 */
async function exchange(
  { requests, }: { readonly requests: readonly Readonly<Record<string, unknown>>[]; },
): Promise<readonly Record<string, unknown>[]> {
  /**
   Subprocess output, collected after stdin closes and the transport loop drains.
   */
  const { stderr, stdout, } = await spawn(
    'node',
    [BIN_PATH,],
    {
      cwd: REPO_ROOT,
      input: `${
        requests
          .map(function serializeRequest(request,) {
            return JSON.stringify(request,);
          },)
          .join('\n',)
      }\n`,
    },
  );
  assertLoggedDiagnostics(stderr,);
  return stdout
    .split('\n',)
    .filter(function isPopulated(line,) {
      return line.trim().length > 0;
    },)
    .map(function parseReply(line,) {
      return JSON.parse(line,) as Record<string, unknown>;
    },);
}

/**
 Creates a disposable folder Node writes its coverage reports to, which name every file a process loaded.

 @returns the folder, removed when its scope ends

 @example
 ```ts
 await using folder = await createCoverageFolder();
 ```
 */
async function createCoverageFolder(): Promise<AsyncDisposable & { readonly path: string; }> {
  /**
   Path of the new folder.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'mcp-mvm-loaded-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        { force: true, recursive: true, },
      );
    },
  };
}

/**
 Backend name no registered kind answers to.
 
 Keeps every tool call in this suite inert: a call that got past argument validation still
 cannot resolve a backend, so no VM is created, changed, read, or destroyed.
 */
const UNRESOLVABLE_BACKEND = 'no-such-backend-kind';

/**
 One tool call per registered tool, carrying the arguments a client would send.
 Each also names {@link UNRESOLVABLE_BACKEND}, so the handler runs its argument extraction
 and then stops at backend resolution.
 */
const DISPATCH_CASES: readonly {
  readonly tool: string;
  readonly args: Readonly<Record<string, unknown>>;
}[] = [
  { tool: 'list_vms', args: {}, },
  { tool: 'create_vm', args: { name: 'web-01', }, },
  {
    tool: 'exec_in_vm',
    args: {
      name: 'web-01',
      command: 'uname -a',
    },
  },
  { tool: 'run_in_vm', args: { command: 'uname -a', }, },
  { tool: 'update_templates', args: {}, },
  {
    tool: 'push_to_vm',
    args: {
      name: 'web-01',
      hostPath: 'artifact.txt',
      guestPath: '/root/artifact.txt',
    },
  },
  {
    tool: 'pull_from_vm',
    args: {
      name: 'web-01',
      guestPath: '/etc/hostname',
      hostPath: 'pulled-hostname.txt',
    },
  },
];

/**
 Request `_meta` declaring the protocol revision the built server implements.
 */
const REQUEST_META = {
  _meta: {
    'io.modelcontextprotocol/protocolVersion': PROTOCOL_VERSION,
    'io.modelcontextprotocol/clientCapabilities': {},
  },
};

await describe({
  name: 'mvm-mcp bin (built artifact smoke test)',
  children: [
    //region Clean startup: with stdin at EOF the server constructs, reads zero JSON-RPC lines, and exits 0.
    // No tool call fires, so no KVM VM is ever provisioned (every mvm tool would mutate VM state). This executes
    // the built bin end-to-end (registers all 8 tools, runs the stdio transport loop) without side effects.

    it({
      name: 'has loaded every backend before it reads a call, so a later change of the source cannot mix in',
      fn: async () => {
        await using folder = await createCoverageFolder();
        await spawn(
          'node',
          [BIN_PATH,],
          {
            cwd: REPO_ROOT,
            // Node writes no coverage reports under `--permission-audit`, which a session's NODE_OPTIONS can carry.
            env: {
              NODE_OPTIONS: '',
              NODE_V8_COVERAGE: folder.path,
            },
            stdin: 'ignore',
          },
        );
        /**
         Names of the reports Node wrote when the server ended.
         */
        const names = await readdir(folder.path,);
        /**
         Every report's text, which names each file the server loaded.
         */
        const reports = await Promise.all(names.map(function readReport(name,) {
          return readFile(
            join(
              folder.path,
              name,
            ),
            'utf8',
          );
        },),);
        /**
         All reports as one text.
         */
        const loaded = reports.join('\n',);
        // Reports that do not name the server's own entry say nothing about what it loaded.
        expect(loaded,).toContain('/package/mcp/mvm/src/index.ts',);
        for (const kind of ['hetzner', 'ovh', 'asks-each-place-in-turn',])
          expect(loaded,).toContain(`/backend/${kind}/index.ts`,);
      },
    },),
    it({
      name: 'constructs the server and exits 0 when stdin is closed',
      fn: async () => {
        /** Exit status and caught standard error of the closed-stdin run. */
        const { exitCode, stderr, } = await runWithClosedStdin();
        expect(exitCode,).toBe(0,);
        expect(stderr,).toBe('',);
      },
    },),

    //endregion Clean startup

    //region Protocol boundary: drive the built bin the way a client does.
    // Discovery, listing, the schema the destroy_vm union derives, and the revision
    // refusal. No tool call fires in this region; dispatch cases follow in their own.

    it({
      name: 'answers server/discover with the revision it implements',
      fn: async () => {
        /** Replies to a lone discovery request. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 1,
            method: 'server/discover',
            params: REQUEST_META,
          },],
        },);
        expect(replies,).toHaveLength(1,);
        const result = replies[0]?.result as {
          resultType: string;
          supportedVersions: readonly string[];
          capabilities: unknown;
          instructions: string;
          ttlMs: number;
          cacheScope: string;
        };
        expect(result.resultType,).toBe('complete',);
        expect(result.supportedVersions,).toEqual([PROTOCOL_VERSION,],);
        expect(result.capabilities,).toEqual({ tools: {}, },);
        expect(result.instructions,).toContain('must name its `backend` argument',);
        expect(result.instructions,).toContain('there is no default',);
        expect((typeof result.ttlMs),).toBe('number',);
        expect(result.cacheScope,).toBe('private',);
      },
    },),

    it({
      name: 'reports the package.json version in server/discover serverInfo',
      fn: async () => {
        /** Replies to a lone discovery request. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 1,
            method: 'server/discover',
            params: REQUEST_META,
          },],
        },);
        const result = replies[0]?.result as {
          _meta?: { 'io.modelcontextprotocol/serverInfo'?: { version?: string; }; };
        };
        /** Package version clients must be told. */
        const manifest = JSON.parse(
          await readFile(new URL('../package.json', import.meta.url,), 'utf8',),
        ) as { version: string; };
        expect(
          result._meta?.['io.modelcontextprotocol/serverInfo']?.version,
        ).toBe(manifest.version,);
      },
    },),

    it({
      name: 'lists every registered tool with a result envelope',
      fn: async () => {
        /** Replies to a lone listing request. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 2,
            method: 'tools/list',
            params: REQUEST_META,
          },],
        },);
        const result = replies[0]?.result as {
          resultType: string;
          tools: readonly { name: string; }[];
        };
        expect(result.resultType,).toBe('complete',);
        expect(
          result.tools.map(function getName(tool,) {
            return tool.name;
          },),
        ).toEqual([
          'list_vms',
          'leftovers_vms',
          'create_vm',
          'destroy_vm',
          'exec_in_vm',
          'run_in_vm',
          'update_templates',
          'push_to_vm',
          'pull_from_vm',
          'screenshot_vm',
          'list_sizes',
        ],);
      },
    },),

    it({
      name: 'advertises the exclusivity rule in the schema destroy_vm derives',
      fn: async () => {
        /** Replies to a lone listing request. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 7,
            method: 'tools/list',
            params: REQUEST_META,
          },],
        },);
        const result = replies[0]?.result as {
          tools: readonly {
            name: string;
            inputSchema: {
              type: string;
              $schema: string;
              anyOf?: readonly {
                required?: readonly string[];
                additionalProperties?: boolean;
              }[];
            };
          }[];
        };
        /** Advertised argument schema for the one tool that can destroy everything. */
        const schema = result.tools
          .find(function isDestroy(tool,): boolean {
            return tool.name === 'destroy_vm';
          },)
          ?.inputSchema;

        // The exclusivity rule lives here now rather than in the handler, so a client can
        // reject an ambiguous call locally. If conversion ever stopped emitting it, the
        // server would still refuse such calls while advertising that it accepts them.
        expect(schema?.type,).toBe('object',);
        expect(schema?.$schema,).toBe('https://json-schema.org/draft/2020-12/schema',);
        expect(schema?.anyOf,).toHaveLength(2,);
        expect(schema?.anyOf?.map(function requiredOf(branch,) {
          return branch.required;
        },),).toEqual([['name', 'backend',], ['all', 'backend',],],);
        // Strict branches are what make the union exclusive: without them a bag carrying
        // both targets would satisfy each branch instead of neither.
        expect(schema?.anyOf?.every(function isStrict(branch,): boolean {
          return branch.additionalProperties === false;
        },),).toBe(true,);
      },
    },),
    it({
      name: 'advertises the network mode on the two tools that can start a guest',
      fn: async () => {
        /** Replies to a lone listing request. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 11,
            method: 'tools/list',
            params: REQUEST_META,
          },],
        },);
        const result = replies[0]?.result as {
          tools: readonly {
            name: string;
            description: string;
            inputSchema: {
              properties: Readonly<Record<string, {
                description?: string;
                enum?: readonly string[];
              }>>;
            };
          }[];
        };
        /** The two tools that can ask for a guest with no network device. */
        const startingTools = result.tools.filter(function startsAGuest(tool,): boolean {
          return (tool.name === 'create_vm') || (tool.name === 'run_in_vm');
        },);

        expect(startingTools.map(function nameOf(tool,) {
          return tool.name;
        },),).toEqual(['create_vm', 'run_in_vm',],);
        for (const tool of startingTools) {
          /**
           The advertised argument, which is what a client reads before it sends one.
           */
          const argument = tool.inputSchema.properties.network;

          // The words are the CLI's own, so a person reading either finds one concept,
          // and the enum is what lets a client refuse a word this build does not take
          // before anything reaches the server.
          expect(argument?.enum,).toEqual(['user', 'none',],);
          expect(argument?.description,).toContain('user (the default)',);
          expect(argument?.description,).toContain('none',);
          expect(tool.description,).toContain('network',);
        }
      },
    },),
    it({
      name: 'requires the backend argument in every advertised schema',
      fn: async () => {
        /** Replies to a lone listing request. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 9,
            method: 'tools/list',
            params: REQUEST_META,
          },],
        },);
        const result = replies[0]?.result as {
          tools: readonly {
            name: string;
            inputSchema: {
              required?: readonly string[];
              anyOf?: readonly { required?: readonly string[]; }[];
            };
          }[];
        };
        expect(result.tools.length,).toBeGreaterThan(0,);
        for (const tool of result.tools) {
          /**
           One `required` list per branch, or the root's own when the schema is not a union.
           */
          const requiredLists = tool.inputSchema.anyOf?.map(function branchRequired(branch,) {
            return branch.required ?? [];
          },) ?? [tool.inputSchema.required ?? [],];
          for (const required of requiredLists) {
            expect(required,).toContain('backend',);
          }
        }
      },
    },),

    it({
      name: 'refuses a tool call that names no backend, naming the argument',
      fn: async () => {
        // The schema is what every client sees and what the server validates against, so a
        // call that names no backend is refused here rather than resolved to one.
        /** Replies to one call whose arguments omit `backend`. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 10,
            method: 'tools/call',
            params: {
              ...REQUEST_META,
              name: 'list_vms',
              arguments: {},
            },
          },],
        },);
        const { error, } = replies[0] as { error: { code: number; message: string; }; };
        expect(error.code,).toBe(JSON_RPC_INVALID_PARAMS,);
        expect(error.message,).toContain('backend',);
        expect(replies[0]?.result,).toBeUndefined();
      },
    },),

    it({
      name: 'refuses a request declaring a revision it does not implement',
      fn: async () => {
        /** Replies to a request naming a handshake-era revision. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 3,
            method: 'tools/list',
            params: {
              _meta: {
                'io.modelcontextprotocol/protocolVersion': '2025-06-18',
                'io.modelcontextprotocol/clientCapabilities': {},
              },
            },
          },],
        },);
        const error = replies[0]?.error as {
          code: number;
          data: { supported: readonly string[]; requested: string; };
        };
        expect(error.code,).toBe(JSON_RPC_UNSUPPORTED_PROTOCOL_VERSION,);
        expect(error.data,).toEqual({
          supported: [PROTOCOL_VERSION,],
          requested: '2025-06-18',
        },);
      },
    },),

    //endregion Protocol boundary

    //region Tool dispatch: every registered tool reaches backend resolution.
    // Each call carries the arguments a client would send plus a backend kind nothing
    // answers to, so the handler extracts its arguments and then stops at
    // resolveBackendKind. A reply naming that kind is what proves the call reached the
    // handler instead of being refused by the advertised schema; nothing is provisioned.

    ...DISPATCH_CASES.map(function mapDispatchCase(dispatchCase,) {
      return it({
        name: `reaches backend resolution from ${dispatchCase.tool}`,
        fn: async () => {
          /** Replies to one tool call whose backend cannot be resolved. */
          const replies = await exchange({
            requests: [{
              jsonrpc: '2.0',
              id: 8,
              method: 'tools/call',
              params: {
                ...REQUEST_META,
                name: dispatchCase.tool,
                arguments: {
                  ...dispatchCase.args,
                  backend: UNRESOLVABLE_BACKEND,
                },
              },
            },],
          },);
          const result = replies[0]?.result as {
            isError: boolean;
            content: readonly { text: string; }[];
          };
          expect(result.isError,).toBe(true,);
          expect(result.content[0]?.text,).toContain(UNRESOLVABLE_BACKEND,);
        },
      },);
    },),

    //endregion Tool dispatch

    //region destroy_vm argument validation: refuses ambiguous targets before touching a backend.
    // Every case names a backend kind nothing answers to, so even the accepted call cannot
    // reach a real backend and no VM is ever destroyed.

    it({
      name: 'refuses destroy_vm naming a VM alongside all: true instead of destroying every VM',
      fn: async () => {
        /** Reply to a destroy call carrying both targets. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 4,
            method: 'tools/call',
            params: {
              ...REQUEST_META,
              name: 'destroy_vm',
              arguments: {
                name: 'web-01',
                all: true,
                backend: UNRESOLVABLE_BACKEND,
              },
            },
          },],
        },);
        // The exclusivity rule lives in the advertised schema now, so an ambiguous call is
        // refused as invalid params before dispatch rather than as an isError result from
        // inside the handler. The wording a caller reads is preserved through the union's
        // own message, since a bare union mismatch would not say what to do instead.
        const { error, } = replies[0] as { error: { code: number; message: string; }; };
        expect(error.code,).toBe(JSON_RPC_INVALID_PARAMS,);
        expect(error.message,).toContain('not both',);
        expect(replies[0]?.result,).toBeUndefined();
      },
    },),

    it({
      name: 'refuses destroy_vm carrying neither target',
      fn: async () => {
        /** Reply to a destroy call with no target. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 5,
            method: 'tools/call',
            params: {
              ...REQUEST_META,
              name: 'destroy_vm',
              arguments: { backend: UNRESOLVABLE_BACKEND, },
            },
          },],
        },);
        const { error, } = replies[0] as { error: { code: number; message: string; }; };
        expect(error.code,).toBe(JSON_RPC_INVALID_PARAMS,);
        expect(error.message,).toContain('all: true',);
        expect(replies[0]?.result,).toBeUndefined();
      },
    },),

    it({
      name: 'reaches backend resolution once destroy_vm carries exactly one target',
      fn: async () => {
        // Positive control for both refusals: the same unresolvable backend now surfaces a
        // backend error, so the refusals really did stop short of resolving a backend.
        /** Reply to a well-formed destroy call whose backend cannot be resolved. */
        const replies = await exchange({
          requests: [{
            jsonrpc: '2.0',
            id: 6,
            method: 'tools/call',
            params: {
              ...REQUEST_META,
              name: 'destroy_vm',
              arguments: {
                name: 'web-01',
                backend: UNRESOLVABLE_BACKEND,
              },
            },
          },],
        },);
        const result = replies[0]?.result as {
          isError: boolean;
          content: readonly { text: string; }[];
        };
        expect(result.isError,).toBe(true,);
        expect(result.content[0]?.text,).toContain(UNRESOLVABLE_BACKEND,);
      },
    },),

    //endregion destroy_vm argument validation
  ],
},);
