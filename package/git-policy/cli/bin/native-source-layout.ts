/**
 The two names a source-folder move must not type: the program crate's name and the crate's own source root.

 The planning data spells every placement's crate in its own vocabulary (`doc/planning/cli-git-source-layout-groups.json`),
 and `layout-placement/the-libraries-the-split-lifts.json` names the crates that become packages of their own and the ones
 that fold into the program. The program crate is therefore the one crate name the placement data uses that neither list
 names: measured on 2026-12-08, the data uses nine crate names and the libraries file names nine, and the difference is
 the single name `cli`.

 The source root is read from the crate's own manifest: `Cargo.toml` gives the `[lib]` path and each `[[bin]]` path, and
 their one shared folder under `src/` is the root every source folder of a move stands under. Measured on 2026-12-08,
 `src/lib.rs` and `src/main.rs` share `src` itself, so the root is the empty text, and a move places each file directly
 under `src/`.

 A move that read either name from a constant would refuse a row the data places, or write a path the crate does not
 hold, as soon as the data or the manifest named something else.

 Unapproved and non-final: the owner declares completion.

 @module
 */

import {
  readFile,
} from 'node:fs/promises';
import {
  dirname,
  join,
  relative,
} from 'node:path';

import {
  PlacementDataError,
  readPlacementData,
} from './native-source-folder-placement.ts';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

export { underSourceRoot, } from './source-root-paths.ts';

/**
 What a move must know about the crate it moves, read from the data and the crate's own manifest.
 */
export type SourceLayout = {
  /**
   The program crate's name, as the placement data spells it, as in `cli`.
   */
  readonly programCrate: string;
  /**
   The source root's path under the crate's `src/`, as in `native`.
   */
  readonly sourceFolder: string;
  /**
   The crate's Rust edition, which the formatter is given, as in `2024`.
   */
  readonly edition: string;
};

/**
 What the libraries file names: the crates that become packages, and the ones that fold into the program.
 */
export type LiftedCrates = {
  /**
   The crates lifted into packages of their own, in the order of the lifts.
   */
  readonly lifted: readonly string[];
  /**
   The crates that fold into the program and become folders of it.
   */
  readonly folded: readonly string[];
};

/**
 What the data and the crate's manifest could not answer, which no retry of a later step mends.
 */
export class SourceLayoutError extends PlacementDataError {
  /**
   Names the file and the shape of it that this reading did not find.

   @param message - what is wrong with the data file or the manifest
   */
  public constructor(message: string,) {
    super(message,);
    this.name = 'SourceLayoutError';
  }
}

/**
 The libraries file's name for the crates lifted into packages of their own.
 */
const LIFTED_LIST = 'lifted, in the order of the lifts';

/**
 The libraries file's name for the crates that fold into the program.
 */
const FOLDED_LIST = 'folded into the program';

/**
 The crates the libraries file names, read from its two lists.

 @param path - the file, which is `layout-placement/the-libraries-the-split-lifts.json`

 @returns the lifted crates and the folded ones

 @throws SourceLayoutError when the file cannot be read or lacks a list this reading needs

 @example
 ```ts
 const crates = await readLiftedCrates({ path: 'layout-placement/the-libraries-the-split-lifts.json' });
 ```
 */
export async function readLiftedCrates({ path, }: {
  readonly path: string;
},): Promise<LiftedCrates> {
  /**
   The file's text, read through the one refusal this module writes for a file it cannot open.
   */
  const text: string = await textOf({ path, },);
  /**
   What the text parses to, before any field of it is trusted.
   */
  const parsed: unknown = JSON.parse(text,);
  if (!isAJsonObject(parsed,)) {
    throw new SourceLayoutError(`the libraries file '${path}' holds no JSON object, so its two lists cannot be read`,);
  }
  return {
    lifted: namesOf({
      value: parsed[LIFTED_LIST],
      path,
      list: LIFTED_LIST,
    },),
    folded: namesOf({
      value: parsed[FOLDED_LIST],
      path,
      list: FOLDED_LIST,
    },),
  };
}

/**
 One file's whole text.

 @param path - the file to read

 @returns what the file holds

 @throws SourceLayoutError when the file cannot be read

 @example
 ```ts
 await textOf({ path: 'layout-placement/the-libraries-the-split-lifts.json' });
 ```
 */
