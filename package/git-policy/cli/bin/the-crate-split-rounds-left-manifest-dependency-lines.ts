/**
 What the dependency lines of a manifest are, which is the question round 13 asks of the program's manifest and rounds 10
 and 11 ask of it beside their own reading.

 One definition of a dependency line, so a round that reads a library's lift and the round that reads the program's
 leftovers can never disagree about what a line is. A crate is named by one of the shapes listed here, in a table of
 dependencies with a header of its own, and only these are read; the shapes left out by design follow the list:

 - a key in one of the dependency tables: `[dependencies]`, `[dev-dependencies]` and `[build-dependencies]` at the top
   level of the manifest, and the same three under each target, as `[target.'cfg(unix)'.dev-dependencies]`;
   `sysinfo = "0.30"`, `serde_json = { workspace = true }`, and a key written without spaces around its `=`;
 - a table of the crate's own under one of those six, whose keys stand on the lines after it: `[dependencies.sysinfo]`
   with `version = "0.30"` below, and the same under a target, as `[target.'cfg(unix)'.build-dependencies.sysinfo]`;
 - a dotted key inside one of those six: `sysinfo.workspace = true` and `sysinfo.version = "0.30"`;
 - a quoted key: `"sysinfo" = "0.30"` and `'sysinfo' = "0.30"`.

 A crate is one entry per table however many of those lines write it, so a table of the crate's own and a deeper table
 below it (`[dependencies.sysinfo.features]`) name it once.

 Six things are left out by design, and each for a reason a reader can check:

 - a table that is no dependency of this package, `[workspace.dependencies]` and a `[package.metadata]` table among them,
   names no dependency of the program: a workspace's shared version is not a crate the program builds against, and a
   manifest that holds one is no manifest that needs the crate.
 - the key is the crate a file of the crate writes, never the package a key renames: `sys = { package = "sysinfo" }` is
   `sys`, because a Rust file writes `sys::`, and a manifest that named `sysinfo` there would hold a line no file needs.
 - a comment names nothing, whether it spells a whole line or stands after a line's value.
 - a dependency table reached by a key path with no header of its own is left out of scope, because no manifest of this
   repository writes one and no run has met one: `dependencies.sysinfo = "0.30"` or
   `dependencies = { sysinfo = "0.30" }`, at the top level or under `[target.<target>]`.
 - a double-quoted target whose name holds an escaped quote and a dot is left out of scope, because no manifest of this
   repository writes one and no run has met one.
 - a `[patch]` or `[replace]` entry is left out, because it names no dependency of the program that step 11 reads: the
   plan's step 11 has the manifest lose "the dependencies the libraries took", and a patch or a replacement says where a
   crate comes from rather than that the program depends on it.

 A line is read here in two ways, and one reader answers both: `crateOfDependencyLine` names the crate any entry of a
 dependency table is written under, and `dependencyOn` answers which of the libraries the plan lifts that crate is, which is
 the answer rounds 10 and 11 read. `dependencyOn` reads one line and no section, so a bare key written under
 `[workspace.dependencies]` is answered as a dependency line by it; `dependencyLinesIn` reads the sections, which is why it
 is the reader that knows a workspace table's keys are no dependency of the program.
 */
import {
  isNameCharacter,
  linesOf,
} from './the-crate-split-rounds-left-lines.ts';
import { PACKAGE_NAME_PREFIX, } from './the-crate-split-rounds-left-reading.ts';

//region The names a manifest writes a table and a key with

/**
 The characters that open and close a quoted name in a table's path or a key, which `Cargo.toml` writes around a name that
 holds a character a bare name may not.
 */
const QUOTES: ReadonlySet<string> = new Set([
  '"',
  '\'',
]);

/**
 The separator between the names of a table's path and between the fields of a dotted key.
 */
const SEGMENT_SEPARATOR = '.';

