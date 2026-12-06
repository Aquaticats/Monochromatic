/**
 Serves the checked-in site block through Caddy and asserts the classes the
 README promises.

 The block the server holds lives at `caddy-site-block/Caddyfile`, and nothing
 else in the repository reads it: a wrong header order, a lost `handle_errors`
 or a lost `precompressed` would only show on the live site. So this suite
 serves that file with the toolchain's own Caddy, over a throwaway `dist/`, and
 reads every class back as a response.

 How the block is served without editing it: a wrapper Caddyfile carries only
 global options (no admin endpoint, a local certificate authority, and local
 ports) and imports the block unchanged. Caddy adapts the pair to JSON, and two
 values in that JSON are redirected to this run: the document root the block
 names, because a runner cannot write under `/srv`, and, only for a Caddyfile
 that names its own port, that port, because it belongs to whoever wrote it.
 Both redirects are counted and required, so what the suite serves is the
 shipped block's own adaptation plus those two values and nothing else.

 The fixture's file names, body text and ten-hex fingerprint stand in for a
 build's; nothing below claims they are the site's own.
 */

import {
  spawn as spawnChild,
  type ChildProcess,
} from 'node:child_process';
import {
  mkdir,
  mkdtempDisposable,
  readFile,
  writeFile,
} from 'node:fs/promises';
import {
  request as httpRequest,
  type ClientRequest,
} from 'node:http';
import { request as httpsRequest, } from 'node:https';
import { createServer, } from 'node:net';
import {
  join,
  resolve,
} from 'node:path';
import { setTimeout as delay, } from 'node:timers/promises';
import { TLSSocket, } from 'node:tls';

import spawn from 'nano-spawn';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

//region The block, the lock and the fixture

/**
 The Caddyfile the server holds, resolved from this file so the suite serves
 whichever copy the checkout holds.
 */
const BLOCK_CONFIG = resolve(
  import.meta.dirname,
  '../../caddy-site-block/Caddyfile',
);

/**
 The toolchain lock, which names the Caddy release the repository installs.
 */
const TOOLCHAIN_LOCK = resolve(
  import.meta.dirname,
  '../../../../../toolchain.lock.json',
);

/**
 The package directory, used as a working directory for commands that read no files.
 */
const PACKAGE_ROOT = resolve(
  import.meta.dirname,
  '../..',
);

/**
 The words that open a Caddyfile `root` line, in order, before the path itself.
 */
const ROOT_DIRECTIVE_WORDS = [
  'root',
  '*',
] as const;

/**
 One Caddyfile word separator group as the file may write it: tabs or spaces.
 */
const CADDYFILE_WHITESPACE = ['\t', ' ',] as const;

/**
 Ten hex characters, the fingerprint a hashed asset name carries.
 A stand-in for a build's hash: the block matches the shape, not this value.
 */
const FINGERPRINT = '0123456789';

/**
 Address of the not-found fixture, which the block serves for every missing path.
 */
const NOT_FOUND_FILE = '404.html';

/**
 Body the fixture writes as the not-found page, so a 404 is told from an empty
 response by content alone.
 */
const NOT_FOUND_BODY = '<!DOCTYPE html><p>the not-found page</p>\n';

/**
 Body of the fixture's root index.
 */
const ROOT_INDEX_BODY = '<!DOCTYPE html><p>the root index</p>\n';

/**
 Body of the fixture's English index, at `en/index.html`.
 */
const ENGLISH_INDEX_BODY = '<!DOCTYPE html><p>the English index</p>\n';

/**
 Body of the fixture's about page, reached by a clean URL and by its own file name.
 */
const ABOUT_PAGE_BODY = '<!DOCTYPE html><p>the about page</p>\n';

/**
 The fixture's hashed stylesheet, whose name the block must treat as immutable.
 */
const HASHED_ASSET = `styles.${FINGERPRINT}.css`;

/**
 The fixture's stylesheet body; only its being served matters.
 */
