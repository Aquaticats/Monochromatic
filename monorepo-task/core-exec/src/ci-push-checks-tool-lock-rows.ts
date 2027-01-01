/**
 Reading named rows out of the tool lock, `chromapm.lock.json`, and comparing them between two commits.

 The check chooser runs with the runner's own Node and before any dependency is installed, so the lock is read as JSON
 data and each caller names the rows its check reads.

 @module
 */

import {
  NOTHING_FOUND,
  present,
  type Absence,
} from './ci-push-checks-types.ts';

//region Reading one lock

/**
 Whether a value is a non-null, non-array object.

 @param value - the value to narrow

 @returns whether the value is a record

 @example
 ```ts
 isObjectOfKeys({}); // true
 ```
 */
function isObjectOfKeys(value: unknown,): value is Readonly<Record<string, unknown>> {
  if ((typeof value) !== 'object') return false;
  return (value !== null) && (!Array.isArray(value,));
}

/**
 The tool rows of one lock text, or nothing for a text that is no tool lock.

 @param text - the lock file's text

 @returns the tools object, or nothing

 @example
 ```ts
 parsedToolsOf('{"tools":{"node":{"version":"26.0.0"}}}');
 ```
 */
function parsedToolsOf(text: string,): Absence<Readonly<Record<string, unknown>>> {
  try {
    /**
     The lock as a value.
     */
    const lock: unknown = JSON.parse(text,);
    if ((!isObjectOfKeys(lock,)) || (!('tools' in lock))) return NOTHING_FOUND;
    /**
     The lock's tool rows.
     */
    const { tools, } = lock;
    if (!isObjectOfKeys(tools,)) return NOTHING_FOUND;
    return present(tools,);
  }
  catch (error) {
    // A lock that is not JSON reads as no tool lock, which the caller answers by testing every package.
    void String(error,);
    return NOTHING_FOUND;
  }
}

/**
 One tool's row under the tool's own name or the name with its source.

 @param tools - the lock's tool rows

 @param name - the tool's name

 @returns the row, or null when the lock names none

 @example
 ```ts
 toolRowOf({ tools: { 'cargo:zig': { version: '0.15.0' } }, name: 'zig' }); // { version: '0.15.0' }
 ```
 */
function toolRowOf({
  tools,
  name,
}: {
  readonly tools: Readonly<Record<string, unknown>>;
  readonly name: string;
},): unknown {
  /**
   The row under the tool's own name.
   */
  const own: unknown = Reflect.get(
    tools,
    name,
  );
  if (own !== undefined) return own;
  /**
   The row under the name with its source.
   */
  const sourced: unknown = Reflect.get(
    tools,
    `cargo:${name}`,
  );
  return sourced ?? null;
}

/**
 Some rows of the tool lock, as one text, or nothing when the lock cannot be read. A tool the lock names with its source,
 as `cargo:zig`, is read by either spelling.

 @param text - the tool lock's text

 @param names - the rows' names

 @returns the rows as JSON text, or an empty string for a text that is no tool lock

 @example
 ```ts
 toolRowsOf({ text: '{"tools":{"rust":{"version":"nightly-2026-12-24"}}}', names: ['rust'] });
 ```
 */
export function toolRowsOf({
  text,
  names,
}: {
  readonly text: string;
  readonly names: readonly string[];
},): string {
  /**
   The lock's tool rows, or nothing for a text that is no tool lock.
   */
  const tools = parsedToolsOf(text,);
  if (!tools.present) return '';
  return JSON.stringify(names.map(function rowOf(name: string,): unknown {
    return toolRowOf({
      tools: tools.value,
      name,
    },);
  },),);
}

//endregion Reading one lock

//region Comparing two locks

/**
 What a change of named tool rows between two lock texts is.
 */
export type ToolLockChange = {
  /**
   Whether both lock texts could be read as tool locks.
   */
  readonly readable: boolean;
  /**
   The key in the lock of each named row whose value differs.
   */
  readonly rows: readonly string[];
};

/**
 Whether a change of the tool lock moved the named rows or left a lock that could not be read.

 @param change - what the lock change did to the named rows

 @returns whether the check must treat the rows as changed

 @example
 ```ts
 toolLockChangeMovesRows({ readable: true, rows: [] }); // false
 ```
 */
export function toolLockChangeMovesRows(change: ToolLockChange,): boolean {
  /**
   What the lock change reported of the rows.
   */
  const {
    readable,
    rows,
  } = change;
  if (!readable) return true;
  return rows.length > 0;
}

/**
 Whether some rows of the tool lock differ between two texts of it. A lock that cannot be read counts as a difference.

 @param before - the lock at the range's start

 @param after - the lock at its head

 @param names - the rows' names

 @returns whether they differ

 @example
 ```ts
 toolLockRowsDiffer({ before: '{}', after: '{}', names: ['rust'] }); // true
 ```
 */
export function toolLockRowsDiffer({
  before,
  after,
  names,
}: {
  readonly before: string;
  readonly after: string;
  readonly names: readonly string[];
},): boolean {
  return toolLockChangeMovesRows(toolLockChangesOf({
    before,
    after,
    names,
  },),);
}

/**
 What a change of named tool rows between two lock texts is: whether both locks could be read, and which rows differ.

 @param before - the lock at the start of the range

 @param after - the lock at the commit under test

 @param names - the rows' names

 @returns whether the locks could be read, and each changed row's key in the lock

 @example
 ```ts
 toolLockChangesOf({ before, after, names: ['node'] }); // { readable: true, rows: ['node'] }
 ```
 */
export function toolLockChangesOf({
  before,
  after,
  names,
}: {
  readonly before: string;
  readonly after: string;
  readonly names: readonly string[];
},): ToolLockChange {
  /**
   The lock's tool rows at each end of the range.
   */
  const [earlier, later,] = [
    parsedToolsOf(before,),
    parsedToolsOf(after,),
  ];
  if ((!earlier.present) || (!later.present)) return {
    readable: false,
    rows: names,
  };
  /**
   The rows that differ between the two locks.
   */
  const rows = names.filter(function differs(name: string,): boolean {
    return JSON.stringify(toolRowOf({
      tools: earlier.value,
      name,
    },),) !== JSON.stringify(toolRowOf({
      tools: later.value,
      name,
    },),);
  },)
    .map(function keyOf(name: string,): string {
      if (Object.hasOwn(
        later.value,
        name,
      )) return name;
      if (Object.hasOwn(
        later.value,
        `cargo:${name}`,
      )) return `cargo:${name}`;
      if (Object.hasOwn(
        earlier.value,
        name,
      )) return name;
      if (Object.hasOwn(
        earlier.value,
        `cargo:${name}`,
      )) return `cargo:${name}`;
      return name;
    },);
  return {
    readable: true,
    rows,
  };
}

//endregion Comparing two locks
