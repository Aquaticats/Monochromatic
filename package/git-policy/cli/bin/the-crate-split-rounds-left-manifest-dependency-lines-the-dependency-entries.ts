/**
 The walked lines, dependency entries and container reads of a manifest dependency line.
 */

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
export function entriesWalked({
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
export function packageOf({ entry, }: {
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
