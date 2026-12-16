/**
 Shared store adapter types, disposable directories, and sequence runner used
 by the fork and upstream `conf` adapters.
 
 Each adapter exposes one uniform operation surface over its store under test,
 runs a generated sequence in a disposable temp directory, and returns one
 observation record:
 per-operation results
 (read values,
 probes,
 thrown error names and message texts),
 final store contents,
 item count,
 and the config file's parsed `JSON`.
 
 @module
 */

import {
  existsSync,
  mkdtempSync,
  readFileSync,
  rmSync,
} from 'node:fs';
import { tmpdir, } from 'node:os';
import { join, } from 'node:path';

import type {
  JsonRecord,
  JsonValue,
  StoreOperation,
  StoreOperationSequence,
} from './store-operations.ts';

//region Types

/**
 Base error class observed from a thrown value:
 `TypeError`,
 plain `Error`,
 or a thrown non-`Error`.
 */
export type ErrorBase = 'TypeError' | 'Error' | 'ThrownValue';

/**
 Result of one store operation.
 */
export type OperationOutcome =
  | {
    /**
     Operation completed without throwing.
     */
    readonly kind: 'ok';
  }
    | {
    /**
     `get` result for a key that resolved to a stored value,
     normalized to plain `JSON`.
     */
      readonly kind: 'value';
    /**
     Whether the key resolved to a stored value.
     */
      readonly found: true;
    /**
     Value read,
     normalized to plain `JSON`.
     */
      readonly value: JsonValue;
    }
    | {
    /**
     `get` result for a missing key;
     `value` is `undefined` exactly when `found` is `false`.
     */
      readonly kind: 'value';
    /**
     Whether the key resolved to a stored value.
     */
      readonly found: false;
    /**
     Value read,
     `undefined` for a missing key.
     */
      readonly value: undefined;
    }
    | {
    /**
     `has` result.
     */
      readonly kind: 'boolean';
    /**
     Probe answer.
     */
      readonly value: boolean;
    }
    | {
    /**
     Operation threw.
     */
      readonly kind: 'threw';
    /**
     Thrown error's `name`.
     */
      readonly errorName: string;
    /**
     Thrown error's base class.
     */
      readonly errorBase: ErrorBase;
    /**
     Thrown error's `message`.
     */
      readonly errorMessage: string;
    };

/**
 Observable record of one operation-sequence run.
 */
export type StoreObservation = {
  /**
   Per-operation results,
   in sequence order.
   */
  readonly outcomes: readonly OperationOutcome[];
  /**
   Whole store after the sequence,
   normalized to plain `JSON`.
   */
  readonly finalStore: JsonRecord;
  /**
   Item count reported by the store after the sequence.
   */
  readonly size: number;
  /**
   Parsed config-file contents after the sequence,
   or `'absent'` when no file was written.
   */
  readonly fileContents: JsonRecord | 'absent';
};

/**
 Result of one store read:
 `found` says whether a key resolved,
 and only a found read carries a value.
 */
export type StoreReadResult =
  | {
    /**
     The key did not resolve to a stored value.
     */
    readonly found: false;
  }
    | {
    /**
     The key resolved to a stored value.
     */
      readonly found: true;
    /**
     Value read from the store.
     */
      readonly value: JsonValue;
    };

/**
 Minimal store surface the runner drives:
 one implementation adapter per store under comparison.
 */
export type StoreSurface = {
  /**
   Path of the config file this store persists to.
   */
  readonly path: string;
  /**
   Reads one key,
   with an optional default for missing keys.
   */
  readonly get: (input: {
    readonly key: string;
    readonly useDefault: boolean;
    readonly defaultValue: JsonValue;
  },) => StoreReadResult;
  /**
   Places one keyed value.
   */
  readonly setOne: (input: {
    readonly key: string;
    readonly value: JsonValue;
  },) => void;
  /**
   Places many keyed values at once.
   */
  readonly setMany: (input: {
    readonly entries: readonly (readonly [
      string,
      JsonValue
    ])[];
  },) => void;
  /**
   Probes one key.
   */
  readonly has: (key: string,) => boolean;
  /**
   Removes one key.
   */
  readonly delete: (key: string,) => void;
  /**
   Appends one item to one key's array value.
   */
  readonly appendToArray: (input: {
    readonly key: string;
    readonly value: JsonValue;
  },) => void;
  /**
   Restores listed keys to their defaults.
   */
  readonly reset: (input: {
    readonly keys: readonly string[];
  },) => void;
  /**
   Restores the whole store to its defaults.
   */
  readonly clear: () => void;
  /**
   Replaces the whole store.
   */
  readonly replaceStore: (input: {
    readonly value: JsonRecord;
  },) => void;
  /**
   Reads the whole store.
   */
  readonly readStore: () => JsonRecord;
  /**
   Reads the item count.
   */
  readonly readSize: () => number;
};

