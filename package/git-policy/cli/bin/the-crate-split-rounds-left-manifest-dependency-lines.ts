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

 Every entry answers two names of the crate it writes, and a round reads the one its own question is about:

 - the key, which is the crate a file of the crate writes: `sys = { package = "sysinfo" }` is `sys`, because a Rust file
   writes `sys::`, and a manifest that answered `sysinfo` there would name a crate no file needs.
 - the package, which is the crate the manifest depends on: that same entry's package is `sysinfo`, because that is the
   crate cargo resolves and builds. The package is the entry's own `package` key when it writes one, and its key
   otherwise. Round 5 reads this name, because no spelling of a crate a file writes can hide a dependency the manifest
   holds.

 An entry written `workspace = true` takes its package from the entry of the same key in the manifest's own
 `[workspace.dependencies]` table, which every crate of this repository is its own workspace root for:
 `program = { workspace = true }` with `program = { package = "monochromatic-git-policy-cli" }` in that table depends on
 `monochromatic-git-policy-cli`, and a reading of the one line alone would answer only `program`.

 Five things are left out by design, and each for a reason a reader can check:

 - a table that is no dependency of this package, `[package.metadata]` among them, names no dependency of the program: a
   manifest that holds one is no manifest that needs the crate. The keys of `[workspace.dependencies]` are no dependency
   of the package for the same reason, which is why `dependencyLinesIn` walks that table only to answer the package of an
   entry written `workspace = true`.
 - a comment names nothing, whether it spells a whole line or stands after a line's value.
 - a dependency table reached by a key path with no header of its own is left out of scope, because no manifest of this
   repository writes one and no run has met one: `dependencies.sysinfo = "0.30"` or
   `dependencies = { sysinfo = "0.30" }`, at the top level or under `[target.<target>]`.
 - a double-quoted target whose name holds an escaped quote and a dot is left out of scope, because no manifest of this
   repository writes one and no run has met one.
 - a `[patch]` or `[replace]` entry is left out, because it names no dependency of the program that step 11 reads: the
   plan's step 11 has the manifest lose "the dependencies the libraries took", and a patch or a replacement says where a
   crate comes from rather than that the program depends on it.

 The three readings this file stands on are the names and the fields a manifest writes
 (`the-crate-split-rounds-left-manifest-names.ts`), the tables a header opens
 (`the-crate-split-rounds-left-manifest-tables.ts`), and the lines themselves, which are here. They are three files because
 one file of this package stays under its code-line budget, and they are one reading of a manifest: no other file of this
 package reads a manifest's dependency tables.

 A line is read here in two ways, and one reader answers both: `crateOfDependencyLine` names the crate any entry of a
 dependency table is written under, and `dependencyOn` answers which of the libraries the plan lifts that crate is, which is
 the answer rounds 10 and 11 read. `dependencyOn` reads one line and no section, so a bare key written under
 `[workspace.dependencies]` is answered as a dependency line by it; `dependencyLinesIn` reads the sections, which is why it
 is the reader that knows a workspace table's keys are no dependency of the program.
 */
import { linesOf, } from './the-crate-split-rounds-left-lines.ts';
import {
  fieldsOfValue,
  isQuoted,
  type ManifestField,
  nameLengthOf,
  namesOfPath,
  unquoted,
} from './the-crate-split-rounds-left-manifest-names.ts';
import {
  type DependencyTable,
  dependencyTableOf,
  sectionOf,
} from './the-crate-split-rounds-left-manifest-tables.ts';
import { PACKAGE_NAME_PREFIX, } from './the-crate-split-rounds-left-reading.ts';


//region One line of a manifest

/**
 What one entry line of a manifest writes: the name its key begins with, the field below that name when the key is
 dotted, and the value as the line writes it.

 `sysinfo = { workspace = true }` writes the key `sysinfo` and the value that holds the field, `sysinfo.workspace = true`
 writes the key `sysinfo` and the field `workspace`, and inside a crate's own table `package = "other"` writes the field
 `package`.

 A key that is no bare or quoted name, and a line that writes no `=`, are no entry of any table.
 */
type WrittenLine = {
  /**
   The first name of the line's key, with its quotes taken off.
   */
  readonly key: string;
  /**
   The second name of a dotted key, with its quotes taken off, and nothing for a key of one name.
   */
  readonly field?: string;
  /**
   The value the line writes, with the spaces around it taken off.
   */
  readonly value: string;
};

