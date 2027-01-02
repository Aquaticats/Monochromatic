/**
 Test helpers that start the built service in a child process with a fixture's own home and ask it HTTP questions.
 
 @module
 */

import {
  spawn,
  type ChildProcessWithoutNullStreams,
} from 'node:child_process';
import {
  request as httpRequest,
  type IncomingHttpHeaders,
} from 'node:http';
import {
  once,
} from 'node:events';
import {
  join,
  resolve,
} from 'node:path';

import type {
  HookFixture,
} from '@monochromatic-dev/claude-code-plugin-source/running-committed-hooks-in-tests';

/**
 The built bundle the service CLI runs from.
 */
export const SERVICE_BUNDLE: string = resolve(
  import.meta.dirname,
  '..',
  'bundle',
  'node',
  'index.mjs',
);

/**
 Marker the service logger puts before its listening port.
 */
const LISTENING_MARKER = 'listening on 127.0.0.1:';

/**
 Milliseconds a started service may take to announce its listening port.
 */
const STARTUP_TIMEOUT_MS = 15_000;

/**
 A running service child and the stderr it wrote.
 */
export type StartedService = AsyncDisposable & Readonly<{
  readonly child: ChildProcessWithoutNullStreams;
  readonly port: number;
  readonly stderr: () => string;
  readonly stop: () => Promise<void>;
}>;

/**
 Sentinel for stderr that names no listening port yet.
 */
const NO_PORT: unique symbol = Symbol('service-test-fixture/no-listening-port',);

/**
 Reads the digits after the listening marker, or the absent sentinel.
 
 @param text - stderr collected so far
 
 @returns port number, or the absent sentinel when the marker or digits are not there
 
 @example
 ```ts
 portFromListeningText('[info] listening on 127.0.0.1:3456'); // 3456
 ```
 */
function portFromListeningText(text: string,): number | typeof NO_PORT {
  /**
   Position of the listening marker in the text.
   */
  const markerAt = text.indexOf(LISTENING_MARKER,);
  if (markerAt === (-1))
    return NO_PORT;
  /**
   Digits that follow the marker so far.
   */
  const state = { digits: '' };
  for (let index = markerAt + LISTENING_MARKER.length; index < text.length; index += 1) {
    /**
     Character at the current position.
     */
    const character = text.charAt(index,);
    if ((character < '0') || (character > '9'))
      break;
    state.digits += character;
  }
  return state.digits === '' ? NO_PORT : Number(state.digits,);
}

/**
 Waits for the service child to announce its listening port on stderr.
 
 @param child - started service child
 
 @param stderrText - reads stderr collected so far
 
 @returns the port it listens on
 
 @throws Error when the child exits or the bound expires before announcing
 
 @example
 ```ts
 await waitForPort(child, () => stderr);
 ```
 */
async function waitForPort({
  child,
  stderrText,
}: {
  readonly child: ChildProcessWithoutNullStreams;
  readonly stderrText: () => string;
},): Promise<number> {
  /**
   Deferred answer of this wait.
   */
  const result = Promise.withResolvers<number>();
  /**
   Timer that ends the wait at the startup bound.
   */
  const timer = setTimeout(
    function timedOut(): void {
      child.off(
        'exit',
        onExit,
      );
      result.reject(new Error(`service did not announce a port within ${String(STARTUP_TIMEOUT_MS,)} ms; stderr: ${stderrText()}`),);
    },
    STARTUP_TIMEOUT_MS,
  );
  /**
   Fails the wait when the child exits before announcing.

   @param code - exit status or signal the child reported
   */
  function onExit(code: unknown,): void {
    clearTimeout(timer,);
    result.reject(new Error(`service exited with ${String(code,)} before listening; stderr: ${stderrText()}`),);
  }
  child.once(
    'exit',
    onExit,
  );
  child.stderr
    .on(
    'data',
    function check(): void {
      /**
       Port parsed from stderr so far.
       */
      const port = portFromListeningText(stderrText(),);
      if (port === NO_PORT)
        return;
      clearTimeout(timer,);
      child.off(
        'exit',
        onExit,
      );
      result.resolve(port,);
    },
    );
  return await result.promise;
}

/**
 Starts the built service in a child process with a fixture's environment and working folder.
 
 @param fixture - fixture whose home, path and work folder the service gets
 
 @param extraEnvironment - extra variables a test adds
 
 @param bundlePath - bundle file to start
 
 @returns the started service
 
 @example
 ```ts
 const service = await startServiceForFixture(fixture);
 ```
 */
