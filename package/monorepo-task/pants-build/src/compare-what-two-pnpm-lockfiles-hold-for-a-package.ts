/**
 Compares what two pnpm lockfiles hold for one package and everything it depends on, so that a change elsewhere in a
 lockfile says nothing about this package. It reads the two tables it needs line by line, as the manifest writer reads
 the importers, instead of adding a YAML dependency the sandbox would need.

 This file runs inside the Pants sandbox (with Node's type stripping), so it imports nothing.

 @module
 */

/**
 The `packages` and `snapshots` tables of a lockfile: the text of each entry by its key.
 */
export type LockTables = {
  readonly packages: ReadonlyMap<string, string>;
  readonly snapshots: ReadonlyMap<string, string>;
};

/**
 Indentation of an entry's key inside a table.
 */
const KEY_INDENT = '  ';

/**
 Indentation of one dependency inside a snapshot entry.
 */
const DEPENDENCY_INDENT = '      ';

/**
 Removes the quotes pnpm puts around a key that begins with `@`.

 @param text - key or name as the lockfile writes it

 @returns the text without them

 @example
 ```ts
 unquoted("'@types/node'"); // '@types/node'
 ```
 */
function unquoted(text: string,): string {
  return text.startsWith("'",) && text.endsWith("'",)
    ? text.slice(
      1,
      -1,
    )
    : text;
}

/**
 Reads the two tables of a lockfile, in one pass over its lines.

 @param text - lockfile contents

 @returns both tables

 @example
 ```ts
 lockTables(readFileSync('pnpm-lock.yaml', 'utf8'));
 ```
 */
export function lockTables(text: string,): LockTables {
  /**
   Both tables as they grow, each entry as its lines.
   */
  const tables = {
    packages: new Map<string, string>(),
    snapshots: new Map<string, string>(),
  };
  /**
   Table and key of the entry the next indented lines belong to.
   */
  const at: {
    table?: Map<string, string>;
    key?: string;
  } = {};
  for (const line of text.split('\n',)) {
    if (line === '')
      continue;
    if (!line.startsWith(' ',)) {
      delete at.key;
      if (line === 'packages:')
        at.table = tables.packages;
      else if (line === 'snapshots:')
        at.table = tables.snapshots;
      else
        delete at.table;
      continue;
    }
    /**
     The table the line stands in.
     */
    const { table, } = at;
    if (table === undefined)
      continue;
    if (line.startsWith(KEY_INDENT,) && (line.charAt(KEY_INDENT.length,) !== ' ')) {
      /**
       Key line without its indentation.
       */
      const keyLine = line.slice(KEY_INDENT.length,);
      /**
       The same without the empty value some carry.
       */
      const written = keyLine.replace(
        ': {}',
        ':',
      );
      at.key = unquoted(written.slice(
        0,
        -1,
      ),);
      table.set(
        at.key,
        '',
      );
      continue;
    }
    if (at.key !== undefined) {
      /**
       The entry's text so far.
       */
      const held = table.get(at.key,) ?? '';
      table.set(
        at.key,
        `${held}${line}\n`,
      );
    }
  }
  return tables;
}

/**
 Stands for "both lockfiles hold the same".
 */
export const NO_DIFFERENCE: unique symbol = Symbol('every entry is alike',);

/**
 Snapshot keys of the packages one snapshot entry depends on. A `link:` dependency has no entry: it leads to a
 folder of the checkout, whose files the sandbox holds as inputs.

 @param entry - text of the entry

 @param snapshots - table the keys are looked up in

 @returns one key for each dependency

 @example
 ```ts
 dependenciesOf({ entry, snapshots, });
 ```
 */
