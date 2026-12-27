/**
 Reading fields, environment values and Linux x64 download rows from the
 repository's `chromapm.lock.json` for a `run-commit` machine.

 @module
 */

//region Constants

/**
 The lock file that names the releases this repository pins.
 */
export const TOOLCHAIN_LOCK_FILE_NAME = 'chromapm.lock.json';

/**
 The Linux x64 artifact row of a download.
 */
const LINUX_X64 = 'linux-x64';

/**
 Every lock artifact row this package may read, keyed by the architecture word
 it names.
 */
export const LOCK_ARTIFACT_OF: {
  readonly arm64: string;
  readonly x64: string;
} = {
  arm64: 'linux-arm64',
  x64: LINUX_X64,
};

//endregion Constants

//region Shapes

/**
 One release to download from a URL and check against a digest.
 */
export type DownloadedRelease = {
  /**
   The release's own version word.
   */
  readonly release: string;
  /**
   The address of its archive for the architecture read.
   */
  readonly url: string;
  /**
   The archive's sha256 digest.
   */
  readonly sha256: string;
};

//endregion Shapes

//region Reading

/**
 Whether a parsed JSON value is a record.

 @param value - parsed value

 @returns whether it is an object and not an array

 @example
 ```ts
 isRecord({}); // true
 ```
 */
function isRecord(value: unknown,): value is Record<string, unknown> {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,));
}

/**
 Reads one field of a record, throwing when it is absent.

 @param record - object to read

 @param key - field name

 @param what - description for the error

 @returns the field's value

 @throws Error when the field is absent
 */
function fieldOf({
  key,
  record,
  what,
}: {
  readonly key: string;
  readonly record: Readonly<Record<string, unknown>>;
  readonly what: string;
},): unknown {
  if (!Object.hasOwn(
    record,
    key,
  )) {
    throw new Error(`${what} names no field ${key} in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
  }
  return record[key];
}

/**
 Reads nested fields of a parsed lock value.

 @param value - starting value

 @param names - field names to walk

 @param what - description for the error

 @returns the value at the path

 @throws Error when a field along the path is absent or not an object

 @example
 ```ts
 walkOf({ lock, names: ['tools', 'rust', 'version'], what: 'the Rust version' });
 ```
 */
export function walkOf({
  names,
  value,
  what,
}: {
  readonly names: readonly string[];
  readonly value: unknown;
  readonly what: string;
},): unknown {
  /**
   The value reached so far.
   */
  let current = value;
  for (const name of names) {
    if (!isRecord(current,))
      throw new Error(`${what} is not an object at ${name} in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
    current = fieldOf({
      key: name,
      record: current,
      what,
    },);
  }
  return current;
}

/**
 Reads one text field of the lock.

 @param names - path of the field

 @param lock - parsed lock

 @param what - description for the error

 @returns the field's text

 @throws Error when the field is not text

 @example
 ```ts
 textInLock({ lock, names: ['tools', 'node', 'version'], what: 'the Node version' });
 ```
 */
export function textInLock({
  lock,
  names,
  what,
}: {
  readonly lock: unknown;
  readonly names: readonly string[];
  readonly what: string;
},): string {
  /**
   The field's value.
   */
  const value = walkOf({
    names,
    value: lock,
    what,
  },);
  if ((typeof value) !== 'string')
    throw new Error(`${what} is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
  return value;
}

/**
 Reads one environment value a lock row's `env` block declares, or its default.

 @param lock - parsed lock

 @param row - row name under `tools`

 @param name - environment variable name

 @param fallback - value used when the row declares no such variable

 @returns the declared relative folder or the fallback

 @throws Error when the declared value is not text

 @example
 ```ts
 envValueInLock({ fallback: 'java/1', lock, name: 'JAVA_HOME', row: 'java' });
 ```
 */
export function envValueInLock({
  fallback,
  lock,
  name,
  row,
}: {
  readonly fallback: string;
  readonly lock: unknown;
  readonly name: string;
  readonly row: string;
},): string {
  /**
   The row object holding its `env` block.
   */
  const rowRecord = walkOf({
    names: [
      'tools',
      row,
    ],
    value: lock,
    what: `the ${row} row`,
  },);
  if (!isRecord(rowRecord,))
    throw new Error(`the ${row} row is not an object in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
  if (!Object.hasOwn(
    rowRecord,
    'env',
  ))
    return fallback;
  /**
   The row's environment map.
   */
  const values = rowRecord.env;
  if (!isRecord(values,))
    throw new Error(`the ${row} env is not an object in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
  if (!Object.hasOwn(
    values,
    name,
  ))
    return fallback;
  /**
   The declared value.
   */
  const value = values[name];
  if ((typeof value) !== 'string')
    throw new Error(`${name} is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
  return value;
}

/**
 Reads one optional list of package names from the lock.

 @param lock - parsed lock

 @param names - path of the field

 @param what - description for the error

 @returns the list's text values, empty when the field is absent

 @throws Error when the field is present and is not a list of text

 @example
 ```ts
 packageNamesInLock({ lock, names: ['tools', 'android-sdk', 'options', 'androidPackages'], what: 'the Android SDK packages' });
 ```
 */
export function packageNamesInLock({
  lock,
  names,
  what,
}: {
  readonly lock: unknown;
  readonly names: readonly string[];
  readonly what: string;
},): readonly string[] {
  /**
   The value reached so far.
   */
  let current = lock;
  for (const name of names) {
    if ((!isRecord(current,)) || (!Object.hasOwn(
      current,
      name,
    )))
      return [];
    current = current[name];
  }
  if (!Array.isArray(current,))
    throw new Error(`${what} is not a list in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
  /**
   The package names read so far.
   */
  const packages: string[] = [];
  for (const item of current) {
    if ((typeof item) !== 'string')
      throw new Error(`a ${what} entry is not text in ${TOOLCHAIN_LOCK_FILE_NAME}`,);
    packages.push(item,);
  }
  return packages;
}

/**
 Reads one download row of the lock.

 @param lock - parsed lock

 @param row - row name under `tools`

 @param artifact - lock artifact row to read, Linux x64 when omitted

 @returns the release, URL and digest

 @throws Error when the row, its Linux x64 artifact, URL or digest is absent

 @example
 ```ts
 downloadInLock({ lock, row: 'node' });
 ```
 */
export function downloadInLock({
  artifact = LINUX_X64,
  lock,
  row,
}: {
  readonly artifact?: string;
  readonly lock: unknown;
  readonly row: string;
},): DownloadedRelease {
  /**
   The row's prefix under the lock.
   */
  const base = [
    'tools',
    row,
  ] as const;
  /**
   The row's version.
   */
  const release = textInLock({
    lock,
    names: [
      ...base,
      'version',
    ],
    what: `the ${row} version`,
  },);
  /**
   The row's Linux x64 artifact.
   */
  const artifactPath = [
    ...base,
    'artifacts',
    artifact,
  ] as const;
  /**
   The artifact's URL.
   */
  const url = textInLock({
    lock,
    names: [
      ...artifactPath,
      'url',
    ],
    what: `the ${row} ${artifact} URL`,
  },);
  /**
   The artifact's digest.
   */
  const sha256 = textInLock({
    lock,
    names: [
      ...artifactPath,
      'sha256',
    ],
    what: `the ${row} ${artifact} sha256`,
  },);
  return {
    release,
    sha256,
    url,
  };
}

//endregion Reading