const HASHED_ASSET_BODY = 'body{color:canvastext}\n';

/**
 Files the throwaway tree holds, each at the path a build would write it to.
 */
const FIXTURE_FILES = [
  {
    file: 'index.html',
    body: ROOT_INDEX_BODY,
  },
  {
    file: 'en/index.html',
    body: ENGLISH_INDEX_BODY,
  },
  {
    file: 'en/about.html',
    body: ABOUT_PAGE_BODY,
  },
  {
    file: HASHED_ASSET,
    body: HASHED_ASSET_BODY,
  },
  {
    file: NOT_FOUND_FILE,
    body: NOT_FOUND_BODY,
  },
] as const;

/**
 Cache-Control value the README promises for HTML and for every unhashed file.
 */
const NO_CACHE = 'no-cache';

/**
 Cache-Control value the README promises for a name that carries a fingerprint.
 */
const IMMUTABLE = 'public, max-age=31536000, immutable';

/**
 Cache-Control value the README promises for an error response of either kind.
 */
const NO_STORE = 'no-store';

/**
 The host name the block answers for, sent as `Host` and as the TLS server name.
 */
const SITE_HOST = 'aquati.cat';

/**
 How long Caddy gets to answer its first request before the suite calls it dead.
 */
const STARTUP_DEADLINE_MS = 30_000;

/**
 How long Caddy gets to exit after the suite asks it to stop.
 */
const SHUTDOWN_DEADLINE_MS = 10_000;

/**
 How often the suite asks Caddy whether it is up yet.
 */
const READY_POLL_MS = 100;

//endregion The block, the lock and the fixture

//region Types

/**
 One response the suite reads, as its assertions need it.

 A header the response does not carry is absent rather than empty, so the
 optional members are how absence is spelled here.
 */
type ServedResponse = {
  readonly status: number;
  readonly body: string;
  readonly cacheControl?: string;
  readonly tlsProtocol?: string;
};

/**
 A running Caddy serving the block, and how to stop it.
 */
type ServedBlock = AsyncDisposable & {
  readonly servesTls: boolean;
  readonly request: (path: string,) => Promise<ServedResponse>;
};

//endregion Types

//region Reading the configuration

/**
 Tells a plain object, as `JSON.parse` produces one, from every other value.

 @param value - any parsed JSON value

 @returns `true` when the value is an object with named members
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object') && (value !== null) && (!Array.isArray(value,));
}

/**
 Splits a Caddyfile line into its words, as the parser sees them.

 @param line - one line of a Caddyfile

 @returns the line's words with the leading and trailing space removed
 */
function caddyfileWords({ line, }: { readonly line: string; },): string[] {
  return line
    .replaceAll(CADDYFILE_WHITESPACE[0], CADDYFILE_WHITESPACE[1],)
    .trim()
    .split(CADDYFILE_WHITESPACE[1],)
    .filter(word => word !== '');
}

/**
 Reads the document root the block declares.

 @param blockText - the checked-in block's text

 @returns the root path, exactly as the block writes it

 @throws Error when the block declares no root
 */
function declaredRootOf({ blockText, }: { readonly blockText: string; },): string {
  for (const line of blockText.split('\n',)) {
    const [
      directive,
      marker,
      declared,
    ] = caddyfileWords({ line, },);
    if (
      (directive === ROOT_DIRECTIVE_WORDS[0])
        && (marker === ROOT_DIRECTIVE_WORDS[1])
        && (declared !== undefined)
    ) {
      return declared;
    }
  }
  throw new Error(`${BLOCK_CONFIG} declares no "root * <path>" line`,);
}

/**
 Redirects every `root` value holding the block's document root to the fixture
 tree, and counts them.

 @param node - any node of the adapted configuration

 @param declaredRoot - the root path the block declares

 @param fixtureRoot - the throwaway tree this run serves

 @returns how many values were redirected

 @example
 ```ts
 const redirected = redirectRoot({ node: config, declaredRoot, fixtureRoot });
 ```
 */