/**
 Whether the character at one place in a line may stand in a crate's name.

 A crate's name is a Rust identifier with hyphens in it (`monochromatic-safe-file-saving`), which is why `isNameCharacter`
 alone drops every line of this repository's own packages.

 @param line - the line to read a character of

 @param index - the character's place in the line

 @returns true when a crate's name may hold that character

 @example
 ```ts
 const part = isKeyCharacter({ line: 'monochromatic-safe-file-saving = "=0.1.0"', index: 13 });
 ```
 */
function isKeyCharacter({
  line,
  index,
}: {
  readonly line: string;
  readonly index: number;
},): boolean {
  return (line.at(index,) === '-') || isNameCharacter({
    line,
    index,
  },);
}

/**
 Where the name at the start of a line ends: the first character that may not stand in a crate's name.

 @param line - the line to read, with its indentation already taken off

 @returns how many characters of the line the name holds

 @example
 ```ts
 const length = nameLengthOf({ line: 'monochromatic-safe-file-saving = "=0.1.0"' });
 ```
 */
function nameLengthOf({ line, }: {
  readonly line: string;
},): number {
  /**
   Where the name ends so far.
   */
  let end = 0;
  while ((end < line.length) && isKeyCharacter({
    line,
    index: end,
  },))
    end += 1;
  return end;
}

/**
 The names one path is written with, split where a `.` stands outside a quoted name.

 `target.'cfg(unix)'.dependencies` is the three names `target`, `'cfg(unix)'` and `dependencies`, and a name that holds a
 `.` inside its quotes stays one name.

 @param name - the path a table header or a key writes

 @returns its names, in the order the text writes them, each still quoted where it was quoted

 @example
 ```ts
 const names = namesOfPath({ name: "target.'cfg(unix)'.dependencies" });
 ```
 */
function namesOfPath({ name, }: {
  readonly name: string;
},): readonly string[] {
  /**
   The names found so far.
   */
  const names: string[] = [];
  /**
   Where the name being read begins.
   */
  let start = 0;
  /**
   The quote the walk is inside, and the empty text outside one.
   */
  let quote = '';
  for (let index = 0; index < name.length; index += 1) {
    /**
     The character at this place in the path.
     */
    const at = name.charAt(index,);
    if (quote !== '') {
      if (at === quote)
        quote = '';
      continue;
    }
    if (QUOTES.has(at,)) {
      quote = at;
      continue;
    }
    if (at !== SEGMENT_SEPARATOR)
      continue;
    names.push(name.slice(
      start,
      index,
    ),);
    start = index + 1;
  }
  names.push(name.slice(start,),);
  return names;
}

/**
 Whether one name of a path is written with quotes around it.

 @param name - the name to ask about, as the text writes it

 @returns true when a quote opens and the same quote closes it

 @example
 ```ts
 const quoted = isQuoted({ name: "'cfg(unix)'" });
 ```
 */
function isQuoted({ name, }: {
  readonly name: string;
},): boolean {
  /**
   The name without the spaces around it.
   */
  const trimmed = name.trim();
  /**
   The quote it opens with, and the one it closes with.
   */
  const first = trimmed.charAt(0,);
  return (trimmed.length >= 2) && QUOTES.has(first,)
    && (trimmed.at(-1,) === first);
}

/**
 The name one quoted path name or key is written with, with its quotes taken off.

 @param name - the name to read, as the text writes it

 @returns the name without its quotes, and the name itself when it is not quoted

 @example
 ```ts
 const crate = unquoted({ name: '"sysinfo"' });
 ```
 */
function unquoted({ name, }: {
  readonly name: string;
},): string {
  /**
   The name without the spaces around it.
   */
  const trimmed = name.trim();
  return isQuoted({ name: trimmed, },) ? trimmed.slice(
    1,
    -1,
  ) : trimmed;
}

//endregion The names a manifest writes a table and a key with

//region The table a line of a manifest belongs to

/**
 What the last section header of a manifest opened: one of the four tables a dependency stands in, a crate's own table
 under one of them, or no dependency table at all.
 */
type DependencyTable =
  | { readonly kind: 'none' }
    | {
    /**
     The table's own path, which a crate's own table and a deeper table below it share: `dependencies`, or
     `target.cfg(unix).dependencies`.
     */
      readonly kind: 'table';
      readonly path: string
    }
    | {
      readonly kind: 'crate';
      readonly path: string;
    /**
     The crate whose own table the header opens.
     */
      readonly crate: string
    };

