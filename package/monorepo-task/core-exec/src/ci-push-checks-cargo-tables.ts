/**
 The Cargo table syntax the dependency graph follows: which table headers name crates another manifest depends on, and
 how a `path =` value is read from one line.

 @module
 */

/**
 The Cargo tables whose `path =` entries are followed, by name.

 `[lib]`, `[[bin]]`, `[[bench]]`, `[[test]]` and `[[example]]` hold a `path =` too, and it names a file inside the same
 crate rather than another crate, so only a table named here is read.
 */
const FOLLOWED_CARGO_TABLES: readonly string[] = [
  'dependencies',
  'dev-dependencies',
  'build-dependencies',
  'workspace.dependencies',
];

/**
 The Cargo tables a `target` block holds, which follow the same three names.
 */
const FOLLOWED_TARGET_TABLES: readonly string[] = [
  'dependencies',
  'dev-dependencies',
  'build-dependencies',
];

/**
 The name a Cargo table header declares, with its brackets and any `target` prefix removed.

 @param header - one table header line, as `[dependencies.serde]` or `[[bin]]`

 @returns the table's own name, as `dependencies.serde` or `bin`

 @example
 ```ts
 tableNameOf('[target.\'cfg(unix)\'.dependencies]'); // 'dependencies'
 tableNameOf('[[bin]]'); // 'bin'
 ```
 */
export function tableNameOf(header: string,): string {
  /**
   The header without its leading and trailing brackets.
   */
  const name = header.replaceAll(
    '[[',
    '',
  )
    .replaceAll(
    ']]',
    '',
    )
    .replaceAll(
    '[',
    '',
    )
    .replaceAll(
    ']',
    '',
    )
    .trim();
  /**
   The table's name with a `target` block's condition removed, which has no bearing on whether the table is followed.
   */
  const targetAt = name.indexOf('target.',);
  if (targetAt !== 0) return name;
  for (const target of FOLLOWED_TARGET_TABLES) {
    if (name.endsWith(`.${target}`,)) return target;
  }
  return name;
}

/**
 Whether one Cargo table's `path =` entries name other crates.

 @param table - a table's name, as `tableNameOf` writes it

 @returns whether the table's entries are dependencies

 @example
 ```ts
 followsTable('dependencies.forbidden-regex'); // true
 followsTable('lib'); // false
 ```
 */
export function followsTable(table: string,): boolean {
  for (const followed of FOLLOWED_CARGO_TABLES) {
    if (table === followed) return true;
  }
  for (const followed of FOLLOWED_TARGET_TABLES) {
    if (table.startsWith(`${followed}.`,)) return true;
  }
  return false;
}

/**
 The quoted value after one key on one line, as a Cargo table writes `path = "../core"`.

 @param options - the line and the key to read

 @returns the quoted text, or an empty string when the line holds no such key with a quoted value

 @example
 ```ts
 quotedValueAfter({ line: 'a = { path = "../core", version = "1" }', key: 'path' }); // '../core'
 ```
 */
/**
 The quoted value after one key on one line, as a Cargo table writes `path = "../core"`.

 @param line - the manifest line the value is read from

 @param key - the Cargo key whose quoted value is read

 @returns the quoted text, or an empty string when the line holds no such key with a quoted value

 @example
 ```ts
 quotedValueAfter({ line: 'a = { path = "../core", version = "1" }', key: 'path' }); // '../core'
 ```
 */
export function quotedValueAfter({
  line,
  key,
}: {
  readonly line: string;
  readonly key: string;
},): string {
  /**
   Where the key's own name stands on this line.
   */
  const keyAt = line.indexOf(`${key} =`,);
  if (keyAt === (-1)) return '';
  /**
   Where the quoted value opens, after that key.
   */
  const opensAt = line.indexOf(
    '"',
    keyAt + key.length,
  );
  if (opensAt === (-1)) return '';
  /**
   Where the quoted value closes.
   */
  const closesAt = line.indexOf(
    '"',
    opensAt + 1,
  );
  if (closesAt === (-1)) return '';
  return line.slice(
    opensAt + 1,
    closesAt,
  );
}
