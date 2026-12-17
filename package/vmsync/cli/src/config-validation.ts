/**
 Runtime validation of `vmsync.jsonc` configs.
 
 JSONC parsing is owned by `@monochromatic-dev/jsonc-edit-core-ts`; this module
 validates the field shape and names the config file and field when a value is wrong.
 
 @module
 */

import {
  jsoncGetValue,
  parseJsonc,
  type StringJsonc,
} from '@monochromatic-dev/jsonc-edit-core-ts/ts';

import type {
  SyncState,
  VmsyncConfig,
} from './types.ts';


//region Config validation

/**
 Names the JSON type of a value in a config validation error.
 
 @param value - parsed value read from the config file
 
 @returns a short description of what the file carried
 
 @example
 ```ts
 describeValue(undefined); // 'missing'
 ```
 */
function describeValue(value: unknown,): string {
  if (value === undefined)
    return 'missing';
  if (value === null)
    return 'null';
  if (Array.isArray(value,))
    return 'array';
  return typeof value;
}

/**
 Throws a validation error naming the config file, the field, and what was expected.
 
 @param filePath - path of the config file being read
 
 @param field - dotted path of the invalid field
 
 @param expected - description of the required shape
 
 @param value - parsed value found at the field
 
 @throws Error naming the file and field
 
 @example
 ```ts
 validationError({ filePath: '/data/alpine/vmsync.jsonc', field: 'boot', expected: 'an object', value: undefined });
 ```
 */
function validationError(
  {
    filePath,
    field,
    expected,
    value,
  }: {
    readonly filePath: string;
    readonly field: string;
    readonly expected: string;
    readonly value: unknown;
  },
): never {
  throw new Error(
    `invalid vmsync config ${filePath}: field "${field}" must be ${expected} (found ${
      describeValue(value,)
    })`,
  );
}

/**
 Whether a parsed JSON value is a plain object.
 
 @param value - parsed value to inspect
 
 @returns true when the value is a non-null non-array object
 
 @example
 ```ts
 isRecord({ boot: {} }); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Requires a parsed config field to be a plain object.
 
 @param filePath - path of the config file being read
 
 @param field - dotted path of the field being checked
 
 @param value - parsed value found at the field
 
 @returns the object value
 
 @throws Error naming the file and field when the value is not an object
 */
function requireObject(
  {
    filePath,
    field,
    value,
  }: {
    readonly filePath: string;
    readonly field: string;
    readonly value: unknown;
  },
): Record<string, unknown> {
  if (!isRecord(value,)) {
    validationError({
      filePath,
      field,
      expected: 'an object',
      value,
    },);
  }
  return value;
}

/**
 Requires a parsed config field to be a string.
 
 @param filePath - path of the config file being read
 
 @param field - dotted path of the field being checked
 
 @param value - parsed value found at the field
 
 @returns the string value
 
 @throws Error naming the file and field when the value is not a string
 */
function requireString(
  {
    filePath,
    field,
    value,
  }: {
    readonly filePath: string;
    readonly field: string;
    readonly value: unknown;
  },
): string {
  if ((typeof value) !== 'string') {
    validationError({
      filePath,
      field,
      expected: 'a string',
      value,
    },);
  }
  return value;
}

/**
 Requires a parsed config field to be a finite number.
 
 @param filePath - path of the config file being read
 
 @param field - dotted path of the field being checked
 
 @param value - parsed value found at the field
 
 @returns the number value
 
 @throws Error naming the file and field when the value is not a finite number
 */
function requireNumber(
  {
    filePath,
    field,
    value,
  }: {
    readonly filePath: string;
    readonly field: string;
    readonly value: unknown;
  },
): number {
  if (((typeof value) !== 'number') || (!Number.isFinite(value,))) {
    validationError({
      filePath,
      field,
      expected: 'a finite number',
      value,
    },);
  }
  return value;
}

/**
 Requires a parsed config field to be a positive integer.
 
 @param filePath - path of the config file being read
 
 @param field - dotted path of the field being checked
 
 @param value - parsed value found at the field
 
 @returns the integer value
 
 @throws Error naming the file and field when the value is not a positive integer
 */
function requirePositiveInteger(
  {
    filePath,
    field,
    value,
  }: {
    readonly filePath: string;
    readonly field: string;
    readonly value: unknown;
  },
): number {
  if (
    ((typeof value) !== 'number')
      || (!Number.isInteger(value,))
      || (value < 1)
  ) {
    validationError({
      filePath,
      field,
      expected: 'a positive integer',
      value,
    },);
  }
  return value;
}

/**
 Requires a parsed config field to be a boolean.
 
 @param filePath - path of the config file being read
 
 @param field - dotted path of the field being checked
 
 @param value - parsed value found at the field
 
 @returns the boolean value
 
 @throws Error naming the file and field when the value is not a boolean
 */