function redirectRoot(
  {
    node,
    declaredRoot,
    fixtureRoot,
  }: {
    readonly node: unknown;
    readonly declaredRoot: string;
    readonly fixtureRoot: string;
  },
): number {
  if (Array.isArray(node,)) {
    return node.reduce<number>(
      (total, child) => total
        + redirectRoot({
          node: child,
          declaredRoot,
          fixtureRoot,
        },),
      0,
    );
  }
  if (!isRecord(node,)) {
    return 0;
  }

  return Object.entries(node,)
    .reduce<number>(
    function redirectMember(total, [key, value,],) {
      if ((key === 'root') && (value === declaredRoot)) {
        node[key] = fixtureRoot;
        return total + 1;
      }
      return total
        + redirectRoot({
          node: value,
          declaredRoot,
          fixtureRoot,
        },);
    },
    0,
    );
}

/**
 Reads every port the adapted configuration listens on.

 @param node - any node of the adapted configuration

 @returns the ports its `listen` entries name, in the order they appear
 */
function listenPorts({ node, }: { readonly node: unknown; },): number[] {
  if (Array.isArray(node,)) {
    return node.flatMap(child => listenPorts({ node: child, },));
  }
  if (!isRecord(node,)) {
    return [];
  }

  return Object.entries(node,)
    .flatMap(function portsOfMember([key, value,],) {
      if ((key !== 'listen') || (!Array.isArray(value,))) {
        return listenPorts({ node: value, },);
      }
      return value
        .filter((address,): address is string => (typeof address) === 'string')
        .map(address => Number(address.slice(address.lastIndexOf(':',) + 1,),))
        .filter(port => Number.isInteger(port,));
    },);
}

/**
 Reads the port Caddy treats as its TLS port.

 @param config - the adapted configuration

 @returns the configured `https_port`

 @throws Error when the adaptation configures none, which a wrapper here always does
 */
function httpsPortOf({ config, }: { readonly config: unknown; },): number {
  const http = isRecord(config,)
    ? config.apps
    : undefined;
  const app = isRecord(http,)
    ? http.http
    : undefined;
  const port = isRecord(app,)
    ? app.https_port
    : undefined;
  if ((typeof port) !== 'number') {
    throw new Error('the adapted configuration sets no https_port',);
  }
  return port;
}

/**
 Moves every listener of the adapted configuration onto one port.

 Only a Caddyfile that names its own port is moved, because that port belongs to
 whoever wrote it and another server on the machine may already hold it.

 @param node - any node of the adapted configuration

 @param port - the port every listener must use

 @returns how many listener addresses were moved
 */
function redirectListen(
  {
    node,
    port,
  }: {
    readonly node: unknown;
    readonly port: number;
  },
): number {
  if (Array.isArray(node,)) {
    return node.reduce<number>(
      (total, child) => total
        + redirectListen({
          node: child,
          port,
        },),
      0,
    );
  }
  if (!isRecord(node,)) {
    return 0;
  }

  return Object.entries(node,)
    .reduce<number>(
    function moveMember(total, [key, value,],) {
      if ((key !== 'listen') || (!Array.isArray(value,))) {
        return total
          + redirectListen({
            node: value,
            port,
          },);
      }
      return total
        + value.reduce<number>(
          function moveAddress(moved, address, index,) {
            if ((typeof address) !== 'string') {
              return moved;
            }
            value[index] = `:${String(port,)}`;
            return moved + 1;
          },
          0,
        );
    },
    0,
    );
}

/**
 Reads the Caddy release a parsed toolchain lock names.

 @param lock - parsed `toolchain.lock.json`

 @returns the version string the lock records for Caddy

 @throws Error when the lock names no Caddy version
 */
function lockedCaddyVersion({ lock, }: { readonly lock: unknown; },): string {
  const tools = isRecord(lock,)
    ? lock.tools
    : undefined;
  const caddy = isRecord(tools,)
    ? tools.caddy
    : undefined;
  const version = isRecord(caddy,)
    ? caddy.version
    : undefined;
  if ((typeof version) !== 'string') {
    throw new Error(`${TOOLCHAIN_LOCK} names no caddy version`,);
  }
  return version;
}

