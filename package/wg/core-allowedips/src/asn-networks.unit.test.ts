import {
  chmod,
  mkdtemp,
  readFile,
  rm,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  AsnDatabaseError,
  createAsnLookup,
  lookupAsnNetworks,
} from '../dist/final/node/asn-networks.mjs';
import { generateAllowedIps, } from '../dist/final/node/generate.mjs';
import { captureError, } from './test-fixtures.ts';

/**
 Disposable temporary directory fixture.
 */
type TempDir = {
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Successful HTTP status used by compressed database fixtures.
 */
const HTTP_OK = 200;

/**
 Server-failure HTTP status used by fallback fixture.
 */
const HTTP_SERVER_ERROR = 500;

/**
 Permissions allowing writes inside a disposable cache directory.
 */
const WRITABLE_DIRECTORY_MODE = 0o755;

/**
 Permissions refusing writes inside a disposable cache directory.
 */
const READ_ONLY_DIRECTORY_MODE = 0o555;

/**
 Made-up IPinfo token.
 The case that reads `IPINFO_TOKEN` sets this one, so it needs no token of the machine and never carries a real one.
 */
const FIXTURE_TOKEN = 'fixture-token';

/**
 Creates disposable ASN cache directory.
 
 @returns Directory removed recursively on disposal.
 
 @example
 ```ts
 await using directory = await makeTempDir();
 ```
 */
async function makeTempDir(): Promise<TempDir> {
  /**
   Fresh operating-system temporary path.
   */
  const path = await mkdtemp(join(
    scratchRoot(),
    'wg-allowedips-asn-',
  ),);
  return {
    path,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        path,
        {
          force: true,
          recursive: true,
        },
      );
    },
  };
}

/**
 Builds gzip-compressed IPinfo response fixture.
 
 @param text - Complete NDJSON text before compression.
 
 @param status - HTTP status.
 
 @returns Fetch-compatible response with compressed stream body.
 
 @example
 ```ts
 compressedResponse({ text: '', status: HTTP_OK });
 ```
 */
