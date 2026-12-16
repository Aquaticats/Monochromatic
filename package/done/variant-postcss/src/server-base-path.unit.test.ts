/**
 A real Done server hosted behind a proxy that strips `/u/test-user/` and sends
 the stripped prefix in `X-Forwarded-Prefix`. The test drives navigation pages,
 a client bundle, task detail, search, a mutation API call and the root
 deployment, then checks that invalid prefix values are refused at the request
 boundary.

 @module
 */

import {
  spawn,
  type ChildProcess,
} from 'node:child_process';
import {
  once,
} from 'node:events';
import {
  createServer,
  type IncomingMessage,
  type Server,
  type ServerResponse,
} from 'node:http';
import {
  setTimeout as delay,
} from 'node:timers/promises';
import {
  fileURLToPath,
} from 'node:url';
import {
  HTTP_BAD_REQUEST,
  HTTP_CREATED,
  HTTP_OK,
} from '@monochromatic-dev/const-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

/**
 Browser-visible prefix the test proxy strips and reports.
 */
const MOUNT_PREFIX = '/u/test-user';

/**
 Prefix header the reverse proxy sends upstream.
 */
const PREFIX_HEADER = 'x-forwarded-prefix';

/**
 Attempts allowed for the started server to answer its first request.
 */
const READY_ATTEMPTS = 80;

/**
 Delay between readiness probes, in milliseconds.
 */
const READY_DELAY_MS = 50;

/**
 Loopback host both servers bind.
 */
const LOOPBACK = '127.0.0.1';

/**
 Package root the built server runs from.
 */
const PACKAGE_ROOT = fileURLToPath(new URL('../', import.meta.url),);

/**
 Built server entry the integration test starts.
 */
const SERVER_ENTRY = fileURLToPath(new URL('../dist/final/node/server.mjs', import.meta.url),);

/**
 A disposable HTTP server address.
 */
