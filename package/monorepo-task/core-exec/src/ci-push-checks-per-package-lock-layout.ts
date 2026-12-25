/**
 `pnpm-lock.yaml` read into its sections and the entries whose change reaches packages.

 The reading is line by line over pnpm's own layout, because the push-checks quick job runs before any dependency is
 installed and so has no YAML parser. A test compares what it reads of the repository's own lock with a YAML parser's
 reading, so a change of pnpm's layout fails there.

 @module
 */

//region Constants

/**
 The indentation of an entry's own key inside a section, as `  package/a/b:`.
 */
const ENTRY_INDENT = 2;

/**
 The indentation of a list's name inside an entry, as `    devDependencies:`.
 */
const LIST_INDENT = 4;

/**
 The indentation of one dependency inside a list, as `      zod: 4.6.7`.
 */
const DEPENDENCY_INDENT = 6;

/**
 The indentation of one field of an importer's dependency, as `        version: 4.6.7`.
 */
const FIELD_INDENT = 8;

/**
 The lists of an entry whose names are dependencies that are installed for it.
 */
const DEPENDENCY_LISTS: ReadonlySet<string> = new Set([
  'dependencies',
  'devDependencies',
  'optionalDependencies',
],);

//endregion Constants

//region Reading the layout

/**
 One dependency an entry declares: its name and the value pnpm resolved it to.
 */
export type LockedDependency = {
  /**
   The dependency's name as the entry declares it.
   */
  readonly name: string;
  /**
   The resolved version, the aliased snapshot, or the link.
   */
  readonly value: string;
};

/**
 One entry of a section: the whole text of its block and the dependencies it declares.
 */
export type LockEntry = {
  /**
   Every line of the block, joined, which tells whether anything of it changed.
   */
  readonly text: string;
  /**
   The dependencies the block declares.
   */
  readonly dependencies: readonly LockedDependency[];
};

/**
 One lock file, as far as this module reads it.
 */
export type LockFile = {
  /**
   Each top-level section's own text, by name.
   */
  readonly sections: ReadonlyMap<string, string>;
  /**
   The workspace packages, by folder.
   */
  readonly importers: ReadonlyMap<string, LockEntry>;
  /**
   The registry packages' own facts, by `name@version`.
   */
  readonly packages: ReadonlyMap<string, LockEntry>;
  /**
   The resolved dependency graph, by `name@version(peers)`.
   */
  readonly snapshots: ReadonlyMap<string, LockEntry>;
};

/**
 How many spaces start one line.

 @param line - one line of the file

 @returns the count of leading spaces

 @example
 ```ts
 indentOf('    dependencies:'); // 4
 ```
 */
function indentOf(line: string,): number {
  /**
   Where the first byte that is no space stands.
   */
  let at = 0;
  while (line.charAt(at,) === ' ') at += 1;
  return at;
}

/**
 A scalar without the quotes YAML puts around a name that starts with a reserved character.

 @param text - one key or value

 @returns the text without its surrounding single quotes

 @example
 ```ts
 unquoted("'@scope/name'"); // '@scope/name'
 ```
 */
function unquoted(text: string,): string {
  if ((text.length < 2) || (!text.startsWith("'",))
    || (!text.endsWith("'",))) return text;
  return text.slice(
    1,
    -1,
  )
    .replaceAll(
    "''",
    "'",
    );
}

/**
 The key and value of one `key: value` line, where the value is empty for a key that opens a block.

 @param line - one line without its indentation

 @returns the key and the value, both unquoted

 @example
 ```ts
 keyValueOf("'@a/b': 1.0.0"); // { name: '@a/b', value: '1.0.0' }
 ```
 */
function keyValueOf(line: string,): LockedDependency {
  /**
   Where a quoted key ends, so a colon inside the quotes is no separator.
   */
  const quoteEnd = line.startsWith("'",) ? line.indexOf(
    "'",
    1,
  ) : -1;
  /**
   Where the key's own colon stands: YAML ends a key at a colon that a space or the end of the line follows, so the colon
   of `file:` inside a key separates nothing.
   */
  const spacedAt = line.indexOf(
    ': ',
    quoteEnd + 1,
  );
  /**
   The colon that ends the key, or a negative number for a line that holds none.
   */
  const colonAt = spacedAt === (-1) ? (line.endsWith(':',) ? line.length - 1 : -1) : spacedAt;
  if (colonAt === (-1)) return {
    name: unquoted(line,),
    value: '',
  };
  return {
    name: unquoted(line.slice(
      0,
      colonAt,
    ),),
    value: unquoted(line.slice(colonAt + 1,)
      .trim(),),
  };
}

