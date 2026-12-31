/**
 Tests for the parts both R2 Workers share: the Basic credential read, the
 constant-time write-secret comparison, the in-memory bucket, and the console
 logger lifecycle.

 @module
 */

import { createHash, } from 'node:crypto';

import type { Logger, } from '@monochromatic-dev/logger-core/ts';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  constantTimeEqual,
  consoleWorkerLogger,
  createMemoryObjectStore,
  createWorkerFetch,
  describeMissingCredential,
  type ExecutionContextLike,
  parseBasicCredential,
  R2_BAD_DIGEST_CODE,
  sharedSecretDecision,
} from './index.ts';

//region Fixtures

/**
 A token in the shape both Workers carry: 64 lowercase hexadecimal characters.
 */
const TOKEN = 'c'.repeat(64,);

/**
 Token length, for positions in the middle of the text.
 */
const TOKEN_LENGTH = TOKEN.length;

/**
 A user name half of a Basic credential.
 */
const CLIENT_ID = 'this-machine-a3f19c4d';

/**
 A shared upload secret containing no colon.
 */
const SECRET = 'se:cret';

/**
 A shared upload secret that differs from {@link SECRET}.
 */
const OTHER_SECRET = 'other-secret';

//endregion Fixtures

//region Test logger

/**
 Logger whose error messages and flush calls a case can inspect.
 */
type RecordingLogger = {
  /**
   Error messages logged through the logger, in call order.
   */
  readonly errors: string[];
  /**
   How many times the logger was flushed.
   */
  readonly flushCount: () => number;
  /**
   Logger handed to the entry or to its handler.
   */
  readonly logger: Logger;
};

/**
 Build a logger that records error messages and flush calls.

 @returns logger plus the records its calls leave
 */
function recordingLogger(): RecordingLogger {
  /**
   Error messages in call order.
   */
  const errors: string[] = [];
  /**
   Flush calls so far.
   */
  const state = { flushes: 0, };
  return {
    errors,
    flushCount: (): number => state.flushes,
    logger: {
      debug: (): void => undefined,
      error: (message: string,): void => {
        errors.push(message,);
      },
      fatal: (): void => undefined,
      flush: (): Promise<void> => {
        state.flushes += 1;
        return Promise.resolve();
      },
      info: (): void => undefined,
      trace: (): void => undefined,
      warn: (): void => undefined,
    },
  };
}

//endregion Test logger