type DisposableServer = {
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 A disposable Done process.
 */
type RunningDone = DisposableServer & {
  readonly backendUrl: string;
};

/**
 A disposable reverse proxy in front of Done.
 */
type RunningProxy = DisposableServer & {
  readonly baseUrl: string;
};

/**
 Stops a child process and waits for its exit.
 
 @param child - Process this test started
 
 @returns Resolves once the process exits
 
 @example
 ```ts
 await stopChild(child);
 ```
 */
async function stopChild(child: ChildProcess,): Promise<void> {
  if (child.exitCode !== null)
    return;
  /**
   Exit notification registered before the signal so the wait cannot miss it.
   */
  const exited = once(child, 'exit',);
  child.kill('SIGTERM',);
  await exited;
}

/**
 Asks for one local port by listening briefly and releasing it.
 
 @returns Port number the kernel handed out
 
 @example
 ```ts
 const port = await freePort();
 ```
 */
async function freePort(): Promise<number> {
  /**
   Probe server whose only job is to have the kernel pick a free port.
   */
  const probe = createServer();
  await new Promise<void>(function listen(resolve,) {
    probe.listen(
      0,
      LOOPBACK,
      resolve,
    );
  },);
  /**
   Bound address carrying the selected port.
   */
  const address = probe.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the probe server reported no numeric port',);
  await new Promise<void>(function close(resolve,) {
    probe.close(function closed() {
      resolve();
    },);
  },);
  return address.port;
}

/**
 Reports whether one URL answers at all, swallowing connection failures while
 the process is still starting.
 
 @param url - Address to request
 
 @returns True when a response arrived
 
 @example
 ```ts
 const ready = await answers(url);
 ```
 */
async function answers(url: string,): Promise<boolean> {
  try {
    /**
     Probe response, drained so its connection closes.
     */
    const response = await fetch(url,);
    await response.text();
    return response.status > 0;
  }
  catch (error: unknown) {
    if (error instanceof TypeError)
      return false;
    throw error;
  }
}

/**
 Waits until the started server answers its root page.
 
 @param url - Address to probe
 
 @param attemptsLeft - Probes remaining before the deadline
 
 @returns Resolves once the server responds
 
 @throws Error when the deadline passes without a response
 
 @example
 ```ts
 await waitForListening('http://127.0.0.1:3000/');
 ```
 */
async function waitForListening({
  url,
  attemptsLeft,
}: {
  readonly url: string;
  readonly attemptsLeft: number;
},): Promise<void> {
  if (attemptsLeft === 0)
    throw new Error(`server at ${url} did not answer within the test deadline`,);
  if (await answers(url,))
    return;
  await delay(READY_DELAY_MS,);
  await waitForListening({ url, attemptsLeft: attemptsLeft - 1, },);
}

/**
 Starts the built Done server on a free port with an in-memory database.
 
 @returns Running server address and cleanup
 
 @example
 ```ts
 await using done = await startDone();
 ```
 */
async function startDone(): Promise<RunningDone> {
  /**
   Port handed to the server process.
   */
  const port = await freePort();
  /**
   Child process running the built server entry.
   */
  const child = spawn(
    process.execPath,
    [
      SERVER_ENTRY,
      `--port=${String(port,)}`,
      '--db=:memory:',
    ],
    {
      cwd: PACKAGE_ROOT,
      stdio: 'ignore',
    },
  );
  /**
   Base URL clients use to reach the server directly.
   */
  const backendUrl = `http://${LOOPBACK}:${String(port,)}`;
  try {
    await waitForListening({ url: `${backendUrl}/`, attemptsLeft: READY_ATTEMPTS, },);
  }
  catch (error: unknown) {
    await stopChild(child,);
    throw error;
  }
  return {
    backendUrl,
    async [Symbol.asyncDispose]() {
      await stopChild(child,);
    },
  };
}

/**
 Reads a request body into one buffer.
 
 @param request - Incoming request stream
 
 @returns All body bytes
 
 @example
 ```ts
 const body = await readBody(request);
 ```
 */
async function readBody(request: IncomingMessage,): Promise<Buffer> {
  /**
   Body chunks in arrival order.
   */
  const chunks: Buffer[] = [];
  for await (const chunk of request) {
    chunks.push(Buffer.from(chunk as Uint8Array,),);
  }
  return Buffer.concat(chunks,);
}

/**
 Copies response headers worth forwarding through the test proxy.
 
 @param upstream - Response from Done
 
 @param response - Response going back to the browser-side client
 
 @returns Nothing
 
 @example
 ```ts
 copyHeaders(upstream, response);
 ```
 */
function copyHeaders(
  upstream: Response,
  response: ServerResponse,
): void {
  upstream.headers
    .forEach(function copyHeader(
      value: string,
      key: string,
    ): void {
      if ((key === 'content-encoding') || (key === 'transfer-encoding') || (key === 'content-length'))
        return;
      response.setHeader(
        key,
        value,
      );
    },);
}

/**
 Starts an HTTP proxy that models the orchestrator: it strips `/u/test-user`
 from each incoming path and sends that prefix in `X-Forwarded-Prefix`.
 
 @param backendUrl - Done server the proxy forwards to
 
 @returns Proxy base URL and cleanup
 
 @example
 ```ts
 await using proxy = await startProxy(done.backendUrl);
 ```
 */
async function startProxy(backendUrl: string,): Promise<RunningProxy> {
  /**
   Proxy skill server listening on an ephemeral loopback port.
   */
  const server: Server = createServer(function handle(
    request: IncomingMessage,
    response: ServerResponse,
  ): void {
    void (async function forward(): Promise<void> {
      try {
        /**
         Raw body text for mutation requests.
         */
        const body = (await readBody(request,)).toString('utf8',);
        /**
         HTTP method the client sent.
         */
        const method = request.method ?? 'GET';
        /**
         Request path with the mount prefix removed, keeping its query string.
         */
        const requestUrl = request.url ?? '/';
        const stripped = requestUrl.startsWith(MOUNT_PREFIX,)
          ? requestUrl.slice(MOUNT_PREFIX.length,)
          : requestUrl;
        const targetPath = stripped.length === 0 ? '/' : stripped;
        /**
         Headers forwarded upstream, with the trusted prefix header set.
         */
        const headers = new Headers();
        for (const [name, value,] of Object.entries(request.headers,)) {
          if ((name === 'host') || (value === undefined))
            continue;
          headers.set(
            name,
            Array.isArray(value,) ? value.join(',',) : value,
          );
        }
        headers.set(
          PREFIX_HEADER,
          MOUNT_PREFIX,
        );
        /**
         Upstream response from Done.
         */
        const upstream = await fetch(
          `${backendUrl}${targetPath}`,
          {
            method,
            headers,
            ...((method === 'GET') || (method === 'HEAD') ? {} : { body, }),
          },
        );
        response.statusCode = upstream.status;
        copyHeaders(upstream, response,);
        /**
         Upstream body bytes written back to the client.
         */
        const bytes = Buffer.from(await upstream.arrayBuffer(),);
        response.setHeader(
          'content-length',
          String(bytes.length,),
        );
        response.end(bytes,);
      }
      catch (error: unknown) {
        response.statusCode = HTTP_BAD_REQUEST;
        response.setHeader(
          'content-type',
          'text/plain; charset=utf-8',
        );
        response.end(String(error,),);
      }
    })();
  },);
  await new Promise<void>(function listen(resolve,) {
    server.listen(
      0,
      LOOPBACK,
      resolve,
    );
  },);
  /**
   Bound address carrying the proxy port.
   */
  const address = server.address();
  if ((address === null) || ((typeof address) === 'string'))
    throw new Error('the proxy server reported no numeric port',);
  return {
    baseUrl: `http://${LOOPBACK}:${String(address.port,)}${MOUNT_PREFIX}`,
    async [Symbol.asyncDispose]() {
      server.closeAllConnections();
      await new Promise<void>(function close(resolve,) {
        server.close(function closed() {
          resolve();
        },);
      },);
    },
  };
}

await using done = await startDone();
await using proxy = await startProxy(done.backendUrl,);

await describe({
  name: 'base path deployment routes',
  concurrency: 1,
  children: [
    it({
      name: 'serves a prefixed deployment through navigation, bundle, task detail, search and mutation',
      timeout: 30_000,
      fn: async () => {
        /**
         Inbox page fetched through the prefix-stripping proxy.
         */
        const inboxResponse = await fetch(`${proxy.baseUrl}/`,);
        expect(inboxResponse.status,).toBe(HTTP_OK,);
        /**
         Inbox HTML shell.
         */
        const inboxHtml = await inboxResponse.text();
        expect(inboxHtml,).toContain('name="done-base-path"',);
        expect(inboxHtml,).toContain(`content="${MOUNT_PREFIX}"`,);
        expect(inboxHtml,).toContain(`src="${MOUNT_PREFIX}/dist/client/inbox.js"`,);
        expect(inboxHtml,).not.toContain('src="/dist/client/',);

        /**
         In-progress page fetched through the same proxy.
         */
        const inProgressResponse = await fetch(`${proxy.baseUrl}/in-progress`,);
        expect(inProgressResponse.status,).toBe(HTTP_OK,);
        expect(await inProgressResponse.text(),).toContain(`src="${MOUNT_PREFIX}/dist/client/in-progress.js"`,);

        /**
         Settings page fetched through the same proxy.
         */
        const settingsResponse = await fetch(`${proxy.baseUrl}/settings`,);
        expect(settingsResponse.status,).toBe(HTTP_OK,);
        const settingsHtml = await settingsResponse.text();
        expect(settingsHtml,).toContain(`src="${MOUNT_PREFIX}/dist/client/settings.js"`,);
        expect(settingsHtml,).not.toContain('Settings UI will be expanded in the next slice.');

        /**
         Client bundle loaded under the mount prefix.
         */
        const bundleResponse = await fetch(`${proxy.baseUrl}/dist/client/inbox.js`,);
        expect(bundleResponse.status,).toBe(HTTP_OK,);
        expect((await bundleResponse.text()).length,).toBeGreaterThan(0,);

        /**
         Mutation API call under the mount prefix.
         */
        const createResponse = await fetch(
          `${proxy.baseUrl}/api/tasks`,
          {
            method: 'POST',
            headers: { 'content-type': 'application/json', },
            body: JSON.stringify({ title: 'Prefixed searchable task', },),
          },
        );
        expect(createResponse.status,).toBe(HTTP_CREATED,);
        /**
         Created task returned by the mutation.
         */
        const created = await createResponse.json() as { readonly id: string; readonly title: string; };
        expect(created.title,).toBe('Prefixed searchable task',);

        /**
         Task detail page under the mount prefix.
         */
        const detailResponse = await fetch(`${proxy.baseUrl}/tasks/${encodeURIComponent(created.id,)}`,);
        expect(detailResponse.status,).toBe(HTTP_OK,);
        /**
         Task detail HTML shell.
         */
        const detailHtml = await detailResponse.text();
        expect(detailHtml,).toContain(`src="${MOUNT_PREFIX}/dist/client/task-details.js"`,);

        /**
         Search page under the mount prefix with a matching query.
         */
        const searchResponse = await fetch(`${proxy.baseUrl}/search?q=Prefixed`,);
        expect(searchResponse.status,).toBe(HTTP_OK,);
        /**
         Search page HTML shell.
         */
        const searchHtml = await searchResponse.text();
        expect(searchHtml,).toContain(`src="${MOUNT_PREFIX}/dist/client/search.js"`,);
        expect(searchHtml,).toContain('Prefixed searchable task',);
      },
    },),
    it({
      name: 'keeps the root deployment at the root when no prefix header is sent',
      fn: async () => {
        /**
         Direct backend inbox page with no prefix header.
         */
        const rootResponse = await fetch(`${done.backendUrl}/`,);
        expect(rootResponse.status,).toBe(HTTP_OK,);
        /**
         Root HTML shell.
         */
        const rootHtml = await rootResponse.text();
        expect(rootHtml,).toContain('src="/dist/client/inbox.js"',);
        expect(rootHtml,).not.toContain(`${MOUNT_PREFIX}/dist/client/`,);
      },
    },),
    ...([
      ['scheme-relative authority', '//other.example',],
      ['quote in a segment', '/u/a"b/',],
      ['parent traversal segment', '/u/../',],
    ] as const).map(function toInvalidHeaderCase([reason, value,],) {
      return it({
        name: `refuses a prefix header with ${reason}`,
        fn: async () => {
          /**
           Direct backend response to an invalid forwarded prefix.
           */
          const response = await fetch(
            `${done.backendUrl}/`,
            { headers: { [PREFIX_HEADER]: value, }, },
          );
          expect(response.status,).toBe(HTTP_BAD_REQUEST,);
          expect(await response.text(),).toContain('expected a plain',);
        },
      },);
    },),
  ],
},);