/**
 The dependencies one entry's lines declare.

 @param lines - the lines of one entry, without its own key line

 @returns each dependency of each dependency list

 @example
 ```ts
 dependenciesOf(['    dependencies:', '      tslib: 2.9.1']); // [{ name: 'tslib', value: '2.9.1' }]
 ```
 */
function dependenciesOf(lines: readonly string[],): readonly LockedDependency[] {
  /**
   The dependencies read so far.
   */
  const dependencies: LockedDependency[] = [];
  /**
   Where the reading stands: whether the lines read now belong to a dependency list, and the name an importer's dependency
   opened, whose version line follows it.
   */
  const at = {
    inList: false,
    pending: '',
  };
  for (const line of lines) {
    /**
     The line's own indentation.
     */
    const indent = indentOf(line,);
    /**
     The line without it.
     */
    const body = line.slice(indent,);
    if (indent === LIST_INDENT) {
      at.inList = DEPENDENCY_LISTS.has(keyValueOf(body,)
        .name,);
      continue;
    }
    if (!at.inList) continue;
    /**
     What the line names.
     */
    const read = keyValueOf(body,);
    if (indent === DEPENDENCY_INDENT) {
      // A snapshot writes the version on the same line; an importer writes it in the block under the name.
      if (read.value === '') at.pending = read.name;
      else dependencies.push(read,);
    }
    else if ((indent === FIELD_INDENT) && (read.name === 'version')) {
      dependencies.push({
        name: at.pending,
        value: read.value,
      },);
    }
  }
  return dependencies;
}

/**
 One lock file read into its sections and the entries of the three sections this module compares.

 @param text - the whole file

 @returns the file's sections and entries

 @example
 ```ts
 lockFileOf('lockfileVersion: \'9.0\'\n');
 ```
 */
export function lockFileOf(text: string,): LockFile {
  /**
   Each top-level section's lines, by name.
   */
  const sectionLines = new Map<string, string[]>();
  /**
   Each entry's lines, by section and key.
   */
  const entryLines = new Map<string, Map<string, string[]>>();
  /**
   Where the reading stands: the section the lines read now belong to, and the lines of the entry read now, if any.
   */
  const at: {
    section: string;
    entry?: string[];
  } = { section: '', };
  for (const line of text.split('\n',)) {
    if (line === '') continue;
    /**
     The line's own indentation.
     */
    const indent = indentOf(line,);
    if (indent === 0) {
      /**
       The section this top-level line opens.
       */
      const opened = keyValueOf(line,);
      at.section = opened.name;
      delete at.entry;
      sectionLines.set(
        at.section,
        [line,],
      );
      entryLines.set(
        at.section,
        new Map<string, string[]>(),
      );
      continue;
    }
    sectionLines.get(at.section,)
      ?.push(line,);
    if (indent === ENTRY_INDENT) {
      /**
       The entry this line opens.
       */
      const opened = keyValueOf(line.slice(indent,),);
      at.entry = [line,];
      entryLines.get(at.section,)
        ?.set(
        opened.name,
        at.entry,
        );
      continue;
    }
    at.entry
      ?.push(line,);
  }
  /**
   The entries of one section, each with its dependencies.

   @param name - the section

   @returns the section's entries by key

   @example
   ```ts
   entriesOf('snapshots');
   ```
   */
  function entriesOf(name: string,): ReadonlyMap<string, LockEntry> {
    /**
     The section's entries, each read once.
     */
    const entries = new Map<string, LockEntry>();
    for (const [key, lines,] of entryLines.get(name,) ?? []) {
      entries.set(
        key,
        {
          text: lines.join('\n',),
          dependencies: dependenciesOf(lines.slice(1,),),
        },
      );
    }
    return entries;
  }
  /**
   Each section's own text, by name.
   */
  const sections = new Map<string, string>();
  for (const [name, lines,] of sectionLines) {
    sections.set(
      name,
      lines.join('\n',),
    );
  }
  return {
    sections,
    importers: entriesOf('importers',),
    packages: entriesOf('packages',),
    snapshots: entriesOf('snapshots',),
  };
}

//endregion Reading the layout