async function textOf({ path }: { readonly path: string }): Promise<string> {
  try {
    return await readFile(
      path,
      'utf8',
    );
  }
  catch (error) {
    throw new SourceLayoutError(`the libraries file '${path}' could not be read: ${caughtValueText(error,)}`,);
  }
}

/**
 Tells whether a value `JSON.parse` produced is an object whose named fields can be read.

 @param value - a value `JSON.parse` produced

 @returns true when the value is a JSON object

 @example
 ```ts
 isAJsonObject(JSON.parse('{}')); // true
 ```
 */
function isAJsonObject(value: unknown,): value is Readonly<Record<string, unknown>> {
  return ((typeof value) === 'object') && (value !== null)
    && (!Array.isArray(value,));
}

/**
 One list of crate names, read from the libraries file.

 @param value - the value the libraries file holds under that list's name

 @param path - the file it came from, for the refusal

 @param list - the list's own name, as the file spells it

 @returns the names the list holds

 @throws SourceLayoutError when the value is not a list of strings

 @example
 ```ts
 namesOf({ value: ['safe-file-saving'], path: 'lifts.json', list: 'folded into the program' });
 ```
 */
function namesOf({
  value,
  path,
  list,
}: {
  readonly value: unknown;
  readonly path: string;
  readonly list: string;
},): readonly string[] {
  if (!isANameList(value,)) {
    throw new SourceLayoutError(`the libraries file '${path}' holds no list of crate names under '${list}'`,);
  }
  return value;
}

/**
 Tells whether a value the libraries file holds is a list of crate names.

 @param value - the value read under one of the file's two list names

 @returns true when every item of the list is text

 @example
 ```ts
 isANameList(['safe-file-saving']); // true
 ```
 */
function isANameList(value: unknown,): value is readonly string[] {
  return Array.isArray(value,) && value.every(function isName(name): boolean {
    return (typeof name) === 'string';
  },);
}

/**
 The crate names the planning data spells, which are its rows' and its folders' own first words.

 @param placements - the data's rows, each keyed by the source file it places

 @param folderPlacement - the data's folder targets, each keyed by the source folder it places

 @returns each crate name once, in code unit order

 @example
 ```ts
 dataCrateNames({ placements, folderPlacement });
 ```
 */
export function dataCrateNames({
  placements,
  folderPlacement,
}: {
  readonly placements: ReadonlyMap<string, { readonly crate: string; }>;
  readonly folderPlacement: ReadonlyMap<string, readonly { readonly target: string; }[]>;
},): readonly string[] {
  /**
   The crate name each row and each folder target spells.
   */
  const names = new Set<string>();
  for (const row of placements.values()) names.add(row.crate,);
  for (const targets of folderPlacement.values())
    for (const target of targets) {
      /**
       Where the row's first segment ends, which is the crate name it spells when any stands before it.
       */
      const slash: number = target.target
        .indexOf('/',);
      if (slash > 0) names.add(target.target
        .slice(
        0,
        slash,
        ),);
    }
  return [...names,].toSorted();
}

/**
 The program crate's name, which is the one crate name the data uses that the libraries file does not name.

 @param dataCrates - each crate name the planning data spells

 @param lifts - the two lists of the libraries file

 @returns the program crate's name

 @throws SourceLayoutError when no name, or more than one, is the data's alone

 @example
 ```ts
 programCrate({ dataCrates: ['cli', 'safe-file-saving'], lifts: { lifted: [], folded: ['safe-file-saving'] } }); // 'cli'
 ```
 */
export function programCrate({
  dataCrates,
  lifts,
}: {
  readonly dataCrates: readonly string[];
  readonly lifts: LiftedCrates;
},): string {
  /**
   The names the libraries file gives, which the program's own name is not one of.
   */
  const named: ReadonlySet<string> = new Set([
    ...lifts.lifted,
    ...lifts.folded,
  ],);
  /**
   The crate names only the planning data holds.
   */
  const alone: readonly string[] = dataCrates.filter(function unnamed(crate): boolean {
    return !named.has(crate,);
  },);
  /**
   The one crate name the libraries file does not name, which the filter above leaves alone.
   */
  const [one,] = alone;
  if ((alone.length !== 1) || (one === undefined)) {
    throw new SourceLayoutError(
      `the planning data uses ${String(dataCrates.length,)} crate names (${dataCrates.join(', ')}) and the libraries file names ${String(named.size,)} (${[...named,].toSorted()
        .join(', ')}): the program crate's name is the one name the libraries file does not, and this data leaves ${String(alone.length,)} (${alone.join(', ') || 'none'})`,
    );
  }
  return one;
}