/**
 How many names a target's dependency table is written with: `target`, the target's own name, and the table's name.
 */
const NAMES_IN_A_TARGET_TABLE = 3;

/**
 The three names a crate's dependency table is written under, at the top level of the manifest and under each target:
 `dependencies`, `dev-dependencies` and `build-dependencies`.
 */
const DEPENDENCY_TABLE_NAMES: ReadonlySet<string> = new Set([
  'dependencies',
  'dev-dependencies',
  'build-dependencies',
],);

/**
 Whether one name of a table's path names a dependency table.

 @param name - one name of the path, with its quotes taken off

 @returns true when a crate's dependencies are written in a table of that name

 @example
 ```ts
 const holds = isDependencyTableName({ name: 'dev-dependencies' });
 ```
 */
function isDependencyTableName({ name, }: {
  readonly name: string;
},): boolean {
  return DEPENDENCY_TABLE_NAMES.has(name,);
}

/**
 The table one section header opens, when it opens one of the dependency tables or a crate's own table under one.

 A crate's dependencies stand in `[dependencies]`, `[dev-dependencies]` and `[build-dependencies]`, at the top level of
 its manifest and under each target (`[target.<target>.dev-dependencies]` among them), and a header that extends one of
 those by one or more names is the own table of the crate the first of those names is: `[dependencies.sysinfo]` and
 `[dependencies.sysinfo.features]` both name `sysinfo`, and so do `[target.'cfg(unix)'.dev-dependencies.sysinfo]` and its
 deeper tables. A header of another shape is no dependency table, which is how `[workspace.dependencies]`,
 `[package.metadata.a_reader.dependencies.sysinfo]` and `[lints.clippy]` name nothing.

 @param name - the section's own name, from `sectionOf`

 @returns the table, and the crate whose own table it is when the header names one

 @example
 ```ts
 const table = dependencyTableOf({ name: "target.'cfg(unix)'.dependencies.sysinfo" });
 ```
 */
function dependencyTableOf({ name, }: {
  readonly name: string;
},): { readonly table?: DependencyTable } {
  /**
   The names the header is written with.
   */
  const names = namesOfPath({ name, },)
    .map(function unquotedName(one) {
      return unquoted({ name: one, },);
    },);
  /**
   The first name, which says whether this header opens a dependency table at all.
   */
  const first = names.at(0,)
    ?? '';
  /**
   Whether the header is long enough to be a target's table, which is written with three names.
   */
  const longEnoughForATarget = names.length >= NAMES_IN_A_TARGET_TABLE;
  /**
   Whether the header opens a table under a target, whose third name is one of the three a crate's dependencies stand in.
   */
  const underATarget = (first === 'target') && longEnoughForATarget
    && isDependencyTableName({ name: names.at(2,)
      ?? '', },);
  /**
   Whether the header opens one of the three tables a crate writes directly under its own.
   */
  const ofTheCratesOwn = isDependencyTableName({ name: first, },);
  if ((!underATarget) && (!ofTheCratesOwn))
    return {};
  /**
   How many names the table's own path holds: three for a target's, one for the other three.
   */
  const tableNames = underATarget ? NAMES_IN_A_TARGET_TABLE : 1;
  /**
   The table's own path, which a crate's own table and a deeper table below it share.
   */
  const path = names.slice(
    0,
    tableNames,
  )
    .join(SEGMENT_SEPARATOR,);
  if (names.length === tableNames)
    return { table: {
      kind: 'table',
      path,
    }, };
  /**
   The crate whose own table this header opens.
   */
  const crate = names.at(tableNames,)
    ?? '';
  return crate === '' ? {} : {
    table: {
      kind: 'crate',
      path,
      crate,
    },
  };
}

//endregion The table a line of a manifest belongs to

//region One dependency line

