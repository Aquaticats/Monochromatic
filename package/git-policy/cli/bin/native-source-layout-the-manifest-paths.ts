/**
 The manifest paths, tables and assignments of the crate layout.
 */

/**
 The crate's manifest, as the source root and the edition are read from it.
 */
export type ManifestPaths = {
  /**
   Each `[lib]` or `[[bin]]` path the manifest gives, as it stands in the file.
   */
  readonly paths: readonly string[];
  /**
   The edition the package declares.
   */
  readonly edition: string;
};

/**
 The paths and the edition a crate's `Cargo.toml` gives.

 @param text - the manifest's text

 @returns each section's path and the package's edition

 @example
 ```ts
 manifestPaths({ text: '[package]\nedition = "2024"\n[lib]\npath = "src/lib.rs"\n' });
 ```
 */
export function manifestPaths({ text, }: {
  readonly text: string;
},): ManifestPaths {
  /**
   The manifest read as its tables, each with the lines that stand under its header.
   */
  const tables: readonly ManifestTable[] = tablesOf({ text, },);
  /**
   The `[lib]` and `[[bin]]` paths a source root is read from, each as the manifest writes it.
   */
  const paths: readonly string[] = tables
    .filter(function namesASourceRoot(table): boolean {
      return (table.name === 'lib') || (table.name === 'bin');
    },)
    .flatMap(function pathsOf(table): readonly string[] {
      return valuesOfKey({
        table,
        key: 'path',
      },);
    },);
  /**
   The editions the manifest declares, in the order it declares them, of which the last stands.
   */
  const editions: readonly string[] = tables.flatMap(function editionsOf(table): readonly string[] {
    return valuesOfKey({
      table,
      key: 'edition',
    },);
  },);
  return {
    paths,
    edition: editions.at(-1,) ?? '',
  };
}

/**
 One table of a `Cargo.toml`: its header's name and the lines under it, up to the header that follows.
 */
type ManifestTable = {
  /**
   The name between the header's brackets, as `package`, `lib`, `bin` or `profile.release`.
   */
  readonly name: string;
  /**
   The lines under the header, up to the next header or the end of the file.
   */
  readonly lines: readonly string[];
};

/**
 The tables of one manifest, in the order the file writes them.

 @param text - the manifest's text

 @returns each table with the lines that stand under its header

 @example
 ```ts
 tablesOf({ text: '[package]\nedition = "2024"\n' }); // [{ name: 'package', lines: ['edition = "2024"'] }]
 ```
 */
function tablesOf({ text }: { readonly text: string; }): readonly ManifestTable[] {
  /**
   The manifest's lines, which each table's lines are cut from.
   */
  const lines: readonly string[] = text.split('\n',);
  /**
   Every line that opens a table, in the order the file writes them.
   */
  const headers: readonly TableHeader[] = tableHeadersOf({ lines, },);
  return headers.map(function tableOf(
    header,
    position
  ): ManifestTable {
    /**
     The header that ends this table, which is absent for the file's last table.
     */
    const next = headers[position + 1];
    return {
      name: header.name,
      lines: lines.slice(
        header.line + 1,
        next === undefined ? lines.length : next.line,
      ),
    };
  },);
}

/**
 One table header of a `Cargo.toml`.
 */
type TableHeader = {
  /**
   The line the header stands on, counted from the file's first line.
   */
  readonly line: number;
  /**
   The name between the header's brackets, with `[[bin]]`'s second pair taken off.
   */
  readonly name: string;
};

/**
 Every line of a manifest that opens a table, and the name it opens.

 @param lines - the manifest's lines

 @returns each header's line and name, in the order the file writes them

 @example
 ```ts
 tableHeadersOf({ lines: ['[lib]', 'path = "src/lib.rs"'] }); // [{ line: 0, name: 'lib' }]
 ```
 */
function tableHeadersOf({ lines }: { readonly lines: readonly string[]; }): readonly TableHeader[] {
  /**
   The headers read so far, in the order the file writes them.
   */
  const headers: TableHeader[] = [];
  for (const [line, text] of lines.entries()) {
    /**
     The name this line opens, or the sentinel of a line that opens no table.
     */
    const name = tableNameOf({ line: text, },);
    if (name === NOT_A_TABLE) continue;
    headers.push({
      line,
      name,
    },);
  }
  return headers;
}

