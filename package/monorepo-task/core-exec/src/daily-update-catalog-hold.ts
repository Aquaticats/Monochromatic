/**
 The one place a hold is written: the default catalog of `pnpm-workspace.yaml`, and the version the lock already resolved
 from it.

 A hold puts a package back to the version the lock held and lets pnpm resolve everything else, so the family that cannot
 move stops standing in the way of the packages that can. It is written into the catalog for the length of one retry and
 taken out again, because the lock keeps the held version and the declarations the run commits must keep saying what the
 repository means; the next night's update then moves the family again if the packages around it have caught up. Reading
 the held version from the lock's own `catalogs` record is what makes "the version the lock held" a fact rather than a
 guess.

 @module
 */

import type { PeerConflict, PeerWish, } from './daily-update-peer-conflict.ts';
import { indentOf, installedPackages, } from './daily-update-peer-conflict.ts';

//region Constants

/**
 The catalog block pnpm reads for a plain `catalog:` specifier.
 */
const DEFAULT_CATALOG = 'default';

/**
 The catalog section of the lock, and the block inside it that records the resolved versions.
 */
const CATALOGS_KEY = 'catalogs';

/**
 What separates a key from its value on one line of YAML.
 */
const KEY_SEPARATOR = ':';

/**
 The two quote characters a YAML scalar may be wrapped in.
 */
const QUOTES = [
  '\'',
  '"',
] as const;

/**
 Answer of {@link catalogEntryOf} for a file that carries no such default-catalog entry.
 A `unique symbol`; callers narrow with `=== NO_CATALOG_ENTRY`.
 */
export const NO_CATALOG_ENTRY: unique symbol = Symbol('the default catalog names no such entry',);

/**
 Answer of {@link catalogValueOf} for a file that carries no such default-catalog entry.
 A `unique symbol`; callers narrow with `=== NO_CATALOG_VALUE`.
 */
export const NO_CATALOG_VALUE: unique symbol = Symbol('the default catalog declares no such value',);

/**
 Answer of {@link withCatalogValue} for a file that carries no such default-catalog entry.
 A `unique symbol`; callers narrow with `=== NOT_REWRITTEN`.
 */
export const NOT_REWRITTEN: unique symbol = Symbol('the default catalog names no such entry to rewrite',);

/**
 Answer of {@link lockCatalogVersionOf} for a lock that records no such catalog version.
 A `unique symbol`; callers narrow with `=== NO_LOCKED_VERSION`.
 */
export const NO_LOCKED_VERSION: unique symbol = Symbol('the lock records no such catalog version',);

/**
 Value of a depth this walk has not met yet.
 */
const NO_DEPTH_READ = -1;

//endregion Constants

//region Reading a line of YAML

/**
 One line of a block file, split into what a catalog entry and a lock record need: its indentation, its key, and the
 columns its value occupies.
 */
type SplitLine = {
  /**
   How many spaces the line is indented by.
   */
  readonly indent: number;
  /**
   The key the line names, without quotes, or the empty string for a line that names none.
   */
  readonly key: string;
  /**
   Column where the value starts, or `-1` for a line with no value of its own.
   */
  readonly valueStart: number;
  /**
   Column just past the value, or `-1` for a line with no value of its own.
   */
  readonly valueEnd: number;
};

/**
 Splits one line into indentation, key and the columns of its value.

 @param line - one line, without its trailing newline

 @returns the split line

 @example
 ```ts
 splitLine("  '@luma.gl/engine': '>=9.4.2'"); // { indent: 2, key: '@luma.gl/engine', valueStart: 21, valueEnd: 30 }
 ```
 */
export function splitLine(line: string,): SplitLine {
  /**
   Position of the first character that is not whitespace.
   */
  const indent = indentOf(line,);
  if ((indent === (-1)) || (line.trim()
    .startsWith('#',))) {
    return {
      indent: line.length,
      key: '',
      valueStart: -1,
      valueEnd: -1,
    };
  }
  /**
   Position of the separator that ends the key.
   */
  const separator = line.indexOf(KEY_SEPARATOR, indent,);
  if (separator === (-1)) {
    return {
      indent,
      key: '',
      valueStart: -1,
      valueEnd: -1,
    };
  }
  /**
   The key as written, with a matching pair of quotes removed.
   */
  const written = line.slice(
    indent,
    separator,
  ).trimEnd();
  return {
    indent,
    key: unwrap({ text: written, },),
    ...valueColumns({
      line,
      after: separator + KEY_SEPARATOR.length,
    },),
  };
}