/**
 The crate name one line of a manifest is written under: the first name of the key before its `=`, with the spaces and
 tabs around it taken off and its quotes removed.

 The key is read whether it is bare, dotted (`sysinfo.workspace`), or quoted (`"sysinfo"`), which is every way an entry of a
 dependency table writes a crate.

 @param line - the line to read

 @returns the crate the line is written under, and nothing when the line is no table entry

 @example
 ```ts
 const read = crateOfDependencyLine({ line: 'sysinfo.workspace = true' });
 ```
 */
export function crateOfDependencyLine({ line, }: {
  readonly line: string;
},): { readonly crate?: string } {
  /**
   The line without its leading indentation.
   */
  const trimmed = line.trim();
  if ((trimmed === '') || trimmed.startsWith('#',))
    return {};
  /**
   Where the key ends: the first `=` outside a quoted name.
   */
  const ends = (function keyEnd(): number {
    /**
     The quote the walk is inside, and the empty text outside one.
     */
    let quote = '';
    for (let index = 0; index < trimmed.length; index += 1) {
      /**
       The character at this place in the line.
       */
      const at = trimmed.charAt(index,);
      if (quote !== '') {
        if (at === quote)
          quote = '';
        continue;
      }
      if (QUOTES.has(at,)) {
        quote = at;
        continue;
      }
      if (at === '=')
        return index;
    }
    return (-1);
  })();
  if (ends < 1)
    return {};
  /**
   The key, which is the text before the `=`.
   */
  const key = trimmed.slice(
    0,
    ends,
  )
    .trim();
  /**
   The key's first name, which is the crate.
   */
  const first = namesOfPath({ name: key, },)
    .at(0,)
    ?? '';
  /**
   The crate, with its quotes taken off.
   */
  const crate = unquoted({ name: first, },);
  if (crate === '')
    return {};
  /**
   Whether the name was written with quotes, which is what lets it hold a character a bare name may not.
   */
  const bare = !isQuoted({ name: first, },);
  if (bare && (nameLengthOf({ line: crate, },) !== crate.length))
    return {};
  return { crate, };
}

/**
 The crate whose own table one section header opens, and nothing when the header opens a table of entries or no
 dependency table.

 @param name - the section's own name, from `sectionOf`

 @returns the crate the header names, and nothing when it names none

 @example
 ```ts
 const crate = crateOwnedByHeaderOf({ name: 'dependencies.monochromatic-safe-file-saving' });
 ```
 */
function crateOwnedByHeaderOf({ name, }: {
  readonly name: string;
},): { readonly crate?: string } {
  /**
   The table this header opens, when it opens one.
   */
  const { table, } = dependencyTableOf({ name, },);
  return table?.kind === 'crate' ? { crate: table.crate, } : {};
}

/**
 Whether one line of a manifest is a section header, and the section's own name when it is.

 @param line - the line to read

 @returns the name between the brackets, and nothing when the line is no header

 @example
 ```ts
 const named = sectionOf({ line: "[target.'cfg(unix)'.dependencies]" });
 ```
 */
function sectionOf({ line, }: {
  readonly line: string;
},): { readonly name?: string } {
  /**
   The line without its leading indentation.
   */
  const trimmed = line.trim();
  if (!trimmed.startsWith('[',))
    return {};
  /**
   Where the section's name ends: the first bracket after the one the header opens with, so `[[bin]]` is read as the name
   `[bin`, which names no table a reading of dependencies takes.
   */
  const close = trimmed.indexOf(
    ']',
    1,
  );
  if (close === (-1))
    return {};
  return { name: trimmed.slice(
    1,
    close,
  ), };
}

/**
 Whether one line of a manifest names one of the libraries the plan lifts as a dependency, which is the question round 13
 asks of the program's manifest and rounds 10 and 11 ask of it beside their own reading.

 The line is either a table entry, read by `crateOfDependencyLine`, or the header of a crate's own table, read by
 `dependencyTableOf`, so a library's line is answered whichever of the shapes it is written in. The library it names is the
 one whose package name is that crate's.

 @param line - the line to read

 @param libraries - the library job names the plan gives

 @returns the library the line depends on, which is absent when it depends on none of them

 @example
 ```ts
 const depended = dependencyOn({ line: 'monochromatic-safe-file-saving = "=0.1.0"', libraries: ['safe-file-saving'] });
 ```
 */
