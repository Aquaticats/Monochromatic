/**
 The tables a manifest's dependency lines stand in, and the header each of them opens: the three tables a crate's own
 dependencies stand in, at the top level and under each target, the table of a crate's own under any of them, and the
 manifest's own table of shared versions.

 This is the half of the reading of a manifest that answers where a line stands
 (`the-crate-split-rounds-left-manifest-dependency-lines.ts` asks it), and the names a header is written with are
 `the-crate-split-rounds-left-manifest-names.ts`.

 A header of another shape opens no dependency table, which is how `[workspace.package]`, `[package.metadata]` and
 `[lints.clippy]` name nothing: a key of another section is no dependency, and a reading that took every `name = value`
 line of a manifest would call the package's own name a crate it depends on.
 */
import {
  namesOfPath,
  SEGMENT_SEPARATOR,
  unquoted,
} from './the-crate-split-rounds-left-manifest-names.ts';

//region The table a line of a manifest belongs to

/**
 What the last section header of a manifest opened: one of the four tables a dependency stands in, a crate's own table
 under one of them, the manifest's own table of shared versions, or no dependency table at all.

 `shared` says the table is the manifest's `[workspace.dependencies]` table, whose keys are no dependency of the package
 and are read only to answer the package of an entry written `workspace = true`.
 */
export type DependencyTable =
  | { readonly kind: 'none' }
    | {
    /**
     The table's own path, which a crate's own table and a deeper table below it share: `dependencies`, or
     `target.cfg(unix).dependencies`.
     */
      readonly kind: 'table';
      readonly path: string;
      readonly shared: boolean
    }
    | {
      readonly kind: 'crate';
      readonly path: string;
    /**
     The crate whose own table the header opens.
     */
      readonly crate: string;
      readonly shared: boolean
    };

/**
 How many names a target's dependency table is written with: `target`, the target's own name, and the table's name.
 */
const NAMES_IN_A_TARGET_TABLE = 3;

/**
 How many names the manifest's own table of shared versions is written with: `workspace` and `dependencies`.
 */
const NAMES_IN_A_WORKSPACE_TABLE = 2;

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
 The two names the manifest's own table of shared versions is written under.
 */
const WORKSPACE_TABLE_NAMES: readonly string[] = [
  'workspace',
  'dependencies',
];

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
 Whether the names of a header's path open the manifest's own table of shared versions.

 @param names - the names of the header's path, with their quotes taken off

 @returns true when the header's first two names are that table's

 @example
 ```ts
 const shared = opensTheSharedTable({ names: ['workspace', 'dependencies', 'program'] });
 ```
 */
function opensTheSharedTable({ names, }: {
  readonly names: readonly string[];
},): boolean {
  return (names.length >= NAMES_IN_A_WORKSPACE_TABLE)
    && WORKSPACE_TABLE_NAMES.every(function named(
      one: string,
      index: number,
    ): boolean {
      return names.at(index,) === one;
    },);
}

/**
 The table one section header opens, when it opens one of the dependency tables or a crate's own table under one.

 A crate's dependencies stand in `[dependencies]`, `[dev-dependencies]` and `[build-dependencies]`, at the top level of
 its manifest and under each target (`[target.<target>.dev-dependencies]` among them), and a header that extends one of
 those by one or more names is the own table of the crate the first of those names is: `[dependencies.sysinfo]` and
 `[dependencies.sysinfo.features]` both name `sysinfo`, and so do `[target.'cfg(unix)'.dev-dependencies.sysinfo]` and its
 deeper tables. The manifest's own `[workspace.dependencies]` table opens the same way and is marked shared.

 @param name - the section's own name, from `sectionOf`

 @returns the table, and the crate whose own table it is when the header names one

 @example
 ```ts
 const table = dependencyTableOf({ name: "target.'cfg(unix)'.dependencies.sysinfo" });
 ```
 */
export function dependencyTableOf({ name, }: {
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
   Whether the header opens the manifest's own table of shared versions, whose path is the first two names.
   */
  const shared = opensTheSharedTable({ names, },);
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
  if ((!underATarget)
    && (!ofTheCratesOwn)
    && (!shared))
    return {};
  /**
   How many names the table's own path holds: three for a target's, two for the manifest's own shared table, and one for
   the other three.
   */
  const tableNames = shared
    ? NAMES_IN_A_WORKSPACE_TABLE
    : underATarget ? NAMES_IN_A_TARGET_TABLE : 1;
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
      shared,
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
      shared,
    },
  };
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
export function sectionOf({ line, }: {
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

//endregion The table a line of a manifest belongs to