function dependenciesOf({
  entry,
  snapshots,
}: {
  readonly entry: string;
  readonly snapshots: ReadonlyMap<string, string>;
},): readonly string[] {
  return entry.split('\n',)
    .filter(function namesDependency(line: string,): boolean {
      return line.startsWith(DEPENDENCY_INDENT,) && line.includes(': ',);
    },)
    .flatMap(function keyOf(line: string,): readonly string[] {
      /**
       Where the name ends.
       */
      const colon = line.indexOf(': ',);
      /**
       Dependency name.
       */
      const name = unquoted(line.slice(
        DEPENDENCY_INDENT.length,
        colon,
      ),);
      /**
       Version, or for an alias the whole key.
       */
      const reference = unquoted(line.slice(colon + ': '.length,),);
      if (reference.startsWith('link:',))
        return [];
      /**
       Key when the dependency goes by its own name.
       */
      const ownName = `${name}@${reference}`;
      return [snapshots.has(ownName,) ? ownName : reference,];
    },);
}

/**
 Says whether two lockfiles hold one package alike: its snapshot and what is recorded of its archive.

 @param key - snapshot key

 @param packageKey - its key in the `packages` table

 @param wanted - tables of one lockfile

 @param installed - tables of the other

 @returns whether both entries are the same

 @example
 ```ts
 sameEntries({ key: 'execa@10.2.1', packageKey: 'execa@10.2.1', wanted, installed, });
 ```
 */
function sameEntries({
  key,
  packageKey,
  wanted,
  installed,
}: {
  readonly key: string;
  readonly packageKey: string;
  readonly wanted: LockTables;
  readonly installed: LockTables;
},): boolean {
  /**
   The two snapshot entries.
   */
  const snapshots = [
    wanted.snapshots
      .get(key,),
    installed.snapshots
      .get(key,),
  ];
  /**
   The two `packages` entries.
   */
  const packages = [
    wanted.packages
      .get(packageKey,),
    installed.packages
      .get(packageKey,),
  ];
  return (snapshots[0] === snapshots[1]) && (packages[0] === packages[1]);
}

/**
 Says whether two lockfiles hold the same packages for one dependency and everything it depends on.

 @param start - snapshot key of the dependency

 @param wanted - tables of the lockfile the sandbox holds

 @param installed - tables of the lockfile the install was made from

 @param seen - keys already found the same together with everything they depend on, which grows

 @returns the first key that differs, or {@link NO_DIFFERENCE}

 @mutates seen - gains every key visited, only when none of them differs: a key whose own entry is the same may
 depend on one that is not, and must be walked again for the next package that reaches it

 @example
 ```ts
 firstDifference({ start: 'execa@10.2.1', wanted, installed, seen: new Set(), });
 ```
 */
export function firstDifference({
  start,
  wanted,
  installed,
  seen,
}: {
  readonly start: string;
  readonly wanted: LockTables;
  readonly installed: LockTables;
  readonly seen: Set<string>;
},): string | typeof NO_DIFFERENCE {
  /**
   Keys still to compare.
   */
  const waiting = [start,];
  /**
   Keys whose own entries were found the same in this walk.
   */
  const visited = new Set<string>();
  while (waiting.length > 0) {
    /**
     Key compared now.
     */
    const key = waiting.pop();
    if ((key === undefined)
      || seen.has(key,)
      || visited.has(key,))
      continue;
    /**
     The entry the sandbox's lockfile holds.
     */
    const entry = wanted.snapshots
      .get(key,);
    /**
     Where the peers in a snapshot key begin, after which the `packages` table does not go.
     */
    const peers = key.indexOf('(',);
    /**
     Key in the `packages` table.
     */
    const packageKey = peers === (-1)
      ? key
      : key.slice(
        0,
        peers,
      );
    if ((entry === undefined) || (!sameEntries({
      key,
      packageKey,
      wanted,
      installed,
    },)))
      return key;
    visited.add(key,);
    waiting.push(...dependenciesOf({
      entry,
      snapshots: wanted.snapshots,
    },),);
  }
  for (const key of visited)
    seen.add(key,);
  return NO_DIFFERENCE;
}