/**
 Removes one matching pair of quotes from a scalar.

 @param text - the scalar as written

 @returns the scalar without its quotes

 @example
 ```ts
 unwrap({ text: "'a b'", }); // 'a b'
 ```
 */
function unwrap({ text, }: { readonly text: string; },): string {
  /**
   The first character, which decides whether a pair is present.
   */
  const first = text.charAt(0,);
  if (QUOTES.some(function isQuote(quote,) {
    return quote === first;
  },) && (text.length >= 2) && text.endsWith(first,))
    return text.slice(1, -1,);
  return text;
}

/**
 Finds the columns a line's value occupies, which the run needs to replace it in place.

 @param line - the line

 @param after - column just past the separator that ends the key

 @returns the value's start and end columns, or `-1` for a line with no value

 @example
 ```ts
 valueColumns({ line: "  a: 'b'", after: 4, }); // { valueStart: 6, valueEnd: 7 }
 ```
 */
function valueColumns({
  line,
  after,
}: {
  readonly line: string;
  readonly after: number;
},): { readonly valueStart: number; readonly valueEnd: number; } {
  /**
   The value's first character.
   */
  const start = after + (line.slice(after,)
    .length - line.slice(after,)
    .trimStart().length);
  if (start >= line.length)
    return {
      valueStart: -1,
      valueEnd: -1,
    };
  /**
   The quote the value opens with, when it opens with one.
   */
  const quote = QUOTES.find(function opensWith(candidate,) {
    return candidate === line.charAt(start,);
  },);
  if (quote === undefined) {
    return {
      valueStart: start,
      valueEnd: line.trimEnd()
        .length,
    };
  }
  /**
   Column of the quote that closes the scalar, searched from the end so a value holding one quote stays whole.
   */
  const close = line.lastIndexOf(quote,);
  return (close <= start)
    ? {
      valueStart: -1,
      valueEnd: -1,
    }
    : {
      valueStart: start + 1,
      valueEnd: close,
    };
}

//endregion Reading a line of YAML

//region The catalog entry a hold changes

/**
 One catalog entry of `pnpm-workspace.yaml`: the line it sits on, its value, and the columns that value occupies.
 */
export type CatalogEntry = {
  /**
   Index of the entry's line in the file's lines.
   */
  readonly lineIndex: number;
  /**
   The value as written, without its quotes.
   */
  readonly value: string;
  /**
   Column where the value starts, inside its quotes.
   */
  readonly valueStart: number;
  /**
   Column just past the value.
   */
  readonly valueEnd: number;
};

/**
 Finds a name's entry in the default catalog of `pnpm-workspace.yaml`.

 Only the default catalog is read, and only its own lines: a named catalog may repeat the name, and the update never
 changes what a named catalog says (that is `catalog:tighten`'s rule too, `package/dependency-catalog/cli-tighten/src/
 yaml-rewrite.ts:147`).

 @param workspaceText - the whole file

 @param name - the package name the catalog keys

 @returns the entry, or {@link NO_CATALOG_ENTRY} when the default catalog names no such entry

 @example
 ```ts
 catalogEntryOf({ workspaceText: "catalog:\n  'a': '>=1.0.0'\n", name: 'a', }).value; // '>=1.0.0'
 ```
 */
