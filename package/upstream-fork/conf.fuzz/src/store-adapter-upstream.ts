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