function compressedResponse(
  {
    text,
    status,
  }: {
    readonly text: string;
    readonly status: number;
  },
): Response {
  /**
   Gzip stream matching IPinfo Lite transport.
   */
  const body = new Blob([new TextEncoder().encode(text),],)
    .stream()
    .pipeThrough(new CompressionStream('gzip',),);
  return new Response(
    body,
    { status, },
  );
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    describe({
      name: lookupAsnNetworks.name,
      children: [
        it({
          name: 'uses fresh validated cache without network access',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            await writeFile(
              join(directory.path, 'cache_AS64500.txt',),
              '192.0.2.0/24,2001:db8::1',
            );
            /**
             Fetch spy that must remain unused for fresh cache.
             */
            const fetchSpy = sinon.stub(globalThis, 'fetch',);
            /**
             Networks read from current cache.
             */
            const networks = await lookupAsnNetworks({
              asn: 'as64500',
              cacheDirectory: directory.path,
              token: '',
            },);
            expect(networks,).toEqual([
              '192.0.2.0/24',
              '2001:db8::1',
            ],);
            expect(fetchSpy,).not.toHaveBeenCalled();
          },
        },),
        it({
          name: 'streams matching records and atomically writes cache',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            /**
             Database records with target,
             unrelated,
             and unterminated final target lines.
             */
            const databaseText = [
              JSON.stringify({ asn: 'AS64500', network: '192.0.2.0/24', },),
              JSON.stringify({ asn: 'AS64501', network: '198.51.100.0/24', },),
              JSON.stringify({ asn: 'AS64500', network: '2001:db8::1', },),
            ].join('\n',);
            sinon
              .stub(globalThis, 'fetch',)
              .resolves(compressedResponse({
                text: databaseText,
                status: HTTP_OK,
              },),);
            /**
             Networks filtered from streamed fixture.
             */
            const networks = await lookupAsnNetworks({
              asn: 'AS64500',
              cacheDirectory: directory.path,
              token: 'fixture-token',
            },);
            expect(networks,).toEqual([
              '192.0.2.0/24',
              '2001:db8::1',
            ],);
            expect(await readFile(
              join(directory.path, 'cache_AS64500.txt',),
              'utf8',
            ),).toBe('192.0.2.0/24,2001:db8::1',);
          },
        },),
        it({
          name: 'falls back to valid stale cache after refresh failure',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            /**
             Existing cache path made old enough to require refresh.
             */
            const cachePath = join(directory.path, 'cache_AS64500.txt',);
            await writeFile(
              cachePath,
              '192.0.2.0/24',
            );
            await utimes(
              cachePath,
              new Date(0,),
              new Date(0,),
            );
            sinon
              .stub(globalThis, 'fetch',)
              .resolves(compressedResponse({
                text: '',
                status: HTTP_SERVER_ERROR,
              },),);
            /**
             Networks recovered from stale cache.
             */
            const networks = await lookupAsnNetworks({
              asn: 'AS64500',
              cacheDirectory: directory.path,
              token: 'fixture-token',
            },);
            expect(networks,).toEqual(['192.0.2.0/24',],);
          },
        },),
        it({
          name: 'wraps refresh failure when no stale cache exists',
          fn: async () => {
            await using directory = await makeTempDir();
            /**
             Missing-token failure captured after absent-cache lookup.
             */
            const error = await captureError({
              operation: async function lookupWithoutData(): Promise<readonly string[]> {
                return await lookupAsnNetworks({
                  asn: 'AS64500',
                  cacheDirectory: directory.path,
                  token: '',
                },);
              },
            },);
            expect(error,).toBeInstanceOf(AsnDatabaseError,);
            expect(String(error,),).toContain('no cached fallback is available',);
          },
        },),
        it({
          name: 'ignores corrupt fresh cache and refreshes from live fetch',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            /**
             Corrupt fresh cache path to replace through a live refresh.
             */
            const cachePath = join(directory.path, 'cache_AS64500.txt',);
            await writeFile(cachePath, 'not-a-network',);
            /**
             Fetch stub returning the healthy database record.
             */
            const fetchSpy = sinon
              .stub(globalThis, 'fetch',)
              .resolves(compressedResponse({
                text: `${JSON.stringify({ asn: 'AS64500', network: '192.0.2.0/24', },)}\n`,
                status: HTTP_OK,
              },),);
            /**
             Networks recovered by refreshing past the corrupt cache.
             */
            const networks = await lookupAsnNetworks({
              asn: 'AS64500',
              cacheDirectory: directory.path,
              token: 'fixture-token',
            },);
            expect(networks,).toEqual(['192.0.2.0/24',],);
            expect(fetchSpy,).toHaveBeenCalledTimes(1,);
            expect(await readFile(cachePath, 'utf8',),).toBe('192.0.2.0/24',);
          },
        },),
        it({
          name: 'preserves fetch failure when stale cache is corrupt',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            /**
             Corrupt stale cache path that must not replace the fetch failure.
             */
            const cachePath = join(directory.path, 'cache_AS64500.txt',);
            await writeFile(cachePath, 'not-a-network',);
            await utimes(cachePath, new Date(0,), new Date(0,),);
            sinon
              .stub(globalThis, 'fetch',)
              .resolves(compressedResponse({
                text: '',
                status: HTTP_SERVER_ERROR,
              },),);
            /**
             Lookup failure whose cause must remain the HTTP failure.
             */
            const error = await captureError({
              operation: async function lookupWithCorruptStaleCache(): Promise<readonly string[]> {
                return await lookupAsnNetworks({
                  asn: 'AS64500',
                  cacheDirectory: directory.path,
                  token: 'fixture-token',
                },);
              },
            },);
            expect(error,).toBeInstanceOf(AsnDatabaseError,);
            expect(String(error,),).toContain('no cached fallback is available',);
            expect((error as Error).cause,).toBeInstanceOf(AsnDatabaseError,);
            expect(String((error as Error).cause,),).toContain('HTTP 500',);
          },
        },),
        it({
          name: 'returns fetched networks when cache write fails',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            sinon
              .stub(globalThis, 'fetch',)
              .resolves(compressedResponse({
                text: `${JSON.stringify({ asn: 'AS64500', network: '192.0.2.0/24', },)}\n`,
                status: HTTP_OK,
              },),);
            await chmod(directory.path, READ_ONLY_DIRECTORY_MODE,);
            /**
             Permissions restored after the failed write case.
             */
            await using restoreDirectoryMode = {
              async [Symbol.asyncDispose](): Promise<void> {
                await chmod(directory.path, WRITABLE_DIRECTORY_MODE,);
              },
            };
            /**
             Networks returned despite the failed best-effort cache write.
             */
            const networks = await lookupAsnNetworks({
              asn: 'AS64500',
              cacheDirectory: directory.path,
              token: 'fixture-token',
            },);
            expect(networks,).toEqual(['192.0.2.0/24',],);
          },
        },),
        it({
          name: 'wraps malformed NDJSON line as AsnDatabaseError',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            sinon
              .stub(globalThis, 'fetch',)
              .resolves(compressedResponse({
                text: '{"asn":"AS64500",broken\n',
                status: HTTP_OK,
              },),);
            /**
             Wrapped malformed JSON-line failure.
             */
            const error = await captureError({
              operation: async function lookupMalformedJsonLine(): Promise<readonly string[]> {
                return await lookupAsnNetworks({
                  asn: 'AS64500',
                  cacheDirectory: directory.path,
                  token: 'fixture-token',
                },);
              },
            },);
            expect(error,).toBeInstanceOf(AsnDatabaseError,);
            expect((error as Error).cause,).toBeInstanceOf(AsnDatabaseError,);
            expect(String((error as Error).cause,),).toContain('not valid JSON',);
          },
        },),
        it({
          name: 'rejects malformed target record without poisoning cache',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            sinon
              .stub(globalThis, 'fetch',)
              .resolves(compressedResponse({
                text: `${JSON.stringify({ asn: 'AS64500', },)}\n`,
                status: HTTP_OK,
              },),);
            /**
             Wrapped malformed-record failure.
             */
            const error = await captureError({
              operation: async function lookupMalformedRecord(): Promise<readonly string[]> {
                return await lookupAsnNetworks({
                  asn: 'AS64500',
                  cacheDirectory: directory.path,
                  token: 'fixture-token',
                },);
              },
            },);
            expect(error,).toBeInstanceOf(AsnDatabaseError,);
            expect((error as Error).cause,).toBeInstanceOf(AsnDatabaseError,);
          },
        },),
      ],
    },),
    describe({
      name: createAsnLookup.name,
      children: [
        it({
          name: 'coalesces case variants of one ASN into one fetch',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            /**
             Fetch stub building a fresh response per database request.
             */
            const fetchSpy = sinon
              .stub(globalThis, 'fetch',)
              .callsFake(async () => compressedResponse({
                text: `${JSON.stringify({ asn: 'AS64500', network: '192.0.2.0/24', },)}\n`,
                status: HTTP_OK,
              },),);
            /**
             Invocation-scoped resolver sharing pending work.
             */
            const lookup = createAsnLookup({
              cacheDirectory: directory.path,
              token: 'fixture-token',
            },);
            /**
             Case-variant lookups started before any settles.
             */
            const [first, second, third,] = await Promise.all([
              lookup({ asn: 'as64500', },),
              lookup({ asn: 'AS64500', },),
              lookup({ asn: '  as64500  ', },),
            ],);
            expect(first,).toEqual(['192.0.2.0/24',],);
            expect(second,).toEqual(first,);
            expect(third,).toEqual(first,);
            expect(fetchSpy,).toHaveBeenCalledTimes(1,);
          },
        },),
        it({
          name: 'evicts rejected lookup so a later call retries',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            /**
             Fetch stub failing first and succeeding on retry.
             */
            const fetchSpy = sinon
              .stub(globalThis, 'fetch',);
            fetchSpy
              .onFirstCall()
              .resolves(compressedResponse({
                text: '',
                status: HTTP_SERVER_ERROR,
              },),);
            fetchSpy
              .onSecondCall()
              .resolves(compressedResponse({
                text: `${JSON.stringify({ asn: 'AS64500', network: '192.0.2.0/24', },)}\n`,
                status: HTTP_OK,
              },),);
            /**
             Invocation-scoped resolver sharing pending work.
             */
            const lookup = createAsnLookup({
              cacheDirectory: directory.path,
              token: 'fixture-token',
            },);
            /**
             First lookup failure that must not be memoized.
             */
            const firstError = await captureError({
              operation: async function lookupFirstAttempt(): Promise<readonly string[]> {
                return await lookup({ asn: 'AS64500', },);
              },
            },);
            expect(firstError,).toBeInstanceOf(AsnDatabaseError,);
            /**
             Retry result after the rejected promise was evicted.
             */
            const retried = await lookup({ asn: 'AS64500', },);
            expect(retried,).toEqual(['192.0.2.0/24',],);
            expect(fetchSpy,).toHaveBeenCalledTimes(2,);
          },
        },),
        it({
          name: 'coalesces concurrent duplicate ASN lookups',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            /**
             Fetch stub resolving one reusable database response.
             */
            const fetchSpy = sinon
              .stub(globalThis, 'fetch',)
              .resolves(compressedResponse({
                text: `${JSON.stringify({ asn: 'AS64500', network: '192.0.2.0/24', },)}\n`,
                status: HTTP_OK,
              },),);
            /**
             Invocation-scoped resolver sharing pending work.
             */
            const lookup = createAsnLookup({
              cacheDirectory: directory.path,
              token: 'fixture-token',
            },);
            /**
             Duplicate lookups started before either settles.
             */
            const [first, second,] = await Promise.all([
              lookup({ asn: 'AS64500', },),
              lookup({ asn: 'AS64500', },),
            ],);
            expect(first,).toEqual(['192.0.2.0/24',],);
            expect(second,).toEqual(first,);
            expect(fetchSpy,).toHaveBeenCalledTimes(1,);
          },
        },),
        it({
          name: 'streams the database once for every ASN of one generation',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            /**
             Database records for two distinct ASNs in one response.
             */
            const databaseText = [
              JSON.stringify({ asn: 'AS64500', network: '192.0.2.0/24', },),
              JSON.stringify({ asn: 'AS64501', network: '198.51.100.0/24', },),
            ].join('\n',);
            /**
             Fetch stub counting database requests.
             */
            const fetchSpy = sinon
              .stub(globalThis, 'fetch',)
              .callsFake(async () => compressedResponse({
                text: databaseText,
                status: HTTP_OK,
              },),);
            /**
             Generation-scoped resolver told every ASN the generation names.
             */
            const lookup = createAsnLookup({
              cacheDirectory: directory.path,
              token: 'fixture-token',
              asns: ['AS64500', 'AS64501',],
            },);
            /**
             Networks for both ASNs requested together.
             */
            const [first, second,] = await Promise.all([
              lookup({ asn: 'AS64500', },),
              lookup({ asn: 'AS64501', },),
            ],);
            expect(first,).toEqual(['192.0.2.0/24',],);
            expect(second,).toEqual(['198.51.100.0/24',],);
            expect(fetchSpy,).toHaveBeenCalledTimes(1,);
            expect(await readFile(
              join(directory.path, 'cache_AS64500.txt',),
              'utf8',
            ),).toBe('192.0.2.0/24',);
            expect(await readFile(
              join(directory.path, 'cache_AS64501.txt',),
              'utf8',
            ),).toBe('198.51.100.0/24',);
          },
        },),
      ],
    },),
    describe({
      name: generateAllowedIps.name,
      children: [
        it({
          name: 'downloads the database once for two distinct ASNs in one generation',
          fn: async ({ sinon, }) => {
            await using directory = await makeTempDir();
            /**
             Original explicit cache override restored after this test.
             */
            const originalCacheDirectory = process.env.WG_ALLOWEDIPS_CACHE_DIRECTORY;
            /**
             Original token restored after this test.
             */
            const originalToken = process.env.IPINFO_TOKEN;
            process.env.WG_ALLOWEDIPS_CACHE_DIRECTORY = directory.path;
            process.env.IPINFO_TOKEN = FIXTURE_TOKEN;
            using restoreEnvironment = {
              [Symbol.dispose](): void {
                if (originalCacheDirectory === undefined)
                  delete process.env.WG_ALLOWEDIPS_CACHE_DIRECTORY;
                else
                  process.env.WG_ALLOWEDIPS_CACHE_DIRECTORY = originalCacheDirectory;
                if (originalToken === undefined)
                  delete process.env.IPINFO_TOKEN;
                else
                  process.env.IPINFO_TOKEN = originalToken;
              },
            };
            /**
             Database records for both ASNs of the generation.
             */
            const databaseText = [
              JSON.stringify({ asn: 'AS64500', network: '192.0.2.0/24', },),
              JSON.stringify({ asn: 'AS64501', network: '198.51.100.0/24', },),
            ].join('\n',);
            /**
             Fetch stub counting database requests.
             */
            const fetchSpy = sinon
              .stub(globalThis, 'fetch',)
              .callsFake(async () => compressedResponse({
                text: databaseText,
                status: HTTP_OK,
              },),);
            /**
             Generated output subtracting the second ASN from the first.
             */
            const output = await generateAllowedIps({
              allowedText: 'AS64500\n',
              disallowedText: 'AS64501\n127.0.0.0/8\n::1/128\n',
            },);
            expect(output,).toBe('192.0.2.0/24\n',);
            expect(fetchSpy,).toHaveBeenCalledTimes(1,);
            const [requested,] = fetchSpy.firstCall.args;
            if (!(requested instanceof URL))
              throw new Error('the database request was not made with a URL',);
            expect(requested.searchParams.get('token',),).toBe(FIXTURE_TOKEN,);
          },
        },),
      ],
    },),
  ],
},);
