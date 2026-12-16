import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { createIndexedDbSink, } from '@monochromatic-dev/logger-core/browser';

/**
 Builds a request whose listener fires with success on the next microtask.
 
 @param result - Result the request exposes.
 
 @returns Stand-in request the promise bridge can await.
 */
function successRequest(result: unknown,) {
  return {
    error: undefined,
    result,
    addEventListener(
      type: string,
      listener: () => void,
    ): void {
      if (type === 'success')
        queueMicrotask(listener,);
    },
  };
}

/**
 Installs a minimal fake `globalThis.indexedDB` so the available verify path
 can be driven without a browser, restoring or removing the property when the
 returned guard leaves `using` scope.
 
 @param options - Read-back value and transaction failure switches.
 
 @returns Disposable plus the close-call count of opened connections.
 */
function installFakeIndexedDb(
  {
    failTransaction = false,
    readBack,
  }: {
    readonly failTransaction?: boolean;
    readonly readBack?: (stored: unknown,) => unknown;
  } = {},): Disposable & { readonly closeCalls: { count: number; }; } {
  const original = Object.getOwnPropertyDescriptor(globalThis, 'indexedDB',);
  const closeCalls = { count: 0, };
  const rows = new Map<unknown, unknown>();
  const nextKey = { value: 1, };
  const store = {
    add(value: unknown,) {
      const key = nextKey.value;
      nextKey.value += 1;
      rows.set(key, value,);
      return successRequest(key,);
    },
    delete(key: unknown,) {
      rows.delete(key,);
    },
    get(key: unknown,) {
      const stored = rows.get(key,);
      return successRequest(readBack === undefined ? stored : readBack(stored,),);
    },
  };
  const transaction = {
    error: failTransaction
      ? new DOMException('transaction failed', 'AbortError',)
      : undefined,
    addEventListener(
      type: string,
      listener: () => void,
    ): void {
      if (failTransaction) {
        if (type === 'error')
          queueMicrotask(listener,);
        return;
      }
      if (type === 'complete')
        queueMicrotask(listener,);
    },
    objectStore() {
      return store;
    },
  };
  const database = {
    close(): void {
      closeCalls.count += 1;
    },
    transaction() {
      return transaction;
    },
  };
  Object.defineProperty(globalThis, 'indexedDB', {
    configurable: true,
    value: {
      open() {
        return successRequest(database,);
      },
    },
  },);
  return {
    closeCalls,
    [Symbol.dispose](): void {
      if (original === undefined)
        Reflect.deleteProperty(globalThis, 'indexedDB',);
      else
        Object.defineProperty(globalThis, 'indexedDB', original,);
    },
  };
}

// Node, Deno, and Bun expose no `indexedDB` (probed on Node 26, Deno 2.9,
// Bun 1.3), so this file exercises the unavailable-backend fallback that the
// browser test (which runs where IndexedDB exists) never reaches: `verify`
// short-circuits on the missing global, and drained batches hit the
// unset-connection guard. The available path lives in
// `indexed-db.browser.test.ts`; the shared buffering policy is covered in
// `record-buffer.unit.test.ts`. The factory is reached through the
// `./browser` subpath because the root entry no longer exports it.
// Serial because the connection-leak controls replace the process-global indexedDB.
await describe({
  name: 'IndexedDB sink (node fallback)',
  concurrency: 1,
  children: [
    it({
      name: 'verify resolves false when IndexedDB is absent',
      fn: async () => {
        const sink = createIndexedDbSink();
        expect(await sink.verify(),)
          .toBe(false,);
      },
    },),

    it({
      name: 'write buffers without throwing when IndexedDB is absent',
      fn: async () => {
        // The record buffers; nothing touches the missing backend until a
        // flush trigger fires.
        const sink = createIndexedDbSink();
        /**
         Resolved write result; the sink write contract is `Promise<void>`.
         */
        const result = await sink.write({
          level: 'info',
          message: 'dropped',
          timestamp: 0,
        },);
        expect(result,)
          .toBeUndefined();
      },
    },),

    it({
      name: 'closes the opened connection when the probe read-back mismatches',
      fn: async () => {
        using fake = installFakeIndexedDb({
          readBack: function mismatched(): string {
            return 'tampered';
          },
        },);
        const sink = createIndexedDbSink();
        expect(await sink.verify(),)
          .toBe(false,);
        expect(fake.closeCalls.count,)
          .toBe(1,);
      },
    },),

    it({
      name: 'closes the opened connection when the probe transaction fails',
      fn: async ({ sinon, },) => {
        sinon.stub(console, 'warn',);
        using fake = installFakeIndexedDb({ failTransaction: true, },);
        const sink = createIndexedDbSink();
        expect(await sink.verify(),)
          .toBe(false,);
        expect(fake.closeCalls.count,)
          .toBe(1,);
      },
    },),

    it({
      name: 'flush drains the buffer into the unset-connection guard and resolves',
      fn: async () => {
        // A warn record drains synchronously on add, an info record drains on
        // the flush hook; both batches hit the guard and are dropped silently.
        const sink = createIndexedDbSink();
        await sink.write({
          level: 'warn',
          message: 'urgent but backendless',
          timestamp: 0,
        },);
        await sink.write({
          level: 'info',
          message: 'buffered but backendless',
          timestamp: 1,
        },);
        /**
         Resolved flush result; must settle even with no connection to write to.
         */
        const result = await sink.flush?.();
        expect(result,)
          .toBeUndefined();
      },
    },),
  ],
},);