//endregion Reading the configuration

//region Asking Caddy about the machine

/**
 Asks the operating system for a port nothing holds, then releases it.

 @returns a port number nothing held when it was asked for
 */
async function freePort(): Promise<number> {
  const { promise, resolve: resolvePort, reject: rejectPort, } = Promise
    .withResolvers<number>();
  const server = createServer();
  server.once('error', rejectPort,);
  server.listen(
    0,
    '127.0.0.1',
    function reportPort(): void {
      const address = server.address() as { readonly port: number; };
      server.close(function released(): void {
        resolvePort(address.port,);
      },);
    },
  );
  return promise;
}

/**
 Runs a command to completion and returns what it printed on standard output.

 @param command - program to run

 @param args - its arguments

 @param cwd - directory to run it in

 @returns its standard output

 @throws when the command exits non-zero, with the error the runner prints
 */
async function runToCompletion(
  {
    command,
    args,
    cwd,
  }: {
    readonly command: string;
    readonly args: readonly string[];
    readonly cwd: string;
  },
): Promise<string> {
  const { stdout, } = await spawn(
    command,
    [...args,],
    {
      cwd,
      timeout: STARTUP_DEADLINE_MS,
    },
  );
  return stdout;
}

//endregion Asking Caddy about the machine

//region Serving the block

/**
 Writes the throwaway tree the served block reads its pages from.

 @param fixtureRoot - the directory the block's document root is redirected to
 */
async function writeFixture(
  { fixtureRoot, }: { readonly fixtureRoot: string; },
): Promise<void> {
  await mkdir(
    join(
      fixtureRoot,
      'en',
    ),
    { recursive: true, },
  );
  await Promise.all(FIXTURE_FILES.map(function writeOne({ file, body, },) {
    return writeFile(
      join(
        fixtureRoot,
        file,
      ),
      body,
      'utf8',
    );
  },),);
}

/**
 Asks for one path over the transport the served configuration listens with.

 @param port - the port the served configuration listens on

 @param path - the request path

 @param secure - whether that port terminates TLS

 @returns a request that has not been sent yet
 */
function requestFor(
  {
    port,
    path,
    secure,
  }: {
    readonly port: number;
    readonly path: string;
    readonly secure: boolean;
  },
): ClientRequest {
  // The site block's own host name, so a request reaches the site rather than
  // whatever else the loopback address serves.
  const headers = { host: SITE_HOST, };
  if (!secure) {
    return httpRequest({
      host: '127.0.0.1',
      port,
      path,
      method: 'GET',
      headers,
    },);
  }
  return httpsRequest({
    host: '127.0.0.1',
    port,
    path,
    method: 'GET',
    servername: SITE_HOST,
    headers,
    // The block's certificate comes from this run's own local authority, which
    // nothing else trusts; these assertions are about headers, bodies and the
    // negotiated protocol, never about the certificate chain.
    rejectUnauthorized: false,
  },);
}

/**
 Starts Caddy on a Caddyfile over a throwaway tree.

 @param blockConfig - the Caddyfile to serve; the checked-in block in the suite
 below, and any candidate block a person wants read the same way

 @param runRoot - this run's own directory, where Caddy's wrapper and state live

 @param fixtureRoot - the throwaway tree the block's document root is redirected to,
 already holding the fixture pages

 @returns the running server and its request helper
 */
