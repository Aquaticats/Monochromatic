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
  type ManifestField,
  unquoted,
} from './the-crate-split-rounds-left-manifest-names.ts';

import {
  entriesWalked,
  packageOf,
} from './the-crate-split-rounds-left-manifest-dependency-lines-the-dependency-entries.ts';

export {
  crateOfDependencyLine,
  dependencyOn,
} from './the-crate-split-rounds-left-manifest-dependency-lines-the-dependency-entries.ts';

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
