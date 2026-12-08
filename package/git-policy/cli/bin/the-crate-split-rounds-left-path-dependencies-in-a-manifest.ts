/**
 The package a manifest declares in its own `[package]` table, and what its dependency tables say about one crate: whether a
 table names it at all, whether the entry writes a `path`, and whether its version is pinned with `=`.

 Both answers are read by the readings of a lift, and neither is a reading of what a manifest's dependency tables are, which
 `the-crate-split-rounds-left-manifest-dependency-lines.ts` owns: `doc/planning/cli-git-source-layout-target-tree.md`,
 "Move order", item 10 asks a lift for "new `Cargo.toml` with `path` dependencies pinned `=<version>`", and a lifted package
 that depends on the program breaks the stand-alone test.

 They stand in a file of their own because that file is over its code-line budget with them and none of their readers is the
 reading of dependency lines themselves.
 */
import { linesOf, } from './the-crate-split-rounds-left-lines.ts';
import {
  fieldsOfValue,
  type ManifestField,
  unquoted,
} from './the-crate-split-rounds-left-manifest-names.ts';
import { sectionOf, } from './the-crate-split-rounds-left-manifest-tables.ts';
import { dependencyLinesIn, } from './the-crate-split-rounds-left-manifest-dependency-lines.ts';

//region The package a manifest declares, and a path dependency pinned to one version

/**
 The package name a manifest declares in its own `[package]` table, which is the name another manifest depends on it by.

 @param text - the manifest's whole text

 @returns the name, without its quotes, and nothing when the manifest declares no package

 @example
 ```ts
 const named = packageNameOf({ text: '[package]\nname = "monochromatic-git-policy-cli"\n' });
 ```
 */
export function packageNameOf({ text, }: {
  readonly text: string;
},): { readonly name?: string } {
  /**
   Whether the line being read stands in the manifest's own `[package]` table, which a header opens and closes.
   */
  const table = { inThePackage: false, };
  for (const line of linesOf({ text, },)) {
    /**
     The section this line opens, when it opens one.
     */
    const section = sectionOf({ line, },);
    if (section.name !== undefined) {
      table.inThePackage = section.name === 'package';
      continue;
    }
    if (!table.inThePackage)
      continue;
    /**
     Where the line's value begins, which a line that writes no key does not have.
     */
    const equals = line.indexOf('=',);
    if (equals === (-1))
      continue;
    /**
     The key the line writes, with the spaces around it taken off.
     */
    const key = line.slice(
      0,
      equals,
    );
    if (key.trim() !== 'name')
      continue;
    return { name: unquoted({ name: line.slice(equals + 1,), },), };
  }
  return {};
}

/**
 What one manifest's dependency tables say about one crate, for the lift that owes the package a path dependency pinned to
 one exact version (`doc/planning/cli-git-source-layout-target-tree.md`, "Move order", item 10: "new `Cargo.toml` with
 `path` dependencies pinned `=<version>`").

 The entry is read as `dependencyLinesIn` reads it, so a crate's own table, a dotted key, a quoted key and a line written
 without spaces around its `=` are the same entry. The fields of the entry are read from its own line and from the lines
 under its header, which is how `[dependencies.<crate>]` writes `path` and `version` below the header.
 */
export type PathDependency = {
  /**
   Whether a dependency table of the manifest names the crate at all.
   */
  readonly named: boolean;
  /**
   Whether the entry writes a `path`, which is what makes it the package of this tree rather than one of the registry.
   */
  readonly path: boolean;
  /**
   Whether the entry's version is pinned with `=`, which is what keeps two packages of one workspace from drifting.
   */
  readonly pinned: boolean;
};

/**
 One crate's entry in one manifest's dependency tables, read for the three facts a lift owes it.

 @param text - the library's manifest, whole

 @param crate - the package name the entry must name

 @returns whether the manifest names the crate, writes a path for it, and pins its version

 @example
 ```ts
 const dependency = pathDependencyOf({ text, crate: 'monochromatic-safe-file-saving' });
 ```
 */
export function pathDependencyOf({
  text,
  crate,
}: {
  readonly text: string;
  readonly crate: string;
},): PathDependency {
  /**
   Every entry the manifest's own dependency tables hold.
   */
  const entries = dependencyLinesIn({ text, },);
  /**
   The entry of the crate this reading is about, which one table writes once.
   */
  const entry = entries.find(function names(one) {
    return (one.package === crate) || (one.crate === crate);
  },);
  if (entry === undefined)
    return {
      named: false,
      path: false,
      pinned: false,
    };
  /**
   The manifest's lines, which the entry's own block is read from.
   */
  const lines = linesOf({ text, },);
  /**
   Where the entry's line stands among them.
   */
  const at = lines.indexOf(entry.line,);
  /**
   Whether the entry is a table of the crate's own, whose fields stand on the lines after its header.
   */
  const own = sectionOf({ line: entry.line, },);
  /**
   Whether the entry is a table of the crate's own, whose fields stand on the lines after its header.
   */
  const header = own.name !== undefined;
  /**
   The lines of the entry: its own line, the lines under its header when it has one, and the lines of an inline table it
   does not close on its own line.
   */
  const block: string[] = [];
  /**
   The first line of the entry's block, which the entry's own line is when it stands at all.
   */
  const begin = Math.max(
    at,
    0,
  );
  for (let index = begin; index < lines.length; index += 1) {
    /**
     This line, which a header's block stops at once another header opens.
     */
    const line = lines[index] ?? '';
    /**
     The section this line opens, when it opens one.
     */
    const opened = sectionOf({ line, },);
    /**
     The section's own name, when the line opens one.
     */
    const { name } = opened;
    if ((index > at) && header
      && (name !== undefined))
      break;
    block.push(line,);
    if (header)
      continue;
    /**
     Whether the block's braces stand balanced, which a table written across lines keeps apart.
     */
    const braces = {
      opened: 0,
      closed: 0,
    };
    /**
     The block's text, which its braces are counted in.
     */
    const written = block.join('\n',);
    for (const one of written) {
      if (one === '{')
        braces.opened += 1;
      if (one === '}')
        braces.closed += 1;
    }
    if (braces.opened <= braces.closed)
      break;
  }
  /**
   The fields of the entry, from its inline table when it writes one and from the keys of its own table otherwise.
   */
  const fields: ManifestField[] = block
    .flatMap(function fieldsOfLine(line) {
      /**
       Where the line's value begins, and the line's key and value when it writes any.
       */
      const equals = line.indexOf('=',);
      if (equals === (-1))
        return [];
      /**
       The line's key, with the spaces around it taken off.
       */
      const key = line.slice(
        0,
        equals,
      )
        .trim();
      /**
       The line's value, with the spaces around it taken off.
       */
      const value = line.slice(equals + 1,)
        .trim();
      if (value.startsWith('{',))
        return fieldsOfValue({ value, },);
      if (key === '')
        return [];
      /**
       The key's own last name, which a dotted key writes its field under.
       */
      const name = unquoted({ name: key, },)
        .split('.',)
        .at(-1)
        ?? '';
      return [{
        field: name,
        text: value,
      },];
    },);
  return {
    named: true,
    path: fields.some(function writes(field) {
      return field.field === 'path';
    },),
    pinned: fields.some(function pins(field) {
      return (field.field === 'version')
        && unquoted({ name: field.text, },)
          .startsWith('=',);
    },),
  };
}

//endregion The package a manifest declares, and a path dependency pinned to one version
