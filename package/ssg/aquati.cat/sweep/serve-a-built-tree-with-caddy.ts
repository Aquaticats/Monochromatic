/**
 Serves one built tree on loopback with `caddy`, and ends the server when the sweeping scope ends.

 The tree is served with the request shape the checked-in site block gives: `try_files` for clean
 URLs, `file_server { precompressed }` for the `.zst` companions, and `Cache-Control: no-cache` on
 everything a fingerprinted name does not make immutable. The wrapper Caddyfile owns only the
 transport (`admin off`, `auto_https off`, one loopback address) and this tree's root, so nothing
 here can serve a different document than the block would.

 When `test:caddy-block` and `caddy-site-block/Caddyfile` land, this file should import that block
 through a wrapper of the same shape instead of writing the route itself; on this branch neither
 exists, and `run-the-sweep-over-a-build.ts` says so too.

 @module
 */

import { spawn } from 'node:child_process';
import {
  mkdir,
  writeFile
} from 'node:fs/promises';
import { createServer } from 'node:net';
import { join } from 'node:path';
import { setTimeout as wait } from 'node:timers/promises';

/**
 How long `caddy` gets to answer its first request before the sweep gives up on it.

 A Caddy with no certificate work starts in well under a second on this machine; thirty seconds
 leaves room for a cold toolchain binary and still fails loudly rather than sweeping nothing.
 */
const SERVER_START_DEADLINE_MILLISECONDS = 30_000;

/**
 How long a started `caddy` gets to end after `SIGTERM` before the sweep sends `SIGKILL`.
 */
const SERVER_STOP_DEADLINE_MILLISECONDS = 10_000;

/**
 How long the sweep waits between two looks at a stopping server, in milliseconds.
 */
const SERVER_STOP_POLL_MILLISECONDS = 50;

/**
 How long one readiness probe of the server may take.
 */
const READINESS_PROBE_TIMEOUT_MILLISECONDS = 5_000;

/**
 How long the sweep waits between readiness probes.
 */
const READINESS_PROBE_INTERVAL_MILLISECONDS = 100;

/**
 A build served on loopback, with the cleanup the sweeping scope runs at its end.

 @internal
 */