export function catalogEntryOf({
  workspaceText,
  name,
}: {
  readonly workspaceText: string;
  readonly name: string;
},): CatalogEntry | typeof NO_CATALOG_ENTRY {
  /**
   The file's lines, walked once.
   */
  const lines = workspaceText.split('\n',);
  /**
   Whether the walk is inside the default catalog block, and how far that block's entries are indented.
   */
  const state: { inside: boolean; entryIndent: number; } = {
    inside: false,
    entryIndent: NO_DEPTH_READ,
  };
  for (const [lineIndex, line,] of lines.entries()) {
    /**
     The line's indentation, key and value columns.
     */
    const split = splitLine(line,);
    if (split.indent === 0) {
      // A top-level key opens or closes the catalog block; nothing else at column zero is an entry.
      state.inside = split.key === 'catalog';
      state.entryIndent = NO_DEPTH_READ;
      continue;
    }
    if (!state.inside || (split.key === '') || (split.valueStart === (-1)))
      continue;
    /**
     Indentation of the block's entries, taken from the first entry met.
     */
    if (state.entryIndent === NO_DEPTH_READ)
      state.entryIndent = split.indent;
    if ((split.indent !== state.entryIndent) || (split.key !== name))
      continue;
    return {
      lineIndex,
      value: line.slice(
        split.valueStart,
        split.valueEnd,
      ),
      valueStart: split.valueStart,
      valueEnd: split.valueEnd,
    };
  }
  return NO_CATALOG_ENTRY;
}

/**
 The value the default catalog declares for a name.

 @param workspaceText - the whole `pnpm-workspace.yaml`

 @param name - the package name

 @returns the declared value, or {@link NO_CATALOG_VALUE} when the default catalog names no such entry

 @example
 ```ts
 catalogValueOf({ workspaceText, name: '@luma.gl/engine', }); // '>=9.4.2'
 ```
 */
export function catalogValueOf({
  workspaceText,
  name,
}: {
  readonly workspaceText: string;
  readonly name: string;
},): string | typeof NO_CATALOG_VALUE {
  /**
   The entry the default catalog carries for this name.
   */
  const entry = catalogEntryOf({
    workspaceText,
    name,
  },);
  return (entry === NO_CATALOG_ENTRY) ? NO_CATALOG_VALUE : entry.value;
}

/**
 Writes a new value into a name's default-catalog entry, changing nothing else on the line: the quotes stay as the file
 wrote them, and a value holding no quotes gains none.

 @param workspaceText - the whole `pnpm-workspace.yaml`

 @param name - the package name

 @param value - the value to write

 @returns the rewritten file, or {@link NOT_REWRITTEN} when the default catalog names no such entry

 @example
 ```ts
 withCatalogValue({ workspaceText, name: '@luma.gl/engine', value: '9.4.2', });
 ```
 */
export function withCatalogValue({
  workspaceText,
  name,
  value,
}: {
  readonly workspaceText: string;
  readonly name: string;
  readonly value: string;
},): string | typeof NOT_REWRITTEN {
  /**
   The entry to rewrite.
   */
  const entry = catalogEntryOf({
    workspaceText,
    name,
  },);
  if (entry === NO_CATALOG_ENTRY)
    return NOT_REWRITTEN;
  /**
   The file's lines, with the entry's own value replaced.
   */
  const lines = workspaceText.split('\n',);
  /**
   The entry's line as written.
   */
  const line = lines[entry.lineIndex] ?? '';
  lines[entry.lineIndex] = `${line.slice(
    0,
    entry.valueStart,
  )}${value}${line.slice(entry.valueEnd,)}`;
  return lines.join('\n',);
}

//endregion The catalog entry a hold changes

//region The version the lock holds

/**
 The version the lock resolved a catalog entry to.

 The lock records every catalog entry as a `specifier` (what the workspace declared) beside a `version` (what was
 resolved), so the version the entry last resolved to is read here rather than guessed from the workspace's range.

 @param lockText - the whole `pnpm-lock.yaml`

 @param name - the package name

 @returns the recorded version, or {@link NO_LOCKED_VERSION} when the lock records no such catalog entry

 @example
 ```ts
 lockCatalogVersionOf({ lockText, name: '@luma.gl/engine', }); // '9.4.2'
 ```
 */
