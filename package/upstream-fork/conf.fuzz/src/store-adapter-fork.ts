/**
 Adapter running generated operation sequences against this package's fork.
 
 @module
 */

import {
  createConf,
} from '@monochromatic-dev/upstream-fork-conf/ts';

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
 Runs one operation sequence against this package's fork.
 
 @param sequence - Generated operations to run in order.
 
 @returns Observation of the fork's behavior.
 
 @example
 ```ts
 const observation = runOnFork({ operations: [], });
 ```
 */
export function runOnFork(sequence: StoreOperationSequence,): StoreObservation {
  /**
   Disposable temp directory for this store run.
   */
  using dir = createTempStoreDir();
  /**
   Fork store under test.
   */
  const config = createConf<Record<string, JsonValue>>({
    cwd: dir.path,
    defaults: STORE_DEFAULTS,
  });

  return runSequence({
    surface: {
      path: config.path,
      get: function forkGet(input: {
        readonly key: string;
        readonly useDefault: boolean;
        readonly defaultValue: JsonValue;
      },): StoreReadResult {
        /**
         Value the key resolved to, or `undefined` when missing.
         */
        const value = input.useDefault
          ? config.get({
            key: input.key,
            defaultValue: input.defaultValue,
          },)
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
      setOne: function forkSetOne(input: {
        readonly key: string;
        readonly value: JsonValue;
      },): void {
        config.set(input,);
      },
      setMany: function forkSetMany(input: {
        readonly entries: readonly (readonly [
          string,
          JsonValue
        ])[];
      },): void {
        config.set({
          values: entriesRecord(input.entries,),
        },);
      },
      has: function forkHas(key: string,): boolean {
        return config.has(key,);
      },
      delete: function forkDelete(key: string,): void {
        config.delete(key,);
      },
      appendToArray: function forkAppend(input: {
        readonly key: string;
        readonly value: JsonValue;
      },): void {
        config.appendToArray(input,);
      },
      reset: function forkReset(input: {
        readonly keys: readonly string[];
      },): void {
        config.reset(input,);
      },
      clear: function forkClear(): void {
        config.clear();
      },
      replaceStore: function forkReplaceStore(input: {
        readonly value: JsonRecord;
      },): void {
        config.store = input.value;
      },
      readStore: function forkReadStore(): JsonRecord {
        return config.store;
      },
      readSize: function forkReadSize(): number {
        return config.size;
      },
    },
    sequence,
  });
}