async function serveBlock(
  {
    blockConfig,
    runRoot,
    fixtureRoot,
  }: {
    readonly blockConfig: string;
    readonly runRoot: string;
    readonly fixtureRoot: string;
  },
): Promise<ServedBlock> {
  const httpPort = await freePort();
  const httpsPort = await freePort();
  const declaredRoot = declaredRootOf(
    { blockText: await readFile(
      blockConfig,
      'utf8',
    ), },
  );

  // Caddy's own temporary folder, kept inside this run's tree rather than inherited.
  await mkdir(
    join(
      runRoot,
      'tmp',
    ),
    { recursive: true, },
  );

  // The wrapper is the first file Caddy reads: global options a runner can honour,
  // and the block itself, imported unchanged. `skip_install_trust` keeps Caddy from
  // installing its local root certificate in this machine's trust store, which would
  // ask the desktop for a password.
  const wrapperConfig = join(
    runRoot,
    'wrapper.Caddyfile',
  );
  await writeFile(
    wrapperConfig,
    `{
	admin off
	skip_install_trust
	local_certs
	http_port ${String(httpPort,)}
	https_port ${String(httpsPort,)}
}
import ${blockConfig}
`,
    'utf8',
  );

  const config: unknown = JSON.parse(await runToCompletion({
    command: 'caddy',
    args: ['adapt', '--config', wrapperConfig, '--adapter', 'caddyfile',],
    cwd: runRoot,
  },),);

  const redirectedRoots = redirectRoot({
    node: config,
    declaredRoot,
    fixtureRoot,
  },);
  if (redirectedRoots !== 1) {
    throw new Error(
      `the adapted configuration holds ${String(redirectedRoots,)} values of ${declaredRoot}, expected one`,
    );
  }

  // One listener, because the block is one site. Its port is Caddy's TLS port
  // unless the Caddyfile named a port of its own, and then the server is plain
  // HTTP on a port this run must choose because the named one may be held.
  const listenedPorts = listenPorts({ node: config, },);
  const [listenedPort,] = listenedPorts;
  if ((listenedPort === undefined) || (listenedPorts.length !== 1)) {
    throw new Error(
      `expected one listening port, found ${listenedPorts.join(', ') || 'none'}`,
    );
  }
  const servesTls = listenedPort === httpsPortOf({ config, },);
  const servedPort = servesTls
    ? listenedPort
    : await freePort();
  if (!servesTls) {
    const moved = redirectListen({
      node: config,
      port: servedPort,
    },);
    if (moved !== listenedPorts.length) {
      throw new Error(
        `moved ${String(moved,)} listeners of ${String(listenedPorts.length,)}`,
      );
    }
  }

  const servedConfig = join(
    runRoot,
    'served.json',
  );
  await writeFile(
    servedConfig,
    JSON.stringify(config,),
    'utf8',
  );

  const collected: string[] = [];
  function collectOutput(chunk: Buffer,): void {
    collected.push(chunk.toString('utf8',),);
  }
  function outputText(): string {
    return collected.join('',);
  }

  const child: ChildProcess = spawnChild(
    'caddy',
    ['run', '--config', servedConfig,],
    {
      cwd: runRoot,
      // A minimal environment: Caddy keeps its local certificate authority and any
      // other state inside this run's tree, and inherits no session-bus address
      // through which it could reach the desktop's services.
      env: {
        PATH: process.env.PATH ?? '',
        HOME: runRoot,
        XDG_DATA_HOME: join(
          runRoot,
          'data',
        ),
        XDG_CONFIG_HOME: join(
          runRoot,
          'config',
        ),
        TMPDIR: join(
          runRoot,
          'tmp',
        ),
      },
      stdio: ['ignore', 'pipe', 'pipe',],
    },
  );
  child.stdout?.on('data', collectOutput,);
  child.stderr?.on('data', collectOutput,);

  function isRunning(): boolean {
    return (child.exitCode === null) && (child.signalCode === null);
  }

  async function requestPath(path: string,): Promise<ServedResponse> {
    const { promise, resolve: resolveResponse, reject: rejectResponse, } = Promise
      .withResolvers<ServedResponse>();
    const req = requestFor({
      port: servedPort,
      path,
      secure: servesTls,
    },);
    req.once(
      'response',
      function answered(res,): void {
        const cacheHeader = res.headers['cache-control'];
        const protocol = res.socket instanceof TLSSocket
          ? res.socket.getProtocol()
          : null;
        const chunks: string[] = [];
        res.setEncoding('utf8',);
        res.on(
          'data',
          function collect(chunk: string,): void {
            chunks.push(chunk,);
          },
        );
        res.on(
          'end',
          function done(): void {
            resolveResponse({
              status: res.statusCode ?? 0,
              body: chunks.join('',),
              ...((typeof cacheHeader) === 'string' ? { cacheControl: cacheHeader, } : {}),
              ...(protocol !== null ? { tlsProtocol: protocol, } : {}),
            },);
          },
        );
      },
    );
    req.once('error', rejectResponse,);
    req.end();
    return promise;
  }

  async function waitUntilAnswers({ deadline, }: { readonly deadline: number; },): Promise<void> {
    if (!isRunning()) {
      throw new Error(`caddy exited before answering:\n${outputText()}`,);
    }
    try {
      await requestPath('/',);
    }
    catch (error) {
      if (Date.now() > deadline) {
        throw new Error(
          `caddy did not answer within ${String(STARTUP_DEADLINE_MS,)} ms:\n${outputText()}`,
          { cause: error, },
        );
      }
      // One attempt follows the last, so this is a retry rather than a loop over
      // work that could run at once.
      await delay(READY_POLL_MS,);
      await waitUntilAnswers({ deadline, },);
    }
  }

  try {
    await waitUntilAnswers({ deadline: Date.now() + STARTUP_DEADLINE_MS, },);
  }
  catch (error) {
    // The server is the caller's only through the object returned below, so a start
    // that fails must stop it here or the process outlives the run.
    await stopServer();
    throw error;
  }

  /**
   Stops the server and waits for it to be gone, so no process outlives the suite.
   */
  async function stopServer(): Promise<void> {
    if (!isRunning()) {
      return;
    }
    const { promise: gone, resolve: resolveGone, } = Promise.withResolvers<void>();
    child.once(
      'exit',
      function ended(): void {
        resolveGone();
      },
    );
    const { promise: expired, resolve: resolveExpired, } = Promise.withResolvers<void>();
    // Unreferenced so a server that exits at once leaves no timer holding the run open.
    setTimeout(
      resolveExpired,
      SHUTDOWN_DEADLINE_MS,
    ).unref();
    child.kill('SIGTERM',);
    await Promise.race([gone, expired,],);
    if (isRunning()) {
      child.kill('SIGKILL',);
    }
  }

  return {
    servesTls,
    request: requestPath,
    [Symbol.asyncDispose]: stopServer,
  };
}

