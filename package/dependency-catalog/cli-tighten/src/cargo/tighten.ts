/**
 Plans and writes tightened `>=` floors for `rust-catalog.toml`.

 A default-catalog floor rises to the highest version any consuming crate's
 `Cargo.lock` holds for that direct dependency (the catalog's one-version
 premise). Named-catalog entries and git pins are skipped, and no lockfile is
 ever written. See `doc/decision/rust-dependency-catalog.md`.

 @module
 */

import {
  compareVersions,
  floorVersion,
  parseVersion,
  type ParsedVersion,
  type RustCatalogDocument,
} from '@monochromatic-dev/dependency-catalog-core-rust/ts';
import {
  parseTomlEdit,
  tomlGetNode,
  tomlGetValue,
} from '@monochromatic-dev/toml-edit-core/ts';

//region Types

/**
 What one crate consumes from the default catalog and what its lockfile resolved.

 @example
 ```ts
 const crate: CrateUsage = { crateDir: 'package/cli/a', uses: new Set(['anyhow']), lockVersions: new Map([['anyhow', ['1.0.104']]]), };
 ```
 */
export type CrateUsage = {
  readonly crateDir: string;
  readonly uses: ReadonlySet<string>;
  readonly lockVersions: ReadonlyMap<string, readonly string[]>;
};

/**
 Outcome for one catalog entry, with the statuses the JS tightener prints.

 @example
 ```ts
 const result: CargoTightenResult = { name: 'anyhow', status: 'TIGHT', oldRequirement: '>=1', newRequirement: '>=1.0.104', detail: '' };
 ```
 */
export type CargoTightenResult = {
  readonly name: string;
  readonly status: 'MISS' | 'OK' | 'SKIP' | 'TIGHT';
  readonly oldRequirement: string;
  readonly newRequirement: string;
  readonly detail: string;
};

/**
 One surgical replacement of a source slice.
 */
type SourceEdit = {
  readonly start: number;
  readonly end: number;
  readonly text: string;
};

//endregion Types

//region Plan

/**
 Plans the tightened floor of every catalog entry.

 @param document - parsed catalog

 @param crates - each crate's default-catalog usage and lockfile versions

 @returns one result per default entry, then one SKIP per named-catalog entry

 @example
 ```ts
 planCargoTighten({ document, crates, });
 ```
 */
export function planCargoTighten(
  {
    document,
    crates,
  }: {
    readonly document: RustCatalogDocument;
    readonly crates: readonly CrateUsage[]
  },
): readonly CargoTightenResult[] {
  /**
   Results in catalog order.
   */
  const results: CargoTightenResult[] = [];
  for (const [name, entry,] of document.catalog) {
    if (entry.kind === 'git') {
      results.push({
        name,
        status: 'SKIP',
        oldRequirement: `rev ${entry.rev}`,
        newRequirement: '',
        detail: 'git pin',
      },);
      continue;
    }
    /**
     Package name the lockfiles record (the rename target, when renamed).
     */
    const lockedName = entry.package ?? name;
    /**
     Release versions locked by every consuming crate.
     */
    const locked: ParsedVersion[] = [];
    for (const crate of crates) {
      if (!crate.uses
        .has(name,))
        continue;
      for (const version of crate.lockVersions
        .get(lockedName,)
        ?? []) {
        /**
         Parsed locked version.
         */
        const parsed = parseVersion(version,);
        if (parsed.prerelease
          .length
          === 0)
          locked.push(parsed,);
      }
    }
    if (locked.length === 0) {
      results.push({
        name,
        status: 'MISS',
        oldRequirement: entry.version,
        newRequirement: '',
        detail: 'no consuming crate locks a release of it',
      },);
      continue;
    }
    /**
     Highest locked release.
     */
    const highest = locked.reduce(function pickHigher(
      best: ParsedVersion,
      candidate: ParsedVersion,
    ): ParsedVersion {
      return compareVersions({
        left: candidate,
        right: best,
      },) > 0 ? candidate : best;
    },);
    /**
     Current floor version.
     */
    const floor = parseVersion(floorVersion(entry.version,),);
    /**
     Highest locked version as text.
     */
    const highestText = `${String(highest.major,)}.${String(highest.minor,)}.${String(highest.patch,)}`;
    if (compareVersions({
      left: highest,
      right: floor,
    },) > 0)
      results.push({
        name,
        status: 'TIGHT',
        oldRequirement: entry.version,
        newRequirement: `>=${highestText}`,
        detail: '',
      },);
    else
      results.push({
        name,
        status: 'OK',
        oldRequirement: entry.version,
        newRequirement: entry.version,
        detail: '',
      },);
  }
  for (const [catalogName, catalog,] of document.catalogs) {
    for (const [name, entry,] of catalog) {
      results.push({
        name,
        status: 'SKIP',
        oldRequirement: entry.kind === 'git' ? `rev ${entry.rev}` : entry.version,
        newRequirement: '',
        detail: `named catalog ${catalogName} holds bounded requirements`,
      },);
    }
  }
  return results;
}

