/**
 Tests for the network assertions `publish:verify` makes, driven against a
 server this suite starts on loopback.

 The server answers two bases from one process, told apart by a path prefix, so
 one run compares a base with itself and the next compares it with a base that
 diverges on one thing at a time: a different build id, a body that is not the
 file the manifest names, a missing immutable class, a 200 where the not-found
 page belongs, and a plain response where a compressed one belongs.

 The zstd answer is real compression through `node:zlib`, with the header Caddy
 sends beside it, so the assertion that reads `Content-Encoding` is exercised
 against bytes that really are shorter than the file. The bodies and the
 manifest are this suite's own fixtures: nothing here claims to be the site's
 own build.

 @module
 */

import { createHash, } from 'node:crypto';
import {
  createServer,
  type IncomingMessage,
  type Server,
  type ServerResponse,
} from 'node:http';
import type { AddressInfo, } from 'node:net';
import { zstdCompressSync, } from 'node:zlib';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  IMMUTABLE_CACHE_CONTROL,
  REVALIDATE_CACHE_CONTROL,
  UsageError,
  VerifyFailedError,
  assertVerifyLines,
  remoteLines,
} from '../dist/final/node/index.mjs';

//region Fixtures

/**
 Ten hex characters, the shape a content fingerprint has, standing for a build's
 own hash.
 */
const FINGERPRINT = 'ff45fb5dc8';

/**
 The fingerprinted asset's own name, as the root page's markup names it.
 */
const ASSET_NAME = `styles.${FINGERPRINT}.css`;

/**
 Build id the manifest these bases serve carries.
 */
const BUILD_ID = '2026.12.03.041500-4f3a1b2c9d0e';

/**
 Body of the root index, whose markup names the fingerprinted asset.

 Long and repetitive on purpose: the compressed assertion needs a body that zstd
 really shrinks, and a forty-byte page would compress to more bytes than it
 started as.
 */
const ROOT_BODY = `<link rel="stylesheet" href="/${ASSET_NAME}">\n${
  '<p>the root index of the fixture build</p>\n'.repeat(40,)
}`;

/**
 Body of the English page, which the route sample asks for by its clean address.
 */
const ABOUT_BODY = '<p>about</p>\n';

/**
 Body of the not-found page, which every missing address must answer with.
 */
const NOT_FOUND_BODY = '<p>nothing here</p>\n';

/**
 Body of the stylesheet, which the immutable class is read from.
 */
const ASSET_BODY = 'body{color:#111}\n';

/**
 Header value both bases send for an error, which is not `no-store`: what a
 mirror sends for an error is measured on the throwaway copies, and the check
 must not assert the origin's class on a mirror.
 */
const MIRROR_ERROR_CLASS = 'no-cache';

/**
 One file both bases serve, with its body.
 */
const FILES = new Map([
  ['index.html', ROOT_BODY,],
  ['en/index.html', '<p>english</p>\n',],
  ['en/about.html', ABOUT_BODY,],
  ['ca/index.html', '<p>catala</p>\n',],
  ['en/tag/design.html', '<p>tag</p>\n',],
  ['en/tag/tools.html', '<p>tools</p>\n',],
  ['404.html', NOT_FOUND_BODY,],
  [ASSET_NAME, ASSET_BODY,],
],);

/**
 Every route the sample asks for, with the key it must answer with.

 The two tag pages are the ones the fixture manifest holds, so the sample derives
 them the way the check does.
 */
const ROUTES = new Map([
  ['/', 'index.html',],
  ['/en', 'en/index.html',],
  ['/en/about', 'en/about.html',],
  ['/ca', 'ca/index.html',],
  ['/en/tag/design', 'en/tag/design.html',],
  ['/en/tag/tools', 'en/tag/tools.html',],
],);

/**
 The path no fixture holds, which every base must answer with the not-found page.

 The check's own missing path is the one it sends; this map only needs a key for
 it, and the answer is the same for any path outside every map above.
 */
const MISSING_PATH = '/en/this-page-holds-a-made-up-word';

/**
 Ways a base can diverge from the origin, one at a time.
 */
type Fault =
  | 'none'
    | 'other-build'
    | 'wrong-body'
    | 'wrong-asset-class'
    | 'found-where-missing'
    | 'plain-where-compressed'
    | 'manifest-missing';