await describe({
  name: '',
  children: [
    //region HTTP Basic credential

    describe({
      name: parseBasicCredential.name,
      children: [
        it({
          name: 'reports an absent header rather than an empty credential',
          fn: async () => {
            expect(parseBasicCredential({ header: null, },).kind,).toBe('absent',);
            expect(parseBasicCredential({ header: '', },).kind,).toBe('absent',);
          },
        },),
        it({
          name: 'refuses a scheme other than Basic without echoing it',
          fn: async () => {
            expect(parseBasicCredential({ header: `Bearer ${TOKEN}`, },),).toEqual({ kind: 'other-scheme', },);
          },
        },),
        it({
          name: 'refuses a credential that is not base64',
          fn: async () => {
            /**
             Outcome for a header whose credential is not base64.
             */
            const outcome = parseBasicCredential({ header: 'Basic %%%', },);
            expect(outcome.kind,).toBe('not-base64',);
            expect('reason' in outcome,).toBe(true,);
            expect('reason' in outcome ? outcome.reason : '',).toContain('InvalidCharacterError',);
          },
        },),
        it({
          name: 'splits the user name from the password at the first colon',
          fn: async () => {
            expect(parseBasicCredential({ header: `Basic ${btoa(`${CLIENT_ID}:${TOKEN}`,)}`, },),).toEqual({
              kind: 'credential',
              username: CLIENT_ID,
              password: TOKEN,
            },);
            expect(parseBasicCredential({ header: `Basic ${btoa('u:se:cret',)}`, },),).toEqual({
              kind: 'credential',
              username: 'u',
              password: 'se:cret',
            },);
          },
        },),
        it({
          name: 'reads a credential with no colon as a password with an empty user name',
          fn: async () => {
            expect(parseBasicCredential({ header: `Basic ${btoa(TOKEN,)}`, },),).toEqual({
              kind: 'credential',
              username: '',
              password: TOKEN,
            },);
          },
        },),
        it({
          name: 'keeps an empty password empty instead of filling it',
          fn: async () => {
            expect(parseBasicCredential({ header: `Basic ${btoa(`${CLIENT_ID}:`,)}`, },),).toEqual({
              kind: 'credential',
              username: CLIENT_ID,
              password: '',
            },);
          },
        },),
      ],
    },),
    describe({
      name: describeMissingCredential.name,
      children: [
        it({
          name: 'names each missing credential shape without echoing the header',
          fn: async () => {
            expect(describeMissingCredential({ kind: 'absent', },),).toBe('no Authorization header was sent',);
            expect(describeMissingCredential({ kind: 'other-scheme', },),)
              .toBe('the Authorization header does not carry the Basic scheme',);
            expect(describeMissingCredential({ kind: 'not-base64', },),).toBe('the Basic credential is not valid base64',);
          },
        },),
      ],
    },),

    //endregion HTTP Basic credential

    //region Constant-time comparison and the shared secret

    describe({
      name: constantTimeEqual.name,
      children: [
        it({
          name: 'matches equal texts',
          fn: async () => {
            expect(constantTimeEqual({ left: TOKEN, right: TOKEN, },),).toBe(true,);
            expect(constantTimeEqual({ left: '', right: '', },),).toBe(true,);
          },
        },),
        it({
          name: 'refuses texts of equal length that differ anywhere',
          fn: async () => {
            /**
             Positions to change, so the first, a middle and the last code unit are each covered.
             */
            const positions = [0, Math.floor(TOKEN_LENGTH / 2,), TOKEN_LENGTH - 1,];
            for (const position of positions) {
              /**
               Token whose only difference sits at `position`.
               */
              const changed = `${TOKEN.slice(0, position,)}${TOKEN[position] === 'c' ? 'd' : 'c'}${TOKEN.slice(position + 1,)}`;
              expect(constantTimeEqual({ left: TOKEN, right: changed, },),).toBe(false,);
            }
          },
        },),
        it({
          name: 'refuses texts of different length',
          fn: async () => {
            expect(constantTimeEqual({ left: TOKEN, right: TOKEN.slice(0, (-1),), },),).toBe(false,);
            expect(constantTimeEqual({ left: TOKEN, right: `${TOKEN} `, },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: sharedSecretDecision.name,
      children: [
        it({
          name: 'reports an absent secret',
          fn: async () => {
            expect(sharedSecretDecision({ password: SECRET, secret: undefined, },),).toBe('absent',);
          },
        },),
        it({
          name: 'refuses a blank or whitespace-only secret',
          fn: async () => {
            expect(sharedSecretDecision({ password: '', secret: '', },),).toBe('blank',);
            expect(sharedSecretDecision({ password: '   ', secret: '   ', },),).toBe('blank',);
          },
        },),
        it({
          name: 'matches the exact secret and refuses any other text',
          fn: async () => {
            expect(sharedSecretDecision({ password: SECRET, secret: SECRET, },),).toBe('match',);
            expect(sharedSecretDecision({ password: OTHER_SECRET, secret: SECRET, },),).toBe('mismatch',);
            expect(sharedSecretDecision({ password: '', secret: SECRET, },),).toBe('mismatch',);
          },
        },),
      ],
    },),

    //endregion Constant-time comparison and the shared secret

    //region In-memory bucket

    describe({
      name: createMemoryObjectStore.name,
      children: [
        it({
          name: 'stores bytes and answers head and get, and reports absent keys',
          fn: async () => {
            /**
             Store under test.
             */
            const store = createMemoryObjectStore();
            /**
             Bytes to store.
             */
            const bytes = new TextEncoder().encode('stored bytes',);
            expect(await store.head('absent',),).toBeNull();
            expect(await store.get('absent',),).toBeNull();
            await store.put(
              'key',
              new ReadableStream({
                start(controller,): void {
                  controller.enqueue(bytes,);
                  controller.close();
                },
              },),
            );
            expect(await store.head('key',),).toEqual({ size: bytes.byteLength, },);
            /**
             Stored object read back.
             */
            const stored = await store.get('key',);
            expect(stored?.size,).toBe(bytes.byteLength,);
            expect(stored === null ? new Uint8Array() : new Uint8Array(await new Response(stored.body,).arrayBuffer(),),)
              .toEqual(bytes,);
          },
        },),
        it({
          name: 'accepts a hex sha256 that matches and refuses one that does not',
          fn: async () => {
            /**
             Store under test.
             */
            const store = createMemoryObjectStore();
            /**
             Bytes to store.
             */
            const bytes = new TextEncoder().encode('checksummed bytes',);
            /**
             Lowercase hex sha256 of those bytes.
             */
            const oid = createHash('sha256',)
              .update(bytes,)
              .digest('hex',);
            await store.put(
              'matching',
              new ReadableStream({
                start(controller,): void {
                  controller.enqueue(bytes,);
                  controller.close();
                },
              },),
              { sha256: oid, },
            );
            expect(store.objects.get('matching',),).toEqual(bytes,);
            /**
             Failure of a write whose checksum differs.
             */
            let caught: unknown;
            try {
              await store.put(
                'wrong',
                new ReadableStream({
                  start(controller,): void {
                    controller.enqueue(bytes,);
                    controller.close();
                  },
                },),
                { sha256: TOKEN, },
              );
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toContain(R2_BAD_DIGEST_CODE,);
            expect(store.objects.has('wrong',),).toBe(false,);
          },
        },),
        it({
          name: 'verifies a raw 32-byte sha256 digest as well as a hex oid',
          fn: async () => {
            /**
             Store under test.
             */
            const store = createMemoryObjectStore();
            /**
             Object bytes to store.
             */
            const bytes = new TextEncoder().encode('raw digest bytes',);
            /**
             Raw sha256 digest of those bytes.
             */
            const digest = new Uint8Array(
              createHash('sha256',)
                .update(bytes,)
                .digest(),
            ).buffer;
            await store.put(
              'raw-digest',
              new ReadableStream({
                start(controller,): void {
                  controller.enqueue(bytes,);
                  controller.close();
                },
              },),
              { sha256: digest, },
            );
            expect(store.objects.get('raw-digest',),).toEqual(bytes,);
          },
        },),
      ],
    },),

    //endregion In-memory bucket

    //region Worker logger lifecycle

    describe({
      name: consoleWorkerLogger.name,
      children: [
        it({
          name: 'returns the same logger on every call',
          fn: async () => {
            /**
             Lazy root logger.
             */
            const rootLogger = consoleWorkerLogger({ tag: 'test-worker', },);
            expect(rootLogger(),).toBe(rootLogger(),);
          },
        },),
      ],
    },),
    describe({
      name: createWorkerFetch.name,
      children: [
        it({
          name: 'builds the logger lazily, gives it to the handler, and schedules its flush',
          fn: async () => {
            /**
             Promises the context was handed.
             */
            const pending: Promise<unknown>[] = [];
            /**
             Recording execution context.
             */
            const ctx: ExecutionContextLike = {
              waitUntil(promise: Promise<unknown>,): void {
                pending.push(promise,);
              },
            };
            /**
             Logger the entry's caller supplies.
             */
            const recorded = recordingLogger();
            /**
             How many times the entry asked its caller for the logger.
             */
            let loggerCalls = 0;
            /**
             Loggers the handler received.
             */
            const handledLoggers: Logger[] = [];
            /**
             Worker under test.
             */
            const worker = createWorkerFetch({
              logger(): Logger {
                loggerCalls += 1;
                return recorded.logger;
              },
              handle(_request, _env, _ctx, l,): Response {
                handledLoggers.push(l,);
                return new Response('ok',);
              },
            },);
            expect(loggerCalls,).toBe(0,);
            /**
             Answer to one request.
             */
            const response = await worker.fetch(new Request('https://test.invalid/'), {}, ctx,);
            expect(response.status,).toBe(200,);
            expect(await response.text(),).toBe('ok',);
            expect(loggerCalls,).toBe(1,);
            expect(handledLoggers,).toEqual([recorded.logger,],);
            expect(pending,).toHaveLength(1,);
            await Promise.all(pending,);
            expect(recorded.flushCount(),).toBe(1,);
          },
        },),
        it({
          name: 'rethrows an unexpected handler failure, logs the shared wording, and still flushes',
          fn: async () => {
            /**
             Promises the context was handed.
             */
            const pending: Promise<unknown>[] = [];
            /**
             Recording execution context.
             */
            const ctx: ExecutionContextLike = {
              waitUntil(promise: Promise<unknown>,): void {
                pending.push(promise,);
              },
            };
            /**
             Logger the entry's caller supplies.
             */
            const recorded = recordingLogger();
            /**
             Worker whose handler fails.
             */
            const worker = createWorkerFetch({
              logger: () => recorded.logger,
              handle(): never {
                throw new Error('handler failed',);
              },
            },);
            /**
             Failure the entry surfaced.
             */
            let caught: unknown;
            try {
              await worker.fetch(new Request('https://test.invalid/'), {}, ctx,);
            }
            catch (error) {
              caught = error;
            }
            expect((caught as Error).message,).toBe('handler failed',);
            expect(recorded.errors,).toEqual([
              'unhandled failure for GET https://test.invalid/: Error: handler failed',
            ],);
            expect(pending,).toHaveLength(1,);
            await Promise.all(pending,);
            expect(recorded.flushCount(),).toBe(1,);
          },
        },),
      ],
    },),

    //endregion Worker logger lifecycle
  ],
},);