/**
 The entry line one line of a manifest writes, and nothing when the line is a comment, a blank line or no entry.

 @param line - the line to read

 @returns the line's key, its dotted field when it writes one, and its value

 @example
 ```ts
 const written = entryLineOf({ line: 'sysinfo.workspace = true' });
 ```
 */
function entryLineOf({ line, }: {
  readonly line: string;
},): { readonly written?: WrittenLine } {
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
      if ((at === '"') || (at === '\'')) {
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
   The names of the key, which is the text before the `=`.
   */
  const names = namesOfPath({ name: trimmed.slice(
    0,
    ends,
  )
    .trim(), },);
  /**
   The first name of the key, with its quotes taken off.
   */
  const key = unquoted({ name: names.at(0,)
    ?? '', },);
  if (key === '')
    return {};
  /**
   Whether the first name was written with quotes, which is what lets it hold a character a bare name may not.
   */
  const bare = !isQuoted({ name: names.at(0,)
    ?? '', },);
  if (bare && (nameLengthOf({ line: key, },) !== key.length))
    return {};
  /**
   The second name of a dotted key, when the key is written with one.
   */
  const field = names.length > 1
    ? unquoted({ name: names.at(1,)
      ?? '', },)
    : undefined;
  return {
    written: {
      key,
      ...(field === undefined ? {} : { field, }),
      value: trimmed.slice(ends + 1,)
        .trim(),
    },
  };
}

/**
 The fields one entry line writes of the crate it names.

 A dotted key's second name is the field and its value the field's text, and a key of one name hands its value to the
 reading of an inline table, which is where `{ package = "…", workspace = true }` stands.

 @param written - the line, from `entryLineOf`

 @param ownTable - whether the line stands in a crate's own table, where every key is a field of that crate

 @returns each field the line writes

 @example
 ```ts
 const fields = fieldsOfLine({ written: { key: 'sysinfo', value: '{ workspace = true }' }, ownTable: false });
 ```
 */
function fieldsOfLine({
  written,
  ownTable,
}: {
  readonly written: WrittenLine;
  readonly ownTable: boolean;
},): readonly ManifestField[] {
  if (ownTable)
    return [{
      field: written.key,
      text: written.value,
    },];
  if (written.field !== undefined)
    return [{
      field: written.field,
      text: written.value,
    },];
  return fieldsOfValue({ value: written.value, },);
}

/**
 Whether a value opens an inline table that it does not close on its own line, which is how a manifest spreads one entry
 over several lines.
 The fields of such an entry stand on the lines below its key, where this reading takes each for an entry of its own.
 So the package the entry depends on cannot be read from the entry's line. A brace inside a quoted text or after a `#`
 is no brace of the table.

 @param value - the value an entry line writes after its `=`

 @returns true when the value begins an inline table and the line ends before the table does

 @example
 ```ts
 const spans = opensATableItDoesNotClose({ value: '{' });
 ```
 */
function opensATableItDoesNotClose({ value, }: {
  readonly value: string;
},): boolean {
  if (!value.startsWith('{',))
    return false;
  /**
   How many inline tables the value has opened and not closed where it ends, or where a `#` outside a quoted text ends
   what it writes.
   */
  const stillOpen = (function tablesOpenAtTheEnd(): number {
    /**
     The quote the walk is inside, and the empty text outside one.
     */
    let quote = '';
    /**
     How many inline tables the walk has seen open and not yet close.
     */
    let open = 0;
    for (let index = 0; index < value.length; index += 1) {
      /**
       The character at this place in the value.
       */
      const at = value.charAt(index,);
      if (quote !== '') {
        if (at === quote)
          quote = '';
        continue;
      }
      if ((at === '"') || (at === '\'')) {
        quote = at;
        continue;
      }
      if (at === '#')
        break;
      if (at === '{')
        open += 1;
      if (at === '}')
        open -= 1;
    }
    return open;
  })();
  return stillOpen > 0;
}

//endregion One line of a manifest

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
   The entry line this line writes, when it writes one.
   */
  const { written, } = entryLineOf({ line, },);
  return written === undefined ? {} : { crate: written.key, };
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
 One line of a dependency table, as the walk of a manifest finds it: the table it stands in, the crate whose entry it is,
 the first line that wrote that entry, and the fields every line of it writes.

 A table of a crate's own writes its fields on the lines after the header, so the walk hands the header as the line and
 each line below it as a field of that crate.
 */
type WalkedLine = {
  readonly table: string;
  readonly crate: string;
  readonly line: string;
  readonly fields: readonly ManifestField[];
  /**
   Whether the entry's own line opens an inline table it does not close, so that its fields stand on lines this walk
   reads as other entries.
   */
  readonly spansLines: boolean;
};

/**
 Every entry of every dependency table a manifest writes, or of the manifest's own table of shared versions, handed to one
 visitor in the order the file writes them.

 The walk is one reading of the sections and the lines, and the two tables are read by it in turns: a header opens a
 dependency table, a crate's own table under one, or the shared table, and every line below a header belongs to what that
 header opened until the next one. A crate's own table is visited once, by its header, and its lines are visited as that
 crate's fields.

 @param lines - the manifest's lines

 @param shared - whether to walk the shared table or the package's own dependency tables

 @param visit - what to do with each entry the walk finds

 @example
 ```ts
 entriesWalked({ lines: ['[dependencies]', 'sysinfo.workspace = true'], shared: false, visit: record });
 ```
 */
function entriesWalked({
  lines,
  shared,
  visit,
}: {
  readonly lines: readonly string[];
  readonly shared: boolean;
  readonly visit: (entry: WalkedLine) => void;
},): void {
  /**
   The table the lines being read belong to, which is no dependency table until a header opens one.
   */
  const opened: { table: DependencyTable } = { table: { kind: 'none', }, };
  for (const line of lines) {
    /**
     The section this line opens, when it opens one.
     */
    const { name, } = sectionOf({ line, },);
    if (name !== undefined) {
      opened.table = dependencyTableOf({ name, },)
        .table
        ?? { kind: 'none', };
      /**
       The table this header opened, which the header itself visits when it opens a crate's own table.
       */
      const { table, } = opened;
      if ((table.kind === 'crate') && (table.shared === shared)) {
        visit({
          table: table.path,
          crate: table.crate,
          line: line.trim(),
          fields: [],
          spansLines: false,
        },);
      }
      continue;
    }
    /**
     The table being read, and nothing when the last header opened no dependency table or a crate's own.
     */
    const { table, } = opened;
    if (table.kind === 'none')
      continue;
    if (table.shared !== shared)
      continue;
    /**
     The entry this line writes, when it writes one.
     */
    const { written, } = entryLineOf({ line, },);
    if (written === undefined)
      continue;
    if (table.kind === 'table') {
      visit({
        table: table.path,
        crate: written.key,
        line: line.trim(),
        fields: fieldsOfLine({
          written,
          ownTable: false,
        },),
        spansLines: (written.field === undefined)
          && opensATableItDoesNotClose({ value: written.value, },),
      },);
      continue;
    }
    visit({
      table: table.path,
      crate: table.crate,
      line: line.trim(),
      fields: fieldsOfLine({
        written,
        ownTable: true,
      },),
      spansLines: false,
    },);
  }
}

/**
 The package one entry of the shared table names: its own `package` key when it writes one, and its key otherwise.

 @param entry - one entry of the shared table

 @returns the package the entry depends on

 @example
 ```ts
 const packageName = packageOf({ entry: { table: 'workspace.dependencies', crate: 'program', line: '...', fields } });
 ```
 */
function packageOf({ entry, }: {
  readonly entry: WalkedLine;
},): string {
  /**
   The field that renames the crate, when the entry writes one.
   */
  const renaming = entry.fields
    .find(function names(field) {
      return field.field === 'package';
    },);
  return renaming === undefined ? entry.crate : unquoted({ name: renaming.text, },);
}

/**
 One entry of the package's own dependency tables, as the walk collects it before its package is answered.
 */
type CollectedEntry = {
  readonly line: string;
  readonly table: string;
  readonly crate: string;
  /**
   The `package` key the entry writes, absent when it renames nothing.
   */
  readonly package?: string;
  /**
   Whether the entry hands its version and its path to the shared table.
   */
  readonly workspace: boolean;
  /**
   Whether a line of the entry opens an inline table it does not close on that line.
   */
  readonly spansLines: boolean;
};

/**
 One dependency entry of a manifest: the line that wrote it, the table it stands in, the crate it is written under, and
 the package the manifest depends on.

 `table` is the table's own path as the manifest writes it, so a line about an entry names the table a reader can search
 the file for: `dependencies`, `dev-dependencies`, `build-dependencies`, or `target.'cfg(unix)'.dependencies` among them.
 */
export type DependencyEntry = {
  readonly line: string;
  readonly table: string;
  readonly crate: string;
  readonly package: string;
  /**
   Present when the entry, or the shared entry a `workspace = true` key points at, opens an inline table it does not
   close on its own line: the package this reading answers for it is then the entry's key, and may not be the package
   the manifest depends on.
   */
  readonly spansLines?: true;
};

/**
 One entry, with the fields one more line of it writes folded in.

 The first `package` key the entry writes is kept, and any line of it that says `workspace = true` marks it shared.

 @param held - the entry as the lines before this one wrote it

 @param fields - the fields this line writes

 @returns the entry, with the fields folded in

 @example
 ```ts
 const folded = withFields({ held, fields: [{ field: 'package', text: '"monochromatic-safe-file-saving"' }] });
 ```
 */
function withFields({
  held,
  fields,
}: {
  readonly held: CollectedEntry;
  readonly fields: readonly ManifestField[];
},): CollectedEntry {
  /**
   The field that renames the crate, which the first `package` key of the entry already wrote when it stands.
   */
  const renaming = held.package === undefined
    ? fields
      .find(function names(field) {
        return field.field === 'package';
      },)
    : undefined;
  /**
   Whether any line of the entry hands its version and its path to the shared table.
   */
  const workspace = held.workspace
    || fields
      .some(function says(field) {
        return (field.field === 'workspace') && (unquoted({ name: field.text, },) === 'true');
      },);
  return {
    ...held,
    ...(renaming === undefined ? {} : { package: unquoted({ name: renaming.text, },) }),
    workspace,
  };
}

/**
 Every crate the manifest's dependency tables name, one entry per crate per table, in the order the file writes them.

 The tables are `[dependencies]`, `[dev-dependencies]`, `[build-dependencies]` and their `[target.<target>.…]` forms, and a
 crate's own table under any of them. The section is read because a key of another section is no dependency: `[package]`
 writes `name = "..."`, `[lints.rust]` writes a level, and `[workspace.dependencies]` shares a version with every package of
 the workspace, so a reading that took every `name = value` line of the file would call the package's own name a crate the
 program depends on.

 The shared table is walked for one answer and no entry: the package of an entry written `workspace = true` stands in the
 entry of the same key there, and the keys of that table are no dependency of this package.

 @param text - the manifest's whole text

 @returns each entry's own line, its table, the crate it is written under, and the package it depends on

 @example
 ```ts
 const lines = dependencyLinesIn({ text: '[dependencies]\nsysinfo.workspace = true\n' });
 ```
 */
export function dependencyLinesIn({ text, }: {
  readonly text: string;
},): readonly DependencyEntry[] {
  /**
   The manifest's lines, which both walks read.
   */
  const lines = linesOf({ text, },);
  /**
   The package of each key of the manifest's own shared table, which an entry written `workspace = true` takes its package
   from.
   */
  const shared = new Map<string, string>();
  /**
   The keys of the shared table whose entry opens an inline table it does not close on its line, whose package this
   reading therefore cannot read.
   */
  const sharedSpanning = new Set<string>();
  entriesWalked({
    lines,
    shared: true,
    visit(entry) {
      if (entry.spansLines)
        sharedSpanning.add(entry.crate,);
      if (!shared.has(entry.crate,))
        shared.set(
          entry.crate,
          packageOf({ entry, },),
        );
    },
  },);
  /**
   The entries of the package's own dependency tables, one per crate per table.
   */
  const found = new Map<string, CollectedEntry>();
  entriesWalked({
    lines,
    shared: false,
    visit(entry) {
      /**
       This crate under this table, which one entry is kept for.
       */
      const key = `${entry.table}\u0000${entry.crate}`;
      /**
       The entry as the lines before this one wrote it, and a new one at the first line of it.
       */
      const held = found.get(key,)
        ?? {
          line: entry.line,
          table: entry.table,
          crate: entry.crate,
          workspace: false,
          spansLines: false,
        };
      found.set(
        key,
        withFields({
          held: {
            ...held,
            spansLines: held.spansLines || entry.spansLines,
          },
          fields: entry.fields,
        },),
      );
    },
  },);
  return [...found.values(),]
    .map(function answered(one) {
      return {
        line: one.line,
        table: one.table,
        crate: one.crate,
        package: one.package
          ?? (one.workspace ? shared.get(one.crate,) ?? one.crate : one.crate),
        ...((one.spansLines || (one.workspace && sharedSpanning.has(one.crate,)))
          ? { spansLines: true as const, }
          : {}),
      };
    },);
}

//endregion One dependency line