/**
 One served base: the path prefix it answers under and the fault it carries.
 */
type Base = {
  readonly prefix: string;
  readonly fault: Fault;
};

/**
 SHA-256 of one body, as the manifest records a file's digest.

 @param body - the file's contents

 @returns the hex digest the manifest holds
 */
function digestOf(body: string,): string {
  return createHash('sha256',)
    .update(body,)
    .digest('hex',);
}

/**
 The manifest both bases serve, built from the fixture files.

 @returns a manifest shaped as the writer writes one
 */
function fixtureManifest() {
  return {
    schemaVersion: 1,
    build: BUILD_ID,
    commit: '4f3a1b2c9d0e4f3a1b2c9d0e4f3a1b2c9d0e4f3a',
    builtAt: '2026-12-03T04:15:00Z',
    languages: ['ca', 'en',],
    files: Object.fromEntries([...FILES,].map(function toEntry([path, body,],) {
      /**
       The class the file's own name earns, as the writer decides it.
       */
      const cacheControl = path === ASSET_NAME
        ? IMMUTABLE_CACHE_CONTROL
        : REVALIDATE_CACHE_CONTROL;
      return [path, {
        sha256: digestOf(body,),
        bytes: Buffer.byteLength(body,),
        contentType: 'text/plain; charset=utf-8',
        cacheControl,
      },];
    },),),
  };
}

/**
 The manifest one base serves, which differs only in its build id under the
 `other-build` fault.

 @param fault - the fault this base carries

 @returns the manifest it answers with
 */
function manifestFor(fault: Fault,) {
  /**
   The manifest every base starts from.
   */
  const manifest = fixtureManifest();
  if (fault !== 'other-build')
    return manifest;
  return {
    ...manifest,
    build: '2026.12.03.050000-000000000000',
  };
}

/**
 Answer one request for one base.

 @param base - the base the request reached

 @param request - the request Node handed in

 @param response - the response to write

 @returns nothing; the answer is written here
 */
function answer(
  {
    base,
    request,
    response,
  }: {
    readonly base: Base;
    readonly request: IncomingMessage;
    readonly response: ServerResponse;
  },
): void {
  /**
   The body this base answers with for a file, taking the fault into account.
   */
  function bodyFor(key: string,): string {
    /**
     The body the fixture holds for that key.
     */
    const body = FILES.get(key,) ?? '';
    if (base.fault === 'wrong-body')
      return `${body} `;
    return body;
  }
  /**
   The request's path with this base's prefix removed.
   */
  const path = (request.url ?? '/').slice(base.prefix.length,) || '/';
  // CloudFront's web ACL (AWSManagedRulesCommonRuleSet, rule NoUserAgent_HEADER) answers 403 to a request that
  // carries no User-Agent, measured 2026-12-04 on amazon.aquati.cat; this edge answers the same way.
  if ((request.headers['user-agent'] ?? '') === '') {
    response.writeHead(403,);
    response.end('no user agent\n',);
    return;
  }
  if (path === '/site-build.json') {
    if (base.fault === 'manifest-missing') {
      response.writeHead(404,);
      response.end('missing\n',);
      return;
    }
    /**
     The manifest's own text, which the check parses back.
     */
    const text = JSON.stringify(manifestFor(base.fault,),);
    response.writeHead(200, {
      'cache-control': REVALIDATE_CACHE_CONTROL,
      'content-type': 'application/json',
    },);
    response.end(text,);
    return;
  }

  if (path === `/${ASSET_NAME}`) {
    response.writeHead(200, {
      'cache-control': base.fault === 'wrong-asset-class'
        ? REVALIDATE_CACHE_CONTROL
        : IMMUTABLE_CACHE_CONTROL,
      'content-type': 'text/css',
    },);
    response.end(bodyFor(ASSET_NAME,),);
    return;
  }
  /**
   The key this route names, when the fixture holds one.
   */
  const key = ROUTES.get(path,);
  if (key !== undefined) {
    if ((path === '/') && (base.fault === 'plain-where-compressed') && (request.headers['accept-encoding'] === 'zstd')) {
      response.writeHead(200, {
        'cache-control': REVALIDATE_CACHE_CONTROL,
        'content-type': 'text/plain; charset=utf-8',
      },);
      response.end(bodyFor(key,),);
      return;
    }
    response.writeHead(200, {
      'cache-control': REVALIDATE_CACHE_CONTROL,
      'content-type': 'text/html; charset=utf-8',
    },);
    response.end(bodyFor(key,),);
    return;
  }
  if (path === MISSING_PATH) {
    if (base.fault === 'found-where-missing') {
      response.writeHead(200, {
        'cache-control': REVALIDATE_CACHE_CONTROL,
      },);
      response.end(NOT_FOUND_BODY,);
      return;
    }
    response.writeHead(404, {
      'cache-control': (base.prefix === '/origin')
        ? 'no-store'
        : MIRROR_ERROR_CLASS,
    },);
    response.end(bodyFor('404.html',),);
    return;
  }
  response.writeHead(404, {
    'cache-control': MIRROR_ERROR_CLASS,
  },);
  response.end(NOT_FOUND_BODY,);
}