/**
 The crate's manifest, as the source root and the edition are read from it.
 */
type ManifestPaths = {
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

/**
 The source root the manifest's `[lib]` and `[[bin]]` paths share, as a path under the crate's `src/`.

 A crate whose two paths stand at `src/lib.rs` and `src/main.rs` shares `src/` itself, which is the empty text: the
 crate split's target tree has no folder between `src/` and the program's folders, so a move reads that state as the
 empty source root rather than refusing it.

 @param paths - the manifest's paths, each as `Cargo.toml` writes it

 @returns the shared folder under `src/`, or the empty text when they stand at `src/` itself

 @throws SourceLayoutError when the manifest gives no path, a path outside `src/`, or two folders

 @example
 ```ts
 sourceFolder({ paths: ['src/native/lib.rs', 'src/native/main.rs'] }); // 'native'
 sourceFolder({ paths: ['src/lib.rs', 'src/main.rs'] }); // ''
 ```
 */
export function sourceFolder({ paths, }: {
  readonly paths: readonly string[];
},): string {
  if (paths.length === 0) {
    throw new SourceLayoutError('the crate\'s Cargo.toml gives no `[lib]` or `[[bin]]` path, so no source root is read',);
  }
  /**
   The folder under `src/` each path stands in.
   */
  const folders: readonly string[] = paths.map(function folderOf(path): string {
    /**
     The folder the manifest's path stands in.
     */
    const folder: string = dirname(path,);
    if ((folder !== 'src') && (!folder.startsWith('src/',))) {
      throw new SourceLayoutError(`the crate's Cargo.toml names '${path}', which stands outside 'src/', so the move cannot read a source root`,);
    }
    return relative(
      'src',
      folder,
    );
  },);
  /**
   The one folder every path stands in, which the check above has yet to prove the paths share.
   */
  const [first,] = folders;
  if (folders.some(function other(folder): boolean {
    return folder !== first;
  },)) {
    throw new SourceLayoutError(`the crate's Cargo.toml names source roots in ${folders.length} folders (${[...new Set(folders,),].join(', ')}), so one move has no single source root`,);
  }
  if (first === undefined) {
    throw new SourceLayoutError('the crate\'s Cargo.toml names no source folder that one move could read',);
  }
  return first === '.' ? '' : first;
}

/**
 Reads the program crate's name, the crate's source root and its edition.

 @param crateRoot - the crate's own folder, which holds its manifest

 @param dataPath - the planning data's file

 @param liftsPath - the libraries file, which names the crates that become packages of their own

 @returns the two names a move must not type, and the edition it formats with

 @throws SourceLayoutError when the data, the libraries file or the manifest cannot answer

 @example
 ```ts
 const layout = await readSourceLayout({ crateRoot: '/repo/package/git-policy/cli', dataPath, liftsPath });
 ```
 */
export async function readSourceLayout({
  crateRoot,
  dataPath,
  liftsPath,
}: {
  readonly crateRoot: string;
  readonly dataPath: string;
  readonly liftsPath: string;
},): Promise<SourceLayout> {
  /**
   The planning data, whose rows and folder targets spell each crate name.
   */
  const data = await readPlacementData({ path: dataPath, },);
  /**
   The two lists of the libraries file.
   */
  const lifts: LiftedCrates = await readLiftedCrates({ path: liftsPath, },);
  /**
   The paths and the edition the crate's own manifest gives.
   */
  const manifest: ManifestPaths = manifestPaths({
    text: await readFile(
      join(
        crateRoot,
        'Cargo.toml',
      ),
      'utf8',
    ),
  },);
  return {
    programCrate: programCrate({
      dataCrates: dataCrateNames({
        placements: data.placements,
        folderPlacement: data.folderPlacement,
      },),
      lifts,
    },),
    sourceFolder: sourceFolder({ paths: manifest.paths, },),
    edition: manifest.edition === '' ? '2021' : manifest.edition,
  };
}