export type ServedBuild = {
  /**
   Origin to open pages against, without a trailing slash.
   */
  readonly baseUrl: string;
  /**
   Port the server listens on.
   */
  readonly port: number;
  /**
   Stops the server, when the sweeping scope ends.
   */
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Picks a port the loopback interface has free, by binding one and letting it go.

 @returns The port number.
 */
async function chooseFreePort(): Promise<number> {
  /**
   A server bound only to learn which port the interface offers.
   */
  const probe = createServer();
  /**
   Settles once the probe holds a port.
   */
  const bound = Promise.withResolvers<void>();
  probe.once(
    'listening',
    function settle() {
      bound.resolve();
    },
  );
  probe.listen(
    0,
    '127.0.0.1',
  );
  await bound.promise;
  /**
   What the probe bound, which holds the port number.
   */
  const address = probe.address();
  /**
   Settles once the probe's port is free again.
   */
  const released = Promise.withResolvers<void>();
  probe.close(function settle() {
    released.resolve();
  },);
  await released.promise;
  if ((address === null) || ((typeof address) === 'string')) {
    throw new Error('the free-port probe answered no port',);
  }
  return address.port;
}

/**
 Writes the wrapper Caddyfile that serves one tree on one loopback port.

 @param port - The loopback port to listen on.
 
 @param tree - Absolute path of the built tree to serve.

 @returns The Caddyfile text.
 */
function wrapperCaddyfile({
  port,
  tree,
}: {
  readonly port: number;
  readonly tree: string
},): string {
  return [
    '{',
    '\tadmin off',
    '\tauto_https off',
    '}',
    `http://127.0.0.1:${String(port,)} {`,
    `\troot * "${tree}"`,
    '\ttry_files {path} {path}.html {path}/index.html',
    '\troute {',
    '\t\theader Cache-Control "no-cache"',
    '\t\tfile_server {',
    '\t\t\tprecompressed',
    '\t\t}',
    '\t}',
    '}',
    '',
  ].join('\n',);
}

/**
 Waits, bounded, for the server to answer its own root.

 @param baseUrl - The origin the server answers on.
 
 @param standardErrorSoFar - Everything the server has written to standard error.

 @throws When the server never answered within the start deadline.
 */
async function waitForFirstAnswer({
  baseUrl,
  standardErrorSoFar
}: {
  readonly baseUrl: string;
  readonly standardErrorSoFar: () => string;
}): Promise<void> {
  /**
   When the sweep stops waiting for the server.
   */
  const deadline = Date.now() + SERVER_START_DEADLINE_MILLISECONDS;
  /**
   Why the last probe failed, which a thrown message carries.
   */
  const lastFailure = { text: '', };
  /* oxlint-disable eslint/no-await-in-loop -- the loop is the wait: each probe reads the answer of the one before it, and the pause between them is what lets a started server come up */
  while (Date.now() < deadline) {
    try {
      /**
       The root's answer, which says whether the server is up.
       */
      const answer = await fetch(
        `${baseUrl}/`,
        {
          redirect: 'follow',
          signal: AbortSignal.timeout(READINESS_PROBE_TIMEOUT_MILLISECONDS,),
        },
      );
      await answer.body
        ?.cancel();
      if (answer.ok) return;
      lastFailure.text = `the root answered ${String(answer.status,)}`;
    }
    catch (error) {
      lastFailure.text = String(error,);
    }
    await wait(READINESS_PROBE_INTERVAL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  throw new Error(
    `caddy never answered ${baseUrl} within ${String(SERVER_START_DEADLINE_MILLISECONDS,)} ms: `
      + `${lastFailure.text}\n${standardErrorSoFar()}`,
  );
}

/**
 Stops a started server, and ends it the hard way when it does not stop by itself.

 @param child - The server process this file started.
 
 @param closed - Resolves when the process has ended.
 */
async function stopServer({
  child,
  closed
}: {
  readonly child: ReturnType<typeof spawn>;
  readonly closed: Promise<void>;
}): Promise<void> {
  if (child.exitCode !== null) {
    await closed;
    return;
  }
  child.kill('SIGTERM',);
  /**
   When the sweep stops waiting for a graceful end.
   */
  const giveUpAt = Date.now() + SERVER_STOP_DEADLINE_MILLISECONDS;
  /* oxlint-disable eslint/no-await-in-loop -- the loop is the wait for the signal to be answered, which only the process can report, so the pause between two looks is the whole of its body */
  while ((child.exitCode === null) && (Date.now() < giveUpAt)) {
    await wait(SERVER_STOP_POLL_MILLISECONDS,);
  }
  /* oxlint-enable eslint/no-await-in-loop */
  if (child.exitCode === null) child.kill('SIGKILL',);
  await closed;
}

/**
 Starts `caddy` over one tree, waits for it to answer, and hands back the handle that ends it.

 @param tree - Absolute path of the built tree to serve.
 
 @param outDir - The folder the wrapper Caddyfile and Caddy's own state go in.

 @returns The served build.

 @example
 ```ts
 await using served = await startServedBuild({ tree: 'dist', outDir: '.cache/sweep' });
 ```
 */
export async function startServedBuild({
  tree,
  outDir
}: {
  readonly tree: string;
  readonly outDir: string;
}): Promise<ServedBuild> {
  /**
   The folder the wrapper Caddyfile and Caddy's state live in.
   */
  const serveDir = join(
    outDir,
    'served-by-caddy',
  );
  await mkdir(
    serveDir,
    { recursive: true, },
  );
  /**
   The loopback port this build is served on.
   */
  const port = await chooseFreePort();
  /**
   The wrapper Caddyfile that serves this tree on that port.
   */
  const caddyfilePath = join(
    serveDir,
    'Caddyfile',
  );
  await writeFile(
    caddyfilePath,
    wrapperCaddyfile({
      port,
      tree,
    },),
  );
  /**
   Caddy's own configuration and data folder, kept out of the home folder.
   */
  const caddyState = join(
    serveDir,
    'caddy-state',
  );
  await mkdir(
    caddyState,
    { recursive: true, },
  );

  /**
   The server process this file started and this file stops.
   */
  const child = spawn(
    'caddy',
    [
      'run',
      '--config',
      caddyfilePath,
      '--adapter',
      'caddyfile',
    ],
    {
      stdio: [
        'ignore',
        'pipe',
        'pipe',
      ],
      env: {
        ...process.env,
        XDG_CONFIG_HOME: caddyState,
        XDG_DATA_HOME: caddyState,
      },
    }
  );
  /**
   The server's standard error, which carries the reason it did not start.
   */
  const standardError = child.stderr;
  if (standardError === null) throw new Error('caddy was started without its error stream',);
  standardError.setEncoding('utf8',);
  /**
   The server's standard error as it arrives.
   */
  const collectedError: string[] = [];
  standardError.on(
    'data',
    function collectStandardError(chunk: string,): void {
      collectedError.push(chunk,);
    },
  );
  /**
   Settles when the server process has ended.
   */
  const closed = Promise.withResolvers<void>();
  child.once(
    'close',
    function settle() {
      closed.resolve();
    },
  );
  /**
   The server's standard error so far, for a failure's message.

   @returns Everything the server has written to its error stream, as text.
   */
  function standardErrorSoFar(): string {
    return collectedError.join('',);
  }
  /**
   Origin the pages are opened against.
   */
  const baseUrl = `http://127.0.0.1:${String(port,)}`;

  try {
    await waitForFirstAnswer({
      baseUrl,
      standardErrorSoFar,
    },);
  }
  catch (error) {
    await stopServer({
      child,
      closed: closed.promise,
    },);
    throw error;
  }
  process.stderr
    .write(`serving ${tree} at ${baseUrl}\n`,);
  return {
    baseUrl,
    port,
    [Symbol.asyncDispose]: async function stopTheServer(): Promise<void> {
      await stopServer({
        child,
        closed: closed.promise,
      },);
    },
  };
}