/**
 Answer a request for the origin's root page when the request accepts zstd.

 The origin's own answer is the one real compression in this suite: it is what
 makes the "shorter than the file" assertion mean something, and the header it
 sets is the one this block sends.

 @param request - the request Node handed in

 @param response - the response to write

 @returns true when this function answered, false when it left the request for
   the plain answer
 */
function answerCompressed(
  {
    base,
    request,
    response,
  }: {
    readonly base: Base;
    readonly request: IncomingMessage;
    readonly response: ServerResponse;
  },
): boolean {
  if ((request.headers['accept-encoding'] !== 'zstd') || (request.url !== '/origin/') || (base.fault === 'plain-where-compressed'))
    return false;
  response.writeHead(200, {
    'cache-control': REVALIDATE_CACHE_CONTROL,
    'content-type': 'text/html; charset=utf-8',
    'content-encoding': 'zstd',
  },);
  response.end(
    zstdCompressSync(Buffer.from(ROOT_BODY,),),
  );
  return true;
}

/**
 Start the fixture server, answering the bases it is given.

 @param bases - every base, with its prefix and its fault

 @returns the server and the address every base is reachable at
 */
async function startServer({ bases, }: { readonly bases: readonly Base[]; },): Promise<
  { readonly address: string; readonly [Symbol.asyncDispose]: () => Promise<void>; }
  > {
  /**
   The server, answering one base per prefix.
   */
  const server = createServer(function onRequest(request, response,) {
    /**
     The base whose prefix this request's path starts with.
     */
    const base = bases.find(function matches(candidate: Base,) {
      return (request.url ?? '').startsWith(`${candidate.prefix}/`,);
    },);
    if (base === undefined) {
      response.writeHead(500,);
      response.end('no base\n',);
      return;
    }
    if (answerCompressed({
      base,
      request,
      response,
    },)) {
      return;
    }
    answer({
      base,
      request,
      response,
    },);
  },);
  /**
   The port the server was given, read once it listens.
   */
  await new Promise<void>(function listen(resolve: () => void,) {
    server.listen(
      0,
      '127.0.0.1',
      function onListening() {
        resolve();
      },
    );
  },);
  /**
   The port the operating system chose, so two suites never collide.
   */
  const {port} = (server.address() as AddressInfo);
  return {
    address: `http://127.0.0.1:${String(port,)}`,
    async [Symbol.asyncDispose]() {
      await stopServer(server,);
    },
  };
}

/**
 Stop a server and wait for it to be gone.

 @param server - the server to close

 @returns nothing; the close is awaited here
 */