//endregion Serving the block

//region The suite

/**
 The Caddyfile this run serves.

 The suite serves the checked-in block, or the path given as its first argument,
 which is how a candidate block is read by exactly these assertions; the file
 this repository served before the site block landed was shown failing here
 that way.
 */
const SERVED_CONFIG = resolve(
  process.argv[2]
    ?? BLOCK_CONFIG,
);

// The fixture outlives the server, so both are created here rather than inside
// `serveBlock`: a tree the starting function disposes on return would be gone
// before the first request, and every page would answer 404.
await using fixture = await mkdtempDisposable(
  join(
    scratchRoot(),
    'caddy-site-block-',
  ),
);
const FIXTURE_ROOT = join(
  fixture.path,
  'dist',
);
await writeFixture({ fixtureRoot: FIXTURE_ROOT, },);
await using served = await serveBlock({
  blockConfig: SERVED_CONFIG,
  runRoot: fixture.path,
  fixtureRoot: FIXTURE_ROOT,
},);

await describe({
  name: 'the checked-in Caddy site block',
  timeout: STARTUP_DEADLINE_MS + SHUTDOWN_DEADLINE_MS,
  children: [
    it({
      name: 'serves the root index with no-cache',
      fn: async function servesRootIndex(): Promise<void> {
        const response = await served.request('/',);

        expect(response.status,).toBe(200,);
        expect(response.body,).toBe(ROOT_INDEX_BODY,);
        expect(response.cacheControl,).toBe(NO_CACHE,);
      },
    },),
    it({
      name: 'serves the language index with no-cache',
      fn: async function servesLanguageIndex(): Promise<void> {
        const response = await served.request('/en',);

        expect(response.status,).toBe(200,);
        expect(response.body,).toBe(ENGLISH_INDEX_BODY,);
        expect(response.cacheControl,).toBe(NO_CACHE,);
      },
    },),
    it({
      name: 'serves a clean URL with no-cache',
      fn: async function servesCleanUrl(): Promise<void> {
        const response = await served.request('/en/about',);

        expect(response.status,).toBe(200,);
        expect(response.body,).toBe(ABOUT_PAGE_BODY,);
        expect(response.cacheControl,).toBe(NO_CACHE,);
      },
    },),
    it({
      name: 'serves an explicit .html path with no-cache',
      fn: async function servesExplicitHtml(): Promise<void> {
        const response = await served.request('/en/about.html',);

        expect(response.status,).toBe(200,);
        expect(response.body,).toBe(ABOUT_PAGE_BODY,);
        expect(response.cacheControl,).toBe(NO_CACHE,);
      },
    },),
    it({
      name: 'serves a fingerprinted asset as immutable',
      fn: async function servesHashedAsset(): Promise<void> {
        const response = await served.request(`/${HASHED_ASSET}`,);

        expect(response.status,).toBe(200,);
        expect(response.body,).toBe(HASHED_ASSET_BODY,);
        expect(response.cacheControl,).toBe(IMMUTABLE,);
      },
    },),
    it({
      name: 'answers a missing page with the not-found body and no-store',
      fn: async function missingPage(): Promise<void> {
        const response = await served.request('/en/no-such-page',);

        expect(response.status,).toBe(404,);
        expect(response.cacheControl,).toBe(NO_STORE,);
        expect(response.body,).toBe(NOT_FOUND_BODY,);
      },
    },),
    it({
      name: 'answers the webhook path from an address outside GitHub\'s ranges with the not-found page',
      fn: async function webhookPathRefusedElsewhere(): Promise<void> {
        /**
         The suite's own client connects from the loopback address, which is no GitHub webhook range, so the block must
         answer as for any missing page and never proxy to the receiver (whose absence would show as a 502).
         */
        const response = await served.request('/hooks/aquati-cat-sysupdate',);

        expect(response.status,).toBe(404,);
        expect(response.cacheControl,).toBe(NO_STORE,);
        expect(response.body,).toBe(NOT_FOUND_BODY,);
      },
    },),
    it({
      name: 'answers a missing fingerprinted asset with no-store, never immutable',
      fn: async function missingHashedAsset(): Promise<void> {
        const response = await served.request(`/missing.${FINGERPRINT}.css`,);

        expect(response.status,).toBe(404,);
        expect(response.cacheControl,).toBe(NO_STORE,);
        expect(response.body,).toBe(NOT_FOUND_BODY,);
      },
    },),
    it({
      name: 'negotiates TLS 1.3, which the tls13 import carries into the policy',
      skip: served.servesTls
        ? false
        : 'the served Caddyfile terminates no TLS',
      fn: async function negotiatesTls13(): Promise<void> {
        const response = await served.request('/',);

        expect(response.tlsProtocol,).toBe('TLSv1.3',);
      },
    },),
    it({
      name: 'serves the Caddy release the toolchain lock names',
      fn: async function servesLockedCaddy(): Promise<void> {
        const locked = lockedCaddyVersion({
          lock: JSON.parse(
            await readFile(
              TOOLCHAIN_LOCK,
              'utf8',
            ),
          ),
        },);

        const printed = await runToCompletion({
          command: 'caddy',
          args: ['version',],
          cwd: PACKAGE_ROOT,
        },);

        expect(printed,).toContain(`v${locked}`,);
      },
    },),
  ],
},);

//endregion The suite