//endregion Plan

//region Rewrite

/**
 Sentinel returned by {@link replaceRequirement} when neither TOML string spelling holds the token.
 */
const REQUIREMENT_NOT_FOUND: unique symbol = Symbol('catalog-tighten/requirement token not found in line',);

/**
 Whether `value` is a table-form catalog entry whose version is a string.
 
 @param value - materialized catalog entry
 
 @returns whether it carries a string `version`
 
 @example
 ```ts
 isEntryWithStringVersion({ version: '>=1', }); // true
 ```
 */
function isEntryWithStringVersion(value: unknown,): value is { readonly version: string } {
  return ((typeof value) === 'object')
    && (value !== null)
    && (!Array.isArray(value,))
    && ('version' in value)
    && ((typeof value.version) === 'string');
}

/**
 Replaces the old requirement token in a TOML string literal, accepting both spellings.
 
 @param raw - raw TOML string literal for the requirement
 
 @param oldRequirement - requirement token as parsed from the catalog
 
 @param newRequirement - tightened requirement to write
 
 @returns literal with the token replaced, or {@link REQUIREMENT_NOT_FOUND} when neither spelling occurs
 
 @example
 ```ts
 replaceRequirement({ raw: "'>=1'", oldRequirement: '>=1', newRequirement: '>=1.0.104', }); // "'>=1.0.104'"
 ```
 */
function replaceRequirement(
  {
    raw,
    oldRequirement,
    newRequirement,
  }: {
    readonly raw: string;
    readonly oldRequirement: string;
    readonly newRequirement: string;
  },
): string | typeof REQUIREMENT_NOT_FOUND {
  /**
   Double-quoted TOML basic-string spelling of the old token.
   */
  const doubleOld = JSON.stringify(oldRequirement,);
  /**
   Position of the double-quoted old token in the literal.
   */
  const doubleAt = raw.indexOf(doubleOld,);
  if (doubleAt !== (-1)) {
    /**
     Text before the token.
     */
    const before = raw.slice(
      0,
      doubleAt,
    );
    /**
     Text after the token.
     */
    const after = raw.slice(doubleAt + doubleOld.length,);
    return `${before}${JSON.stringify(newRequirement,)}${after}`;
  }
  /**
   Single-quoted TOML literal-string spelling of the old token.
   */
  const singleOld = `'${oldRequirement}'`;
  /**
   Position of the single-quoted old token in the literal.
   */
  const singleAt = raw.indexOf(singleOld,);
  if (singleAt !== (-1)) {
    /**
     Text before the token.
     */
    const before = raw.slice(
      0,
      singleAt,
    );
    /**
     Text after the token.
     */
    const after = raw.slice(singleAt + singleOld.length,);
    return `${before}'${newRequirement}'${after}`;
  }
  return REQUIREMENT_NOT_FOUND;
}

/**
 Maps an offset in a newline-normalized copy back to the original source offset.
 
 @param source - original source text
 
 @param normalizedSource - LF-normalized source text from `parseTomlEdit`
 
 @param offset - offset into `normalizedSource`
 
 @returns matching offset into `source`
 
 @example
 ```ts
 originalOffset({ source: 'a = 1\r\n', normalizedSource: 'a = 1\n', offset: 6, }); // 7
 ```
 */
function originalOffset(
  {
    source,
    normalizedSource,
    offset,
  }: {
    readonly source: string;
    readonly normalizedSource: string;
    readonly offset: number;
  },
): number {
  /**
   Walked original offset, advanced past each normalized character and any dropped `\r`.
   */
  let original = 0;
  for (let normalized = 0; normalized < offset; normalized += 1) {
    if ((normalizedSource[normalized] === '\n') && (source[original] === '\r'))
      original += 1;
    original += 1;
  }
  return original;
}