//endregion Types

//region Fixtures

/**
 Prefix of every disposable store directory this module creates.
 */
const TEMP_DIR_PREFIX = 'conf-fork-fuzz-';

/**
 Marker reported instead of file contents when no config file exists.
 */
const ABSENT_FILE = 'absent' as const;

//endregion Fixtures

//region Helpers

/**
 Creates a disposable temp directory for one store run.
 
 @returns Handle carrying the directory path and its removal hook;
 consume it with `using` so the directory is removed however the run ends.
 
 @example
 ```ts
 using dir = createTempStoreDir();
 ```
 */
export function createTempStoreDir(): {
  readonly path: string;
  [Symbol.dispose]: () => void;
} {
  /**
   Absolute path of the created directory.
   */
  // oxlint-disable-next-line no-restricted-syntax/no-sync -- Synchronous conf adapters mirror the fork's sync contract (package/upstream-fork/conf/DECISION.sync-api.md); the disposable directory must exist before the synchronous store constructor runs.
  const path = mkdtempSync(join(
    tmpdir(),
    TEMP_DIR_PREFIX,
  ),);
  return {
    path,
    [Symbol.dispose]: function removeTempStoreDir(): void {
      // oxlint-disable-next-line no-restricted-syntax/no-sync -- The synchronous store contract's disposable directory is removed when the adapter's `using` scope exits; see package/upstream-fork/conf/DECISION.sync-api.md.
      rmSync(
        path,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}

/**
 Normalizes a `JSON`-safe value to plain `JSON`,
 dropping prototypes and shared references so cross-implementation
 comparison is shape-exact.
 
 @param value - Value read from a store.
 
 @returns Plain-`JSON` copy of `value`.
 
 @example
 ```ts
 jsonClone([1, { a: 2 },]); // => [1, { a: 2 }]
 ```
 */
export function jsonClone(value: JsonValue,): JsonValue {
  // oxlint-disable-next-line typescript/no-unsafe-type-assertion, unicorn/prefer-structured-clone -- JSON round-tripping a JSON-safe value yields the same JSON-safe shape, drops prototypes and shared references for shape-exact comparison, which structuredClone preserves; the assertion restores the generator's type.
  return JSON.parse(JSON.stringify(value,),) as JsonValue;
}

/**
 Renders a thrown value for cross-implementation comparison:
 name,
 base class,
 and message text.
 
 @param error - Value the operation threw.
 
 @throws Error when a thrown non-`Error` cannot be stringified.
 
 @returns Name,
 base class,
 and message of the thrown value.
 
 @example
 ```ts
 describeThrown(new TypeError('bad',),);
 // => { errorName: 'TypeError', errorBase: 'TypeError', errorMessage: 'bad' }
 ```
 */
function describeThrown(error: unknown,): {
  readonly errorName: string;
  readonly errorBase: ErrorBase;
  readonly errorMessage: string;
} {
  if (Error.isError(error,))
    return {
      errorName: error.name,
      errorBase: (error instanceof TypeError)
        ? 'TypeError'
        : 'Error',
      errorMessage: error.message,
    };

  return {
    errorName: 'ThrownValue',
    errorBase: 'ThrownValue',
    errorMessage: String(error,),
  };
}

/**
 Converts one operation's entries to the values record both multi-`set`
 call shapes accept.
 
 @param entries - Key-value entries generated for the multi-`set`.
 
 @returns Record built through `Object.fromEntries`,
 keeping generated `__proto__` keys own.
 
 @example
 ```ts
 entriesRecord([['a', 1],]); // => { a: 1 }
 ```
 */
export function entriesRecord(entries: readonly (readonly [
  string,
  JsonValue
])[],): Record<string, JsonValue> {
  return Object.fromEntries(entries,);
}

//endregion Helpers

//region Runner

/**
 Runs one operation against one store surface and records its outcome.
 
 @param surface - Store surface under test.
 
 @param operation - Generated operation to run.
 
 @returns Outcome of the operation:
 read value,
 probe answer,
 or thrown error description.
 
 @example
 ```ts
 const outcome = observeOperation({ surface, operation, });
 ```
 */
function observeOperation(
  {
    surface,
    operation,
  }: {
    readonly surface: StoreSurface;
    readonly operation: StoreOperation;
  },
): OperationOutcome {
  try {
    if (operation.kind === 'setOne') {
      surface.setOne({
        key: operation.key,
        value: operation.value,
      },);
      return {
        kind: 'ok',
      };
    }

    if (operation.kind === 'setMany') {
      surface.setMany({
        entries: operation.entries,
      },);
      return {
        kind: 'ok',
      };
    }

    if (operation.kind === 'get') {
      /**
       Result the key resolved to; `found` says whether it was stored.
       */
      const result = surface.get({
        key: operation.key,
        useDefault: operation.useDefault,
        defaultValue: operation.defaultValue,
      },);
      if (!result.found)
        return {
          kind: 'value',
          found: false,
          value: undefined,
        };
      return {
        kind: 'value',
        found: true,
        value: jsonClone(result.value,),
      };
    }

    if (operation.kind === 'has')
      return {
        kind: 'boolean',
        value: surface.has(operation.key,),
      };

    if (operation.kind === 'delete') {
      surface.delete(operation.key,);
      return {
        kind: 'ok',
      };
    }

    if (operation.kind === 'appendToArray') {
      surface.appendToArray({
        key: operation.key,
        value: operation.value,
      },);
      return {
        kind: 'ok',
      };
    }

    if (operation.kind === 'reset') {
      surface.reset({
        keys: operation.keys,
      },);
      return {
        kind: 'ok',
      };
    }

    if (operation.kind === 'clear') {
      surface.clear();
      return {
        kind: 'ok',
      };
    }

    surface.replaceStore({
      value: operation.value,
    },);
    return {
      kind: 'ok',
    };
  }
  catch (error) {
    return {
      kind: 'threw',
      ...describeThrown(error,),
    };
  }
}

/**
 Runs one operation sequence against one store surface and records the
 observation.
 
 @param surface - Store surface under test.
 
 @param sequence - Generated operations to run in order.
 
 @returns Observation of per-operation outcomes,
 final store,
 item count,
 and file contents.
 
 @example
 ```ts
 const observation = runSequence({ surface, sequence, });
 ```
 */
export function runSequence(
  {
    surface,
    sequence,
  }: {
    readonly surface: StoreSurface;
    readonly sequence: StoreOperationSequence;
  },
): StoreObservation {
  /**
   Per-operation outcomes,
   in sequence order.
   */
  const outcomes = sequence.operations
    .map(function observeOne(operation: StoreOperation,): OperationOutcome {
      return observeOperation({
        surface,
        operation,
      },);
    },);
  /**
   Parsed config-file contents after the sequence,
   or the absent marker.
   */
  /* oxlint-disable no-restricted-syntax/no-sync -- Synchronous conf adapters mirror the fork's sync contract (package/upstream-fork/conf/DECISION.sync-api.md): checking the config file's presence and reading its JSON both happen before the adapter returns its synchronous observation. */
  const fileContents: JsonRecord | 'absent' = existsSync(surface.path,)
    // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- the config file always holds JSON-object contents in these runs
    ? JSON.parse(readFileSync(
      surface.path,
      'utf8',
    ),) as JsonRecord
    : ABSENT_FILE;
  /* oxlint-enable no-restricted-syntax/no-sync */

  return {
    outcomes,
    finalStore: {
      ...surface.readStore(),
    },
    size: surface.readSize(),
    fileContents,
  };
}

//endregion Runner