export function lockCatalogVersionOf({
  lockText,
  name,
}: {
  readonly lockText: string;
  readonly name: string;
},): string | typeof NO_LOCKED_VERSION {
  /**
   The lock's lines, walked once to find the catalog section and once more inside the default block it holds.
   */
  const lines = lockText.split('\n',);
  /**
   Position of the `catalogs` key at column zero, which opens the section.
   */
  const catalogsAt = lines.findIndex(function opensSection(line,) {
    /**
     This line, split.
     */
    const split = splitLine(line,);
    return (split.indent === 0) && (split.key === CATALOGS_KEY);
  },);
  if (catalogsAt === (-1))
    return NO_LOCKED_VERSION;
  /**
   Indentation of the `default` block inside the section, and of the entries inside that block, each taken from the first
   line met at its depth.
   */
  const depths = (function freshDepths(): { defaultIndent: number; entryIndent: number; } {
    return {
      defaultIndent: NO_DEPTH_READ,
      entryIndent: NO_DEPTH_READ,
    };
  })();
  for (let lineIndex = catalogsAt + 1; lineIndex < lines.length; lineIndex += 1) {
    /**
     This line, split.
     */
    const split = splitLine(lines[lineIndex] ?? '',);
    if (split.key === '')
      continue;
    // A line at column zero closes the section, which is where a later top-level key begins.
    if (split.indent === 0)
      return NO_LOCKED_VERSION;
    if (depths.defaultIndent === NO_DEPTH_READ) {
      if (split.key === DEFAULT_CATALOG)
        depths.defaultIndent = split.indent;
      continue;
    }
    // A line at or above the default block's own indentation leaves it.
    if (split.indent <= depths.defaultIndent)
      return NO_LOCKED_VERSION;
    if (depths.entryIndent === NO_DEPTH_READ)
      depths.entryIndent = split.indent;
    if ((split.indent !== depths.entryIndent) || (split.key !== name))
      continue;
    // The entry's own lines follow it, one level deeper, and `version` is the one that records what was resolved.
    for (let inside = lineIndex + 1; inside < lines.length; inside += 1) {
      /**
       One line of the entry.
       */
      const line = splitLine(lines[inside] ?? '',);
      if (line.key === '')
        continue;
      if (line.indent <= depths.entryIndent)
        return NO_LOCKED_VERSION;
      if ((line.key === 'version') && (line.valueStart !== (-1)))
        return (lines[inside] ?? '').slice(
          line.valueStart,
          line.valueEnd,
        );
    }
    return NO_LOCKED_VERSION;
  }
  return NO_LOCKED_VERSION;
}

//endregion The version the lock holds

//region Planning a hold

/**
 One package a hold puts back: the version the resolution installed, the version the lock held, and what the workspace
 declared before the hold was written.
 */
export type HeldPackage = {
  /**
   The package name.
   */
  readonly name: string;
  /**
   The version the failed resolution installed, which the peers around it refuse.
   */
  readonly installed: string;
  /**
   The version the lock held, which the hold puts back.
   */
  readonly kept: string;
  /**
   The value the default catalog declared, which the run writes back when it lifts the hold.
   */
  readonly declared: string;
};

/**
 What a conflict became: a set of packages to put back with the text that puts them back, or the reason no hold can be
 traced to one family.

 A conflict this run cannot trace is not a family it can hold back, so the command that met it fails and the owner reads
 pnpm's own words about a resolution nobody could put back. The group's remaining steps then decide what the night does;
 since the update installs again from the lock a failed step put back (`./daily-update-run-steps.ts`), the tail of such a night
 reads the version that lock names, so the night can land where it once failed whole.
 */
export type HoldPlan =
  | {
    /**
     One entry per package to put back.
     */
    readonly held: readonly HeldPackage[];
    /**
     `pnpm-workspace.yaml` with each held package's catalog value set to the version the lock held.
     */
    readonly pinnedText: string;
  }
  | {
    /**
     What could not be traced, in the words the owner reads beside pnpm's own.
     */
    readonly cannot: string;
  };

/**
 Reads what a conflict became from the lock and the workspace the update has not yet touched.

 @param conflict - the block pnpm printed

 @param lockText - `pnpm-lock.yaml` as the group found it, whose catalog record is the version a hold puts back

 @param workspaceText - `pnpm-workspace.yaml` as the group found it, whose default catalog is what a hold changes

 @returns the hold, or the reason the conflict names no family the update can put back

 @example
 ```ts
 const plan = planHold({ conflict, lockText, workspaceText, },);
 ```
 */