export function dependencyOn({
  line,
  libraries,
}: {
  readonly line: string;
  readonly libraries: readonly string[];
},): { readonly library?: string } {
  /**
   The section this line opens, when it opens one.
   */
  const { name, } = sectionOf({ line, },);
  /**
   The crate this line names: the crate whose own table a header opens, and the crate an entry is written under.
   */
  const crate = name === undefined
    ? crateOfDependencyLine({ line, },)
      .crate
    : crateOwnedByHeaderOf({ name, },)
      .crate;
  if (crate === undefined)
    return {};
  /**
   The library whose package name that crate is, which one line names at most: no two libraries share a name.
   */
  const library = libraries.find(function named(one) {
    return `${PACKAGE_NAME_PREFIX}${one}` === crate;
  },);
  return library === undefined ? {} : { library, };
}

/**
 One crate one dependency table of a manifest names, and the line that named it.
 */
type DependencyEntry = {
  /**
   The line's own text, with its leading indentation taken off: an entry's, or the header of a crate's own table.
   */
  readonly line: string;
  /**
   The crate the line names.
   */
  readonly crate: string;
};

/**
 Every crate the manifest's dependency tables name, one entry per crate per table, in the order the file writes them.

 The tables are `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]` and `[target.<target>.dependencies]`, and a
 crate's own table under any of them. The section is read because a key of another section is no dependency: `[package]`
 writes `name = "..."`, `[lints.rust]` writes a level, and `[workspace.dependencies]` shares a version with every package of
 the workspace, so a reading that took every `name = value` line of the file would call the package's own name a crate the
 program depends on.

 @param text - the manifest's whole text

 @returns each entry's own line and the crate it names, in the order the file writes them

 @example
 ```ts
 const lines = dependencyLinesIn({ text: '[dependencies]\nsysinfo.workspace = true\n' });
 ```
 */
export function dependencyLinesIn({ text, }: {
  readonly text: string;
},): readonly DependencyEntry[] {
  /**
   The entries found so far.
   */
  const entries: DependencyEntry[] = [];
  /**
   The table and crate each entry was found under, so a crate is one entry per table however many of its lines write it.
   */
  const seen = new Set<string>();
  /**
   The table the lines being read belong to, which is no dependency table until a header opens one.
   */
  const held: { table: DependencyTable } = { table: { kind: 'none', }, };
  /**
   Record one crate the table being read names, once for that table.

   @param crate - the crate the line names

   @param line - the line's own text
   */
  function record({
    crate,
    line,
  }: {
    readonly crate: string;
    readonly line: string;
  },): void {
    /**
     The table this entry belongs to.
     */
    const path = held.table
      .kind
      === 'none' ? '' : held.table
        .path;
    /**
     This crate under this table, which one entry is kept for.
     */
    const key = `${path}\u0000${crate}`;
    if (seen.has(key,))
      return;
    seen.add(key,);
    entries.push({
      line,
      crate,
    },);
  }
  for (const line of linesOf({ text, },)) {
    /**
     The section this line opens, when it opens one.
     */
    const { name, } = sectionOf({ line, },);
    if (name !== undefined) {
      held.table = dependencyTableOf({ name, },)
        .table
        ?? { kind: 'none', };
      /**
       The crate whose own table this header opens, which the header itself names.
       */
      const {table} = held;
      if (table.kind === 'crate')
        record({
          crate: table.crate,
          line: line.trim(),
        },);
      continue;
    }
    /**
     The table being read, and nothing when the last header opened no dependency table or a crate's own.
     */
    const {table} = held;
    if (table.kind !== 'table')
      continue;
    /**
     The crate this line is written under, when it is an entry rather than a comment or a blank line.
     */
    const { crate, } = crateOfDependencyLine({ line, },);
    if (crate === undefined)
      continue;
    record({
      crate,
      line: line.trim(),
    },);
  }
  return entries;
}

//endregion One dependency line