function requireBoolean(
  {
    filePath,
    field,
    value,
  }: {
    readonly filePath: string;
    readonly field: string;
    readonly value: unknown;
  },
): boolean {
  if ((typeof value) !== 'boolean') {
    validationError({
      filePath,
      field,
      expected: 'a boolean',
      value,
    },);
  }
  return value;
}

/**
 Parses JSONC text, naming the config file when the text is malformed.
 
 @param filePath - path of the config file being read
 
 @param source - raw JSONC file contents
 
 @returns the parsed JSON value before field validation
 
 @throws Error naming the file when the text is not valid JSONC
 */
function parseJsoncFile(
  {
    filePath,
    source,
  }: {
    readonly filePath: string;
    readonly source: string;
  },
): unknown {
  try {
    /**
     Parsed comment-preserving document owned by jsonc-edit.
     */
    const document = parseJsonc({
      // oxlint-disable-next-line typescript/no-unsafe-type-assertion -- config file text crosses the compile-time StringJsonc brand at the parser boundary, where parseJsonc validates the whole document.
      source: source as StringJsonc,
    },);
    /**
     Plain JSON value with comments discarded for field validation.
     */
    const value: unknown = jsoncGetValue({
      state: { root: document, },
      path: [],
    },);
    return value;
  }
  catch (error) {
    if (!Error.isError(error,))
      throw error;
    throw new Error(
      `invalid JSON in vmsync config ${filePath}: ${error.message}`,
      { cause: error, },
    );
  }
}

/**
 Parses JSONC config text and validates every required field.
 
 @param filePath - path of the config file being read
 
 @param source - raw JSONC file contents
 
 @returns validated {@link VmsyncConfig}
 
 @throws Error naming the file when the text is not valid JSONC, has an invalid field, or lacks one
 
 @example
 ```ts
 parseVmsyncConfig({ filePath: '/data/alpine/vmsync.jsonc', source });
 ```
 */
export function parseVmsyncConfig(
  {
    filePath,
    source,
  }: {
    readonly filePath: string;
    readonly source: string;
  },
): VmsyncConfig {
  /**
   Parsed JSON document before field validation.
   */
  const parsed = parseJsoncFile({
    filePath,
    source,
  },);
  /**
   Root config object whose fields are validated below.
   */
  const root = requireObject({
    filePath,
    field: 'root',
    value: parsed,
  },);
  /**
   Boot settings object.
   */
  const boot = requireObject({
    filePath,
    field: 'boot',
    value: root.boot,
  },);
  /**
   Sync state object.
   */
  const state = requireObject({
    filePath,
    field: 'state',
    value: root.state,
  },);
  /**
   Checksum map inside the sync state.
   */
  const checksums = requireObject({
    filePath,
    field: 'state.checksums',
    value: state.checksums,
  },);
  /**
   Optional hypervisor recorded at the last boot.
   */
  const { lastBootHypervisor, } = state;
  if (
    (lastBootHypervisor !== undefined)
      && (lastBootHypervisor !== 'kvm')
      && (lastBootHypervisor !== 'hyperv')
  ) {
    validationError({
      filePath,
      field: 'state.lastBootHypervisor',
      expected: '"kvm" or "hyperv"',
      value: lastBootHypervisor,
    },);
  }
  /**
   Optional timestamp recorded at the last boot.
   */
  const { lastBootAt, } = state;
  if ((lastBootAt !== undefined) && ((typeof lastBootAt) !== 'string')) {
    validationError({
      filePath,
      field: 'state.lastBootAt',
      expected: 'a string',
      value: lastBootAt,
    },);
  }
  /**
   Validated sync state, including its optional boot fields.
   */
  const stateConfig: SyncState = {
    synced: requireBoolean({
      filePath,
      field: 'state.synced',
      value: state.synced,
    },),
    checksums: {
      qcow2: requireString({
        filePath,
        field: 'state.checksums.qcow2',
        value: checksums.qcow2,
      },),
      vhdx: requireString({
        filePath,
        field: 'state.checksums.vhdx',
        value: checksums.vhdx,
      },),
    },
  };
  if (lastBootHypervisor !== undefined)
    stateConfig.lastBootHypervisor = lastBootHypervisor;
  if (lastBootAt !== undefined)
    stateConfig.lastBootAt = lastBootAt;
  return {
    name: requireString({
      filePath,
      field: 'name',
      value: root.name,
    },),
    importedFrom: requireString({
      filePath,
      field: 'importedFrom',
      value: root.importedFrom,
    },),
    importedAt: requireString({
      filePath,
      field: 'importedAt',
      value: root.importedAt,
    },),
    diskSizeBytes: requireNumber({
      filePath,
      field: 'diskSizeBytes',
      value: root.diskSizeBytes,
    },),
    boot: {
      memory: requireString({
        filePath,
        field: 'boot.memory',
        value: boot.memory,
      },),
      cpus: requirePositiveInteger({
        filePath,
        field: 'boot.cpus',
        value: boot.cpus,
      },),
    },
    state: stateConfig,
  };
}

//endregion Config validation
