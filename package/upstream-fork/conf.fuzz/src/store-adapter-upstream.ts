/**
 Adapter running generated operation sequences against the vendored upstream
 `conf` snapshot.
 
 @module
 */

import Conf from '../upstream-conf/index.ts';

import {
  type JsonRecord,
  type JsonValue,
  type StoreOperationSequence,
  STORE_DEFAULTS,
} from './store-operations.ts';
import {
  type StoreObservation,
  type StoreReadResult,
  createTempStoreDir,
  entriesRecord,
  runSequence,
} from './store-adapter-runner.ts';

/**
 Enables upstream's SNAP direct-write branch for one run when Node's
 permission model is active, and restores the previous SNAP value on
 disposal. The model's audit mode still disables fsync on every descriptor,
 which the vendored upstream write path calls while the fork deliberately
 does not (package/upstream-fork/conf/README.md, "Atomic write"). Upstream's
 documented SNAP branch skips only that fsync pass.
 
 @returns Disposable handle restoring the previous SNAP value.
 
 @example
 ```ts
 using snap = enableSnapDirectWriteUnderPermissionModel();
 ```
 */
function enableSnapDirectWriteUnderPermissionModel(): {
  [Symbol.dispose]: () => void;
} {
  /**
   Whether Node's permission model is active, which disables fsync.
   */
  const permissionModelActive = Reflect.has(
    process,
    'permission',
  );
  /**
   Previous SNAP value, absent when the variable was unset.
   */
  const previousSnap = permissionModelActive
    ? process.env
      .SNAP
    : undefined;
  if (permissionModelActive)
    process.env
      .SNAP = '1';
  return {
    [Symbol.dispose]: function restoreSnap(): void {
      if (permissionModelActive) {
        if (previousSnap === undefined)
          delete process.env
            .SNAP;
        else
          process.env
            .SNAP = previousSnap;
      }
    },
  };
}

/**
 Runs one operation sequence against the vendored upstream `conf` snapshot.
 
 @param sequence - Generated operations to run in order.
 
 @returns Observation of upstream's behavior.
 
 @example
 ```ts
 const observation = runOnUpstream({ operations: [], });
 ```
 */
export function runOnUpstream(sequence: StoreOperationSequence,): StoreObservation {
  /**
   Disposable temp directory for this store run.
   */
  using dir = createTempStoreDir();
  /**
   Snapshot handle that skips upstream's fsync pass only while Node's
   permission model is active.
   */
  using _snapDirectWrite = enableSnapDirectWriteUnderPermissionModel();
  /**
   Upstream store under comparison.
   */
  const config = new Conf<Record<string, JsonValue>>({
    cwd: dir.path,
    defaults: STORE_DEFAULTS,
  });

  return runSequence({
    surface: {
      path: config.path,
      get: function upstreamGet(input: {
        readonly key: string;
        readonly useDefault: boolean;
        readonly defaultValue: JsonValue;
      },): StoreReadResult {
        /**
         Value the key resolved to, or `undefined` when missing.
         */
        const value = input.useDefault
          ? config.get(
            input.key,
            input.defaultValue,
          )
          : config.get(input.key,);
        if (value === undefined)
          return {
            found: false,
          };
        return {
          found: true,
          value,
        };
      },
      setOne: function upstreamSetOne(input: {
        readonly key: string;
        readonly value: JsonValue;
      },): void {
        config.set(
          input.key,
          input.value,
        );
      },
      setMany: function upstreamSetMany(input: {
        readonly entries: readonly (readonly [
          string,
          JsonValue
        ])[];
      },): void {
        config.set(entriesRecord(input.entries,),);
      },
      has: function upstreamHas(key: string,): boolean {
        return config.has(key,);
      },
      delete: function upstreamDelete(key: string,): void {
        config.delete(key,);
      },
      appendToArray: function upstreamAppend(input: {
        readonly key: string;
        readonly value: JsonValue;
      },): void {
        config.appendToArray(
          input.key,
          input.value,
        );
      },
      reset: function upstreamReset(input: {
        readonly keys: readonly string[];
      },): void {
        config.reset(...input.keys,);
      },
      clear: function upstreamClear(): void {
        config.clear();
      },
      replaceStore: function upstreamReplaceStore(input: {
        readonly value: JsonRecord;
      },): void {
        config.store = input.value;
      },
      readStore: function upstreamReadStore(): JsonRecord {
        return config.store;
      },
      readSize: function upstreamReadSize(): number {
        return config.size;
      },
    },
    sequence,
  });
}