async function stopServer(server: Server,): Promise<void> {
  await new Promise<void>(function close(resolve: () => void,) {
    server.close(function onClosed() {
      resolve();
    },);
  },);
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: remoteLines.name,
      children: [
        it({
          name: 'passes every assertion when both bases serve one build',
          fn: async () => {
            /**
             The two bases, neither carrying a fault.
             */
            const bases = [{ prefix: '/origin', fault: 'none', }, { prefix: '/mirror', fault: 'none', },] as const;
            /**
             The fixture server, closed when this test ends.
             */
            await using origin = await startServer({ bases, },);
              /**
               Every assertion the check made.
               */
            const lines = await remoteLines({
              build: BUILD_ID,
              bases: [`${origin.address}/origin`, `${origin.address}/mirror`,],
              origin: `${origin.address}/origin`,
            },);
              /**
               The assertions that failed, for a failure line that says which.
               */
            const failed = lines.filter(function isFailed(line,) {
              return !line.ok;
            },);
            expect(failed.map(function toMessage(line,) {
              return line.message;
            },),).toStrictEqual([],);
            assertVerifyLines(lines,);
          },
        },),
        it({
          name: 'fails the build-id assertion when a base answers another build',
          fn: async () => {
            /**
             The two bases, the second answering another build id.
             */
            const bases = [{ prefix: '/origin', fault: 'none', }, { prefix: '/mirror', fault: 'other-build', },] as const;
            /**
             The fixture server, closed when this test ends.
             */
            await using origin = await startServer({ bases, },);
              /**
               Every assertion the check made.
               */
            const lines = await remoteLines({
              build: BUILD_ID,
              bases: [`${origin.address}/origin`, `${origin.address}/mirror`,],
              origin: `${origin.address}/origin`,
            },);
              /**
               The failed lines, which must name the build that base answered.
               */
            const failed = lines.filter(function isFailed(line,) {
              return !line.ok;
            },);
            expect(failed,).toHaveLength(1,);
            expect(failed[0]?.message,).toContain('2026.12.03.050000-000000000000',);
          },
        },),
        it({
          name: 'fails the read assertions for a base that answers no manifest',
          fn: async () => {
            /**
             The two bases, the second answering 404 for the manifest.
             */
            const bases = [{ prefix: '/origin', fault: 'none', }, { prefix: '/mirror', fault: 'manifest-missing', },] as const;
            /**
             The fixture server, closed when this test ends.
             */
            await using origin = await startServer({ bases, },);
              /**
               Every assertion the check made.
               */
            const lines = await remoteLines({
              build: BUILD_ID,
              bases: [`${origin.address}/origin`, `${origin.address}/mirror`,],
              origin: `${origin.address}/origin`,
            },);
              /**
               The failed lines, of which the unreadable manifest is one.
               */
            const failed = lines.filter(function isFailed(line,) {
              return !line.ok;
            },);
            expect(failed,).toHaveLength(1,);
            expect(failed[0]?.message,).toContain('404',);
          },
        },),
        it({
          name: 'fails a route whose body is not the file the manifest names',
          fn: async () => {
            /**
             The two bases, the second answering bodies a byte longer.
             */
            const bases = [{ prefix: '/origin', fault: 'none', }, { prefix: '/mirror', fault: 'wrong-body', },] as const;
            /**
             The fixture server, closed when this test ends.
             */
            await using origin = await startServer({ bases, },);
              /**
               Every assertion the check made.
               */
            const lines = await remoteLines({
              build: BUILD_ID,
              bases: [`${origin.address}/mirror`,],
              origin: `${origin.address}/mirror`,
            },);
              /**
               The failed lines, which must be one for every route and the asset.
               */
            const failed = lines.filter(function isFailed(line,) {
              return !line.ok;
            },);
            expect(failed.length,).toBeGreaterThanOrEqual(ROUTES.size,);
            expect(failed[0]?.message,).toContain('sha256',);
          },
        },),
        it({
          name: 'fails the immutable class when a base demotes the asset',
          fn: async () => {
            /**
             The two bases, the second answering the asset with no-cache.
             */
            const bases = [{ prefix: '/origin', fault: 'none', }, { prefix: '/mirror', fault: 'wrong-asset-class', },] as const;
            /**
             The fixture server, closed when this test ends.
             */
            await using origin = await startServer({ bases, },);
              /**
               Every assertion the check made.
               */
            const lines = await remoteLines({
              build: BUILD_ID,
              bases: [`${origin.address}/origin`, `${origin.address}/mirror`,],
              origin: `${origin.address}/origin`,
            },);
              /**
               The failed lines, which must name the mirror's own asset address.
               */
            const failed = lines.filter(function isFailed(line,) {
              return !line.ok;
            },);
            expect(failed,).toHaveLength(1,);
            expect(failed[0]?.message,).toContain(ASSET_NAME,);
            expect(failed[0]?.message,).toContain(REVALIDATE_CACHE_CONTROL,);
          },
        },),
        it({
          name: 'fails the not-found assertion for a base that answers 200',
          fn: async () => {
            /**
             The two bases, the second answering a page where the not-found page
             belongs.
             */
            const bases = [{ prefix: '/origin', fault: 'none', }, { prefix: '/mirror', fault: 'found-where-missing', },] as const;
            /**
             The fixture server, closed when this test ends.
             */
            await using origin = await startServer({ bases, },);
              /**
               Every assertion the check made.
               */
            const lines = await remoteLines({
              build: BUILD_ID,
              bases: [`${origin.address}/origin`, `${origin.address}/mirror`,],
              origin: `${origin.address}/origin`,
            },);
              /**
               The failed lines, which must name the status that base answered.
               */
            const failed = lines.filter(function isFailed(line,) {
              return !line.ok;
            },);
            expect(failed,).toHaveLength(1,);
            expect(failed[0]?.message,).toContain('status 200',);
          },
        },),
        it({
          name: 'fails the compressed assertion when the origin answers plain bytes',
          fn: async () => {
            /**
             The one base, its compressed answer replaced by a plain one.
             */
            const bases = [{ prefix: '/origin', fault: 'plain-where-compressed', },] as const;
            /**
             The fixture server, closed when this test ends.
             */
            await using origin = await startServer({ bases, },);
              /**
               Every assertion the check made.
               */
            const lines = await remoteLines({
              build: BUILD_ID,
              bases: [`${origin.address}/origin`,],
              origin: `${origin.address}/origin`,
            },);
              /**
               The compressed assertion, which is the check's own positive
               control and must fail here.
               */
            const compressed = lines.find(function isCompressed(line,) {
              return line.message.includes('Accept-Encoding: zstd',);
            },);
            expect(compressed?.ok,).toBe(false,);
            expect(compressed?.message,).toContain('zstd',);
          },
        },),
        it({
          name: 'makes the same lines as a run with an origin, except the two the origin alone can pass',
          fn: async () => {
            /**
             The two bases, the first answering what an origin answers.
             */
            const bases = [{ prefix: '/origin', fault: 'none', }, { prefix: '/mirror', fault: 'none', },] as const;
            /**
             The fixture server, closed when this test ends.
             */
            await using fixture = await startServer({ bases, },);
            /**
             The address of the base that answers the origin's own classes.
             */
            const originAddress = `${fixture.address}/origin`;
            /**
             The address of the base that answers what a mirror answers.
             */
            const mirrorAddress = `${fixture.address}/mirror`;
            /**
             Every assertion a run that names the origin among its bases made.
             */
            const withOrigin = await remoteLines({
              build: BUILD_ID,
              bases: [originAddress, mirrorAddress,],
              origin: originAddress,
            },);
            /**
             Every assertion a run that says no base is the origin made.
             */
            const withoutOrigin = await remoteLines({
              build: BUILD_ID,
              bases: [originAddress, mirrorAddress,],
              mirrorsOnly: true,
            },);
            /**
             Whether one line is one of the two assertions only the origin can
             pass: the error page's `no-store`, and the compressed control.

             @param message - one assertion's own line

             @returns true when no mirror can pass that line
             */
            function isOriginOnly(message: string,): boolean {
              return message.includes('expected no-store on the origin',)
                || message.includes('Accept-Encoding: zstd',);
            }
            /**
             Every assertion only the origin can pass, which the first run made
             and the second left out.
             */
            const originOnly = withOrigin.filter(function onlyOrigin(line,) {
              return isOriginOnly(line.message,);
            },);
            expect(originOnly,).toHaveLength(2,);
            expect(withoutOrigin.map(function toMessage(line,) {
              return line.message;
            },),).toStrictEqual(withOrigin
              .filter(function wrapperIsNotOriginOnly(line,) {
                return !isOriginOnly(line.message,);
              },)
              .map(function toMessage(line,) {
                return line.message;
              },),);
            assertVerifyLines(withoutOrigin,);
          },
        },),
        it({
          name: 'passes a mirror whose error page is no-cache and whose root answers plain bytes, once no base is the origin',
          fn: async () => {
            /**
             The one base, answering what a mirror answers.
             */
            const bases = [{ prefix: '/mirror', fault: 'none', },] as const;
            /**
             The fixture server, closed when this test ends.
             */
            await using fixture = await startServer({ bases, },);
            /**
             That base's own address.
             */
            const mirror = `${fixture.address}/mirror`;
            /**
             What it answers when it is named the origin, which is the two
             failed lines a run against one mirror reported.
             */
            const asOrigin = await remoteLines({
              build: BUILD_ID,
              bases: [mirror,],
              origin: mirror,
            },);
            /**
             The lines it failed, which must be the error class and the
             compressed control and nothing else.
             */
            const failedAsOrigin = asOrigin.filter(function isFailed(line,) {
              return !line.ok;
            },)
              .map(function toMessage(line,) {
                return line.message;
              },);
            expect(failedAsOrigin,).toHaveLength(2,);
            expect(
              failedAsOrigin.some(function namesErrorClass(message,) {
                return message.includes('expected no-store on the origin',);
              },),
            ).toBe(true,);
            expect(
              failedAsOrigin.some(function namesEncoding(message,) {
                return message.includes('Accept-Encoding: zstd',);
              },),
            ).toBe(true,);
            /**
             What the same base answers once no base is the origin.
             */
            const asMirror = await remoteLines({
              build: BUILD_ID,
              bases: [mirror,],
              mirrorsOnly: true,
            },);
            expect(asMirror.filter(function isFailed(line,) {
              return !line.ok;
            },)
              .map(function toMessage(line,) {
                return line.message;
              },),).toStrictEqual([],);
            assertVerifyLines(asMirror,);
          },
        },),
        it({
          name: 'refuses a base that names no name to ask',
          fn: async () => {
            /**
             The failure an empty base list raised.
             */
            let thrown: unknown;
            try {
              await remoteLines({
                build: BUILD_ID,
                bases: [],
                origin: '',
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect((thrown as Error).message,).toContain('--base',);
          },
        },),
        it({
          name: 'refuses an origin that is not one of the bases',
          fn: async () => {
            /**
             The failure a mismatched origin raised.
             */
            let thrown: unknown;
            try {
              await remoteLines({
                build: BUILD_ID,
                bases: ['http://127.0.0.1:1/one',],
                origin: 'http://127.0.0.1:1/two',
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect((thrown as Error).message,).toContain('not one of the bases',);
          },
        },),
        it({
          name: 'refuses mirrors-only beside an origin',
          fn: async () => {
            /**
             The failure a run given both raised.
             */
            let thrown: unknown;
            try {
              await remoteLines({
                build: BUILD_ID,
                bases: ['http://127.0.0.1:1/one',],
                origin: 'http://127.0.0.1:1/one',
                mirrorsOnly: true,
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBeInstanceOf(UsageError,);
            expect((thrown as Error).message,).toContain('--mirrors-only',);
            expect((thrown as Error).message,).toContain('--origin',);
          },
        },),
        it({
          name: 'refuses a run that names neither an origin nor mirrors-only',
          fn: async () => {
            /**
             The failure a run that named neither raised.
             */
            let thrown: unknown;
            try {
              await remoteLines({
                build: BUILD_ID,
                bases: ['http://127.0.0.1:1/one',],
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBeInstanceOf(UsageError,);
            expect((thrown as Error).message,).toContain('--origin',);
            expect((thrown as Error).message,).toContain('--mirrors-only',);
          },
        },),
      ],
    },),

    describe({
      name: VerifyFailedError.name,
      children: [
        it({
          name: 'names every failed line and the count of assertions run',
          fn: async () => {
            /**
             The failure raised for one failed line among three.
             */
            let thrown: unknown;
            try {
              assertVerifyLines([
                { ok: true, message: 'ok one', },
                { ok: false, message: 'FAILED two', },
                { ok: true, message: 'ok three', },
              ],);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBeInstanceOf(VerifyFailedError,);
            expect((thrown as Error).message,).toContain('1 of 3',);
            expect((thrown as Error).message,).toContain('FAILED two',);
          },
        },),
      ],
    },),
  ],
},);