export async function startServiceForFixture({
  fixture,
  extraEnvironment = {},
  bundlePath = SERVICE_BUNDLE,
}: {
  readonly fixture: Readonly<HookFixture>;
  readonly extraEnvironment?: Readonly<Record<string, string>>;
  readonly bundlePath?: string;
},): Promise<StartedService> {
  /**
   Child process running the service.
   */
  const child = spawn(
    process.execPath,
    [
      bundlePath,
      '--port',
      '0',
    ],
    {
      cwd: fixture.workFolder,
      env: {
        ...fixture.environment,
        MONOCHROMATIC_LOG_FILE: 'off',
        ...extraEnvironment,
      },
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Standard error collected from the child.
   */
  const state = { stderr: '' };
  child.stderr
    .on(
    'data',
    function collect(chunk: Buffer,): void {
      state.stderr += chunk.toString('utf8',);
    },
    );
  /**
   Port the service announced.
   */
  const port = await waitForPort({
    child,
    stderrText: function current(): string {
      return state.stderr;
    },
  },);
  /**
   Stops the child process when it still runs.
   */
  async function stop(): Promise<void> {
    if (child.exitCode !== null)
      return;
    child.kill('SIGTERM',);
    await once(
      child,
      'exit',
    );
  }
  return {
    child,
    port,
    stderr: function readStderr(): string {
      return state.stderr;
    },
    stop,
    [Symbol.asyncDispose]: stop,
  };
}

/**
 What one HTTP question to the service answered.
 */
export type ServiceAnswer = Readonly<{
  readonly status: number;
  readonly body: string;
  readonly headers: IncomingHttpHeaders;
}>;

/**
 Asks the running service one HTTP question.
 
 @param port - service port
 
 @param endpoint - request path
 
 @param body - request body text
 
 @param method - HTTP method
 
 @param host - Host header value
 
 @param contentType - Content-Type header value, or absent when null
 
 @param origin - Origin header value
 
 @returns status, body and response headers
 
 @example
 ```ts
 await askService({ port: 3456, endpoint: '/guardrail', body: '{}' });
 ```
 */
export async function askService({
  port,
  endpoint,
  body = '',
  method = 'POST',
  host,
  contentType = 'application/json',
  sendContentType = true,
  origin,
  extraHeaders,
}: {
  readonly port: number;
  readonly endpoint: string;
  readonly body?: string;
  readonly method?: string;
  readonly host?: string;
  readonly contentType?: string;
  readonly sendContentType?: boolean;
  readonly origin?: string;
  readonly extraHeaders?: Readonly<Record<string, string>>;
}): Promise<ServiceAnswer> {
  /**
   Request headers sent with this question.
   */
  const headers: Record<string, string> = {
    host: host ?? `127.0.0.1:${String(port,)}`,
  };
  if (sendContentType)
    headers['content-type'] = contentType;
  if (origin !== undefined)
    headers.origin = origin;
  if (extraHeaders !== undefined) {
    for (const [name, value,] of Object.entries(extraHeaders,))
      headers[name.toLowerCase()] = value;
  }
  /**
   Deferred answer of this question.
   */
  const result = Promise.withResolvers<ServiceAnswer>();
  /**
   HTTP request being sent.
   */
  const request = httpRequest(
    {
      host: '127.0.0.1',
      port,
      path: endpoint,
      method,
      headers,
    },
    function onResponse(response,): void {
      /**
       Response body chunks as they arrive.
       */
      const chunks: Buffer[] = [];
      response.on(
        'data',
        function collect(chunk: Buffer,): void {
          chunks.push(chunk,);
        },
      );
      response.on(
        'end',
        function done(): void {
          result.resolve({
            status: response.statusCode ?? 0,
            body: Buffer.concat(chunks,)
              .toString('utf8',),
            headers: response.headers,
          },);
        },
      );
    },
  );
  request.on(
    'error',
    function failed(error: unknown,): void {
      result.reject(error,);
    },
  );
  request.end(
    body,
  );
  return await result.promise;
}

/**
 Runs a command hook's built bundle with raw standard input, as its manifest starts it.
 
 @param fixture - fixture whose work folder and environment the hook gets
 
 @param pluginRoot - plugin folder holding `.claude-plugin/plugin.json`
 
 @param rawInput - exact standard input text
 
 @returns what the hook wrote to standard output and its exit status
 
 @example
 ```ts
 await runHookOnRawInput({ fixture, pluginRoot: GUARDRAIL_ROOT, rawInput: '{}' });
 ```
 */
export async function runHookOnRawInput({
  fixture,
  pluginRoot,
  rawInput,
}: {
  readonly fixture: Readonly<HookFixture>;
  readonly pluginRoot: string;
  readonly rawInput: string;
}): Promise<{
  readonly stdout: string;
  readonly status: number
}> {
  /**
   Bundle file this plugin's manifest starts.
   */
  const bundle = join(
    pluginRoot,
    'bundle',
    'node',
    'index.mjs',
  );
  /**
   Child running the hook with the raw input.
   */
  const child = spawn(
    process.execPath,
    [bundle,],
    {
      cwd: fixture.workFolder,
      env: {
        ...fixture.environment,
        CLAUDE_PLUGIN_ROOT: pluginRoot,
        CLAUDE_PROJECT_DIR: fixture.workFolder,
        MONOCHROMATIC_LOG_FILE: 'off',
      },
      stdio: [
        'pipe',
        'pipe',
        'pipe',
      ],
    },
  );
  /**
   Standard output collected from the hook.
   */
  const state = { stdout: '' };
  child.stdout
    .on(
    'data',
    function collect(chunk: Buffer,): void {
      state.stdout += chunk.toString('utf8',);
    },
    );
  child.stdin
    .end(rawInput,);
  /**
   Exit status the hook gave, or minus one when a signal ended it.
   */
  /**
   Deferred exit status of the hook.
   */
  const exitResult = Promise.withResolvers<number>();
  child.once(
    'exit',
    function exited(code: unknown,): void {
      exitResult.resolve((typeof code) === 'number' ? code : (-1),);
    },
  );
  /**
   Exit status the hook gave.
   */
  const status = await exitResult.promise;
  return {
    stdout: state.stdout,
    status,
  };
}