/**
 The sentinel of a manifest line that opens no table.
 */
const NOT_A_TABLE: unique symbol = Symbol('a manifest line opens no bracketed table');

/**
 The name a manifest line opens between its brackets, when it opens a table at all.

 Both `[name]` and `[[name]]` open a table, the second form being an array of tables.

 @param line - one line of the manifest

 @returns the name between the brackets, or {@link NOT_A_TABLE} for a line that opens none

 @example
 ```ts
 tableNameOf({ line: '[[bin]]' }); // 'bin'
 tableNameOf({ line: 'path = "src/main.rs"' }); // NOT_A_TABLE
 ```
 */
function tableNameOf({ line }: { readonly line: string; }): string | typeof NOT_A_TABLE {
  /**
   The line without the indentation the file may write before it.
   */
  const trimmed: string = line.trim();
  if ((!trimmed.startsWith('[',)) || (!trimmed.endsWith(']',))) return NOT_A_TABLE;
  /**
   What stands between the brackets, which the array-of-tables form wraps in a second pair.
   */
  const between: string = trimmed.slice(
    1,
    -1,
  );
  return between.startsWith('[',) && between.endsWith(']',)
    ? between.slice(
      1,
      -1,
    )
    : between;
}

/**
 One `key = "value"` line of a manifest, as far as a move reads it.
 */
type ManifestAssignment = {
  /**
   The key the line assigns, as `path` or `edition`.
   */
  readonly key: string;
  /**
   The quoted value the line gives, without its quotes.
   */
  readonly value: string;
};

/**
 The sentinel of a manifest line that assigns no quoted value.
 */
const NOT_AN_ASSIGNMENT: unique symbol = Symbol('a manifest line assigns no quoted value');

/**
 The values one table gives a key, in the order the table writes them, each without its quotes.

 @param table - the table whose lines are read

 @param key - the key to read, as `path` or `edition`

 @returns each value the table assigns that key

 @example
 ```ts
 valuesOfKey({ table: { name: 'lib', lines: ['path = "src/lib.rs"'] }, key: 'path' }); // ['src/lib.rs']
 ```
 */
function valuesOfKey({
  table,
  key,
}: {
  readonly table: ManifestTable;
  readonly key: string;
}): readonly string[] {
  return table.lines
    .flatMap(function valueOf(line): readonly string[] {
    /**
     What this line assigns, or the sentinel of a line that assigns nothing.
     */
      const assigned = assignmentOf({ line, },);
      return (assigned === NOT_AN_ASSIGNMENT) || (assigned.key !== key) ? [] : [assigned.value,];
    },);
}

/**
 The key and the quoted value one manifest line assigns.

 A value this reading cannot tell from the rest of the line is refused rather than guessed: the quote that opens it is the
 first one after the `=`, and the quote that closes it is the line's last one.

 @param line - one line of a table

 @returns the key and its value, or {@link NOT_AN_ASSIGNMENT} for a line that assigns no quoted value

 @example
 ```ts
 assignmentOf({ line: 'path = "src/main.rs"' }); // { key: 'path', value: 'src/main.rs' }
 assignmentOf({ line: 'lto = true' }); // NOT_AN_ASSIGNMENT
 ```
 */
function assignmentOf({ line }: { readonly line: string; }): ManifestAssignment | typeof NOT_AN_ASSIGNMENT {
  /**
   The line without the indentation the file may write before it.
   */
  const trimmed: string = line.trim();
  /**
   Where the line's value begins.
   */
  const quote: number = trimmed.indexOf('"',);
  /**
   Where the line's `=` stands.
   */
  const equals: number = trimmed.indexOf('=',);
  if ((equals === (-1)) || (quote === (-1))
    || (quote < equals)
    || (!trimmed.endsWith('"',))) return NOT_AN_ASSIGNMENT;
  /**
   The key the line assigns.
   */
  const key: string = trimmed.slice(
    0,
    equals,
  )
    .trim();
  /**
   The value the line gives, which stands between the two quotes.
   */
  const value: string = trimmed.slice(
    quote + 1,
    -1,
  );
  if ((key === '') || (value === '')) return NOT_AN_ASSIGNMENT;
  return {
    key,
    value,
  };
}