export function planHold({
  conflict,
  lockText,
  workspaceText,
}: {
  readonly conflict: PeerConflict;
  readonly lockText: string;
  readonly workspaceText: string;
},): HoldPlan {
  /**
   Every package the block names as standing at a version, with that version.
   */
  const installed = installedPackages(conflict,);
  if (installed.length === 0) {
    return {
      cannot: 'pnpm named no package by the version it put in place, so there is no family this update can put back',
    };
  }
  /**
   The packages that can be put back, and the reason the first that cannot was refused.
   */
  const held: HeldPackage[] = [];
  for (const { name, version, } of installed) {
    /**
     The version the lock's catalog record holds for this package.
     */
    const kept = lockCatalogVersionOf({
      lockText,
      name,
    },);
    if (kept === NO_LOCKED_VERSION) {
      return {
        cannot: `\`${name}\` stands at ${version} and the lock records no catalog version for it, so nothing here says `
          + 'which version to put back',
      };
    }
    /**
     The value the workspace declared before the hold, which is written back when the hold is lifted.
     */
    const declared = catalogValueOf({
      workspaceText,
      name,
    },);
    if (declared === NO_CATALOG_VALUE) {
      return {
        cannot: `\`${name}\` stands at ${version} and \`pnpm-workspace.yaml\` declares no default catalog entry for it, `
          + 'so there is no floor to put back',
      };
    }
    if (kept === version) {
      return {
        cannot: `\`${name}\` stands at ${version} and the lock held that same version, so putting it back would change `
          + 'nothing',
      };
    }
    held.push({
      name,
      installed: version,
      kept,
      declared,
    },);
  }
  /**
   The workspace with every held package put back, or the reason one entry could not be written.
   */
  const pinned = pinAll({
    workspaceText,
    held,
  },);
  if ('cannot' in pinned)
    return pinned;
  return {
    held,
    pinnedText: pinned.pinnedText,
  };
}

/**
 Puts every held package's catalog value back to the version the lock holds, one entry at a time.

 @param workspaceText - the workspace as the group found it

 @param held - the packages to put back

 @returns the rewritten workspace, or the reason the entry of one package was no longer there

 @example
 ```ts
 pinAll({ workspaceText, held, });
 ```
 */
function pinAll({
  workspaceText,
  held,
}: {
  readonly workspaceText: string;
  readonly held: readonly HeldPackage[];
},): { readonly pinnedText: string; } | { readonly cannot: string; } {
  return held.reduce<{ readonly pinnedText: string; } | { readonly cannot: string; }>(
    function pinOne(acc, entry,) {
      if ('cannot' in acc)
        return acc;
      /**
       The text after this entry was rewritten.
       */
      const rewritten = withCatalogValue({
        workspaceText: acc.pinnedText,
        name: entry.name,
        value: entry.kept,
      },);
      return (rewritten === NOT_REWRITTEN)
        ? {
          cannot: `\`pnpm-workspace.yaml\` lost its default catalog entry for \`${entry.name}\` while the hold was written`,
        }
        : { pinnedText: rewritten, };
    },
    { pinnedText: workspaceText, },
  );
}

/**
 Every package a block names as wanting the held packages at a range, which is what a hold waits to move.

 @param conflict - the block pnpm printed

 @param held - what the hold puts back

 @returns the ranges in the block that name a held package, with the packages wanting them, for the sentence the owner
   reads

 @example
 ```ts
 waitsFor(conflict, held).at(0)?.range; // '~9.4.0'
 ```
 */
export function wishesOfHeld({
  conflict,
  held,
}: {
  readonly conflict: PeerConflict;
  readonly held: readonly HeldPackage[];
},): readonly PeerWish[] {
  /**
   Names the hold put back.
   */
  const names = held.map(function nameOf(entry,) {
    return entry.name;
  },);
  return conflict.issues.flatMap(function wantsOf(issue,) {
    return (names.includes(issue.peer,)) ? issue.wants : [];
  },);
}

//endregion Planning a hold
