/**
 What the dependency lines of a manifest are, which is the question round 13 asks of the program's manifest and rounds 10
 and 11 ask of it beside their own reading.

 One definition of a dependency line, so a round that reads a library's lift and the round that reads the program's
 leftovers can never disagree about what a line is. The line is a table entry: the crate's name at the start of the line,
 and an `=` after it, with the spaces and tabs between them taken off, which is how `Cargo.toml` writes an entry whether its
 value is a version pin or a table.

 A line is read here in two ways, and one reader answers both: `crateOfDependencyLine` names the crate any entry of a
 dependency table is written under, and `dependencyOn` answers which of the libraries the plan lifts that crate is, which is
 the answer rounds 10 and 11 read.
 */
import {
  isNameCharacter,
  linesOf,
} from './the-crate-split-rounds-left-lines.ts';
import { PACKAGE_NAME_PREFIX, } from './the-crate-split-rounds-left-reading.ts';

//region One dependency line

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
 The crate name one line of a manifest is written under: the name at the start of the line, with the spaces and tabs
 before its `=` taken off.

 @param line - the line to read

 @returns the crate the line is written under, and nothing when the line is no table entry

 @example
 ```ts
 const read = crateOfDependencyLine({ line: 'sysinfo = { workspace = true }' });
 ```
 */
export function crateOfDependencyLine({ line, }: {
  readonly line: string;
},): { readonly crate?: string } {
  /**
   The line without its leading indentation.
   */
  const trimmed = line.trim();
  /**
   Where the crate's name ends: the first character that may not stand in a name.
   */
  const end = nameLengthOf({ line: trimmed, },);
  if (end === 0)
    return {};
  /**
   What follows the name, with the spaces and tabs before it taken off.
   */
  const after = trimmed.slice(end,)
    .trimStart();
  if (!after.startsWith('=',))
    return {};
  return { crate: trimmed.slice(
    0,
    end,
  ), };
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
 Whether a section is one of the tables whose entries are the crates this package builds against: `[dependencies]`,
 `[dev-dependencies]`, `[build-dependencies]`, or a `[target.<target>.dependencies]` table.

 `[workspace.dependencies]` is no table of this package's, which is why the target's name is asked for rather than a table
 name ending in `.dependencies`.

 @param name - the section's own name, from `sectionOf`

 @returns true when the table's entries are dependencies

 @example
 ```ts
 const holds = isDependencyTable({ name: 'dev-dependencies' });
 ```
 */
function isDependencyTable({ name, }: {
  readonly name: string;
},): boolean {
  return (name === 'dependencies')
    || (name === 'dev-dependencies')
    || (name === 'build-dependencies')
    || (name.startsWith('target.',) && name.endsWith('.dependencies',));
}

/**
 Whether one line of a manifest names one of the libraries the plan lifts as a dependency, which is the question round 13
 asks of the program's manifest and rounds 10 and 11 ask of it beside their own reading.

 The line is a table entry, read by `crateOfDependencyLine`, and the library it names is the one whose package name is that
 crate's.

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
   The crate this line is written under, and nothing when it is no table entry.
   */
  const { crate, } = crateOfDependencyLine({ line, },);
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
 Every dependency line of a manifest, wherever its tables stand: the entries of `[dependencies]`, `[dev-dependencies]`,
 `[build-dependencies]` and a `[target.<target>.dependencies]` table, and no entry of any other section.

 The table is read because a key of another section is no dependency: `[package]` writes `name = "..."` and `[lints.rust]`
 writes a level, and a reading that took every `name = value` line of the file would call the package's own name a crate
 the program depends on.

 @param text - the manifest's whole text

 @returns each dependency line's own text, and the crate it is written under, in the order the file writes them

 @example
 ```ts
 const lines = dependencyLinesIn({ text: '[dependencies]\nsysinfo = { workspace = true }\n' });
 ```
 */
export function dependencyLinesIn({ text, }: {
  readonly text: string;
},): readonly {
  readonly line: string;
  readonly crate: string
}[] {
  /**
   The dependency lines found so far.
   */
  const entries: {
    readonly line: string;
    readonly crate: string
  }[] = [];
  /**
   Whether the section being read is a dependency table.
   */
  let inDependencyTable = false;
  for (const line of linesOf({ text, },)) {
    /**
     The section this line opens, when it opens one.
     */
    const { name, } = sectionOf({ line, },);
    if (name !== undefined) {
      inDependencyTable = isDependencyTable({ name, },);
      continue;
    }
    if (!inDependencyTable)
      continue;
    /**
     The crate this line is written under, when it is an entry rather than a comment or a blank line.
     */
    const { crate, } = crateOfDependencyLine({ line, },);
    if (crate === undefined)
      continue;
    entries.push({
      line: line.trim(),
      crate,
    },);
  }
  return entries;
}

//endregion One dependency line