/**
 Rewrites tightened floors in the `[catalog]` table, replacing only each entry's version token.

 @param source - `rust-catalog.toml` text

 @param results - planned results; only `TIGHT` ones change the file

 @returns text with tightened floors and every other byte unchanged

 @example
 ```ts
 rewriteCatalogFloors({ source: '[catalog]\nanyhow = ">=1"\n', results, }); // '[catalog]\nanyhow = ">=1.0.104"\n'
 ```
 */
export function rewriteCatalogFloors(
  {
    source,
    results,
  }: {
    readonly source: string;
    readonly results: readonly CargoTightenResult[]
  },
): string {
  /**
   New requirement per tightened name.
   */
  const tightened = new Map<string, CargoTightenResult>();
  for (const result of results) {
    if (result.status === 'TIGHT')
      tightened.set(
        result.name,
        result,
      );
  }
  /**
   Parsed document used to find each entry by its TOML-decoded name, whatever its key quoting.
   */
  const parsed = parseTomlEdit({ source, },);
  /**
   Source edits to apply once every planned write is resolved.
   */
  const edits: SourceEdit[] = [];
  /**
   Names of tightened entries whose requirement token could not be found, so
   the run fails instead of reporting success while the file stays unchanged.
   */
  const unwritten: string[] = [];
  for (const change of tightened.values()) {
    /**
     Materialized catalog entry: a requirement string or an inline table with `version`.
     */
    const entry = tomlGetValue({
      edit: parsed,
      path: [
        'catalog',
        change.name,
      ],
    },);
    /**
     Path to the requirement string, or `undefined` when the entry is missing or has no string version.
     */
    const valuePath = (typeof entry) === 'string'
      ? [
        'catalog',
        change.name,
      ]
      : isEntryWithStringVersion(entry,)
        ? [
          'catalog',
          change.name,
          'version',
        ]
        : undefined;
    if (valuePath === undefined) {
      unwritten.push(change.name,);
      continue;
    }
    /**
     Parse-time node giving the requirement literal's source range.
     */
    const node = tomlGetNode({
      edit: parsed,
      path: valuePath,
    },);
    if ((!('type' in node))
      || (node.type !== 'TOMLValue')
      || (node.kind !== 'string')) {
      unwritten.push(change.name,);
      continue;
    }
    /**
     Start of the requirement literal in the original source.
     */
    const start = (parsed.source === source)
      ? node.range[0]
      : originalOffset({
        source,
        normalizedSource: parsed.source,
        offset: node.range[0],
      },);
    /**
     End of the requirement literal in the original source.
     */
    const end = (parsed.source === source)
      ? node.range[1]
      : originalOffset({
        source,
        normalizedSource: parsed.source,
        offset: node.range[1],
      },);
    /**
     Raw TOML string literal for the requirement.
     */
    const raw = source.slice(
      start,
      end,
    );
    /**
     Rewritten literal, or the sentinel when no accepted spelling held the token.
     */
    const replaced = replaceRequirement({
      raw,
      oldRequirement: change.oldRequirement,
      newRequirement: change.newRequirement,
    },);
    if ((replaced === REQUIREMENT_NOT_FOUND) || (replaced === raw)) {
      unwritten.push(change.name,);
      continue;
    }
    edits.push({
      start,
      end,
      text: replaced,
    },);
  }
  if (unwritten.length > 0) {
    throw new Error(
      `catalog-tighten could not rewrite ${unwritten.join(', ',)} in rust-catalog.toml: the entry or its requirement token is missing or not spelled as a plain TOML string; refusing to report a write that changed nothing`,
    );
  }
  /**
   Source after applying edits from the end backward so earlier offsets stay valid.
   */
  let rewritten = source;
  for (const edit of edits.toSorted(function byDescendingStart(
    left: SourceEdit,
    right: SourceEdit,
  ): number {
    return right.start - left.start;
  },)) {
    rewritten = `${rewritten.slice(
      0,
      edit.start,
    )}${edit.text}${rewritten.slice(edit.end,)}`;
  }
  return rewritten;
}

//endregion Rewrite
