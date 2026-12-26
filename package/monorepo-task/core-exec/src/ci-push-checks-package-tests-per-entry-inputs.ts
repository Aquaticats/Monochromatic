/**
 What a change of an input the package tests check reads by its content reaches: the entries of `sandbox-deps.json`, one
 per package; the entries of `unit_test_exempt_packages.json`, one per package; and the `catalog` entries of
 `pnpm-workspace.yaml`, one per tool.

 Anything the check cannot read answers `all`, so a malformed input tests every package rather than nothing.

 Imports only `node:` modules and sibling files that do, because the plan runs with the runner's own Node.

 @module
 */

import { lockFileOf, } from './ci-push-checks-per-package-lock-layout.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';

//region Constants

/**
 The indentation of one entry of the `catalog` section, as `  'tinytool': '>=1.0.0'`.
 */
const CATALOG_ENTRY_INDENT = 2;

/**
 The indentation of a dependency list inside a lock importer, as `    devDependencies:`.
 */
const DEPENDENCY_LIST_INDENT = 4;

/**
 The indentation of one dependency's name inside a dependency list, as `      tinytool:`.
 */
const DEPENDENCY_NAME_INDENT = 6;

/**
 The indentation of one field of a dependency, as `        specifier: 'catalog:'`.
 */
const DEPENDENCY_FIELD_INDENT = 8;

//endregion Constants

//region Shapes

/**
 What a change of one entry reaches: either every package, with why, or the package folders whose entries changed.
 */
export type EntryImpact =
  | {
    /**
     Whether every package can have changed.
     */
    readonly all: true;
    /**
     Why, in words a reader of the run's log acts on.
     */
    readonly reason: string;
  }
    | {
    /**
     Whether every package can have changed.
     */
      readonly all: false;
    /**
     The package folders whose entries changed, ordered.
     */
      readonly folders: readonly string[];
    };

/**
 The root importer pnpm names by `.`, whose dependencies every package can reach by looking up the folders above it.
 */
const ROOT_IMPORTER = '.';

/**
 The dependency sections of an importer whose catalog tools pnpm reads.
 */
const DEPENDENCY_LISTS: ReadonlySet<string> = new Set([
  'dependencies',
  'devDependencies',
  'optionalDependencies',
],);

//endregion Shapes

//region Reading JSON inputs

/**
 One text parsed as a JSON object, or nothing when it is not one.

 @param text - the text

 @returns the object, or nothing for text that is no JSON object

 @example
 ```ts
 parsedObjectOf('{}'); // {}
 ```
 */
function parsedObjectOf(text: string,): Readonly<Record<string, unknown>> | undefined {
  try {
    /**
     The parsed value.
     */
    const parsed: unknown = JSON.parse(text,);
    if (((typeof parsed) !== 'object') || (parsed === null) || Array.isArray(parsed,)) return undefined;
    return parsed as Readonly<Record<string, unknown>>;
  }
  catch (error) {
    // A file that is not JSON answers `all`, which the caller reads as every package.
    void String(error,);
    return undefined;
  }
}

/**
 One property of a parsed object as an object, or nothing when it is not one.

 @param value - the property's value

 @returns the object, or nothing

 @example
 ```ts
 recordOf({}); // {}
 ```
 */
function recordOf(value: unknown,): Readonly<Record<string, unknown>> | undefined {
  if (((typeof value) !== 'object') || (value === null) || Array.isArray(value,)) return undefined;
  return value as Readonly<Record<string, unknown>>;
}

/**
 The keys whose entry differs between two objects, those only one holds included.

 @param before - the earlier object

 @param after - the later object

 @returns each differing key

 @example
 ```ts
 changedKeysOf({ before: { a: 1 }, after: { a: 2 } }); // ['a']
 ```
 */
function changedKeysOf({
  before,
  after,
}: {
  readonly before: Readonly<Record<string, unknown>>;
  readonly after: Readonly<Record<string, unknown>>;
},): readonly string[] {
  return [...new Set([
    ...Object.keys(before,),
    ...Object.keys(after,),
  ],),].filter(function differs(key: string,): boolean {
    return JSON.stringify(before[key],) !== JSON.stringify(after[key],);
  },);
}

/**
 What a change of `sandbox-deps.json`'s entries reaches.

 @param before - the manifest at the start of the range

 @param after - the manifest at the commit under test

 @returns the packages whose entries changed, or every package when the root entry moved or the manifest cannot be read

 @example
 ```ts
 sandboxDepsImpactOf({ before: '{"packages":{}}', after: '{"packages":{}}' }); // { all: false, folders: [] }
 ```
 */
export function sandboxDepsImpactOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): EntryImpact {
  /**
   The manifest at each end.
   */
  const [earlier, later,] = [
    parsedObjectOf(before,),
    parsedObjectOf(after,),
  ];
  if ((earlier === undefined) || (later === undefined)) return {
    all: true,
    reason: 'sandbox-deps.json could not be read as its packages',
  };
  /**
   Each package's entry at each end.
   */
  const [earlierPackages, laterPackages,] = [
    recordOf(earlier.packages,),
    recordOf(later.packages,),
  ];
  if ((earlierPackages === undefined) || (laterPackages === undefined)) return {
    all: true,
    reason: 'sandbox-deps.json could not be read as its packages',
  };
  /**
   The package folders whose entries changed.
   */
  const folders: string[] = [];
  for (const key of changedKeysOf({
    before: earlierPackages,
    after: laterPackages,
  },)) {
    if (key === ROOT_IMPORTER) return {
      all: true,
      reason: 'sandbox-deps.json changed the root entry, whose dependencies every package can reach',
    };
    if (!isPackageFolder(key,)) return {
      all: true,
      reason: `sandbox-deps.json changed ${key}, which is no package folder`,
    };
    folders.push(key,);
  }
  return {
    all: false,
    folders: folders.toSorted(),
  };
}

/**
 What a change of `unit_test_exempt_packages.json`'s entries reaches.

 @param before - the list at the start of the range

 @param after - the list at the commit under test

 @returns the packages whose entries changed, or every package when the list cannot be read

 @example
 ```ts
 unitTestExemptImpactOf({ before: '{}', after: '{}' }); // { all: false, folders: [] }
 ```
 */
export function unitTestExemptImpactOf({
  before,
  after,
}: {
  readonly before: string;
  readonly after: string;
},): EntryImpact {
  /**
   The list at each end.
   */
  const [earlier, later,] = [
    parsedObjectOf(before,),
    parsedObjectOf(after,),
  ];
  if ((earlier === undefined) || (later === undefined)) return {
    all: true,
    reason: 'unit_test_exempt_packages.json could not be read as JSON, so every package\'s test run fails',
  };
  return {
    all: false,
    folders: changedKeysOf({
      before: earlier,
      after: later,
    },)
      .filter(isPackageFolder,)
      .toSorted(),
  };
}

//endregion Reading JSON inputs

//region Reading pnpm-workspace.yaml and the lock

/**
 One value without the quotes YAML puts around a scalar.

 @param text - the scalar's text

 @returns the text without its surrounding single or double quotes

 @example
 ```ts
 unquoted("'catalog:'"); // 'catalog:'
 ```
 */
function unquoted(text: string,): string {
  if ((text.length < 2)
    || (((!text.startsWith('\'',)) || (!text.endsWith('\'',)))
      && ((!text.startsWith('"',)) || (!text.endsWith('"',))))) return text;
  return text.slice(
    1,
    -1,
  );
}

/**
 One top-level section of `pnpm-workspace.yaml`: its lines and, for the catalog, its entries by tool.

 @param text - the file's text

 @returns each section's lines and the catalog's entries, or nothing for a file with no sections

 @example
 ```ts
 workspaceSectionsOf("catalog:\\n  'tinytool': '>=1.0.0'\\n");
 ```
 */
function workspaceSectionsOf(text: string,): {
  readonly sections: ReadonlyMap<string, readonly string[]>;
  readonly catalog: ReadonlyMap<string, string> | undefined;
} {
  /**
   Each section's lines by its name.
   */
  const sections = new Map<string, string[]>();
  /**
   The catalog's entries by tool name.
   */
  const catalog = new Map<string, string>();
  /**
   Whether every entry of the catalog could be read.
   */
  const catalogReadable = { value: true, };
  /**
   The section the line read now belongs to.
   */
  let current = '';
  for (const line of text.split('\n',)) {
    /**
     The line without leading spaces.
     */
    const trimmed = line.trimStart();
    if ((trimmed === '') || trimmed.startsWith('#')) {
      sections.get(current,)
        ?.push(line,);
      continue;
    }
    /**
     How many spaces start the line.
     */
    const indent = line.length - trimmed.length;
    if (indent === 0) {
      /**
       Where the section's name ends.
       */
      const colon = line.indexOf(':',);
      if (colon === (-1)) {
        current = '';
        continue;
      }
      current = unquoted(line.slice(
        0,
        colon,
      )
        .trim(),);
      sections.set(
        current,
        [line,],
      );
      continue;
    }
    sections.get(current,)
      ?.push(line,);
    if (current !== 'catalog') continue;
    if (indent !== CATALOG_ENTRY_INDENT) {
      catalogReadable.value = false;
      continue;
    }
    /**
     Where the entry's value begins, after a quoted key or an unquoted one.
     */
    const quote = trimmed.startsWith('\'',) ? '\'' : (trimmed.startsWith('"',) ? '"' : '');
    /**
     Where the key's colon can stand.
     */
    const searchedFrom = quote === '' ? 0 : (trimmed.indexOf(
      quote,
      1,
    ) + 1);
    /**
     The colon between the tool's name and its version range.
     */
    const colon = trimmed.indexOf(
      ':',
      searchedFrom,
    );
    if (colon === (-1)) {
      catalogReadable.value = false;
      continue;
    }
    /**
     The tool's name.
     */
    const name = unquoted(trimmed.slice(
      0,
      colon,
    )
      .trim(),);
    /**
     Its version range.
     */
    const value = unquoted(trimmed.slice(colon + 1,)
      .trim(),);
    if ((name === '') || (value === '')) {
      catalogReadable.value = false;
      continue;
    }
    catalog.set(
      name,
      value,
    );
  }
  return {
    sections,
    catalog: catalogReadable.value && sections.has('catalog',) ? catalog : undefined,
  };
}

/**
 The tools one lock importer declares from the catalog.

 @param importerText - one importer's block of `pnpm-lock.yaml`

 @returns each tool name whose specifier starts with `catalog:`

 @example
 ```ts
 catalogDependenciesOf("  package/a/core:\\n    devDependencies:\\n      tinytool:\\n        specifier: 'catalog:'\\n        version: 1.0.0");
 ```
 */
function catalogDependenciesOf(importerText: string,): ReadonlySet<string> {
  /**
   The tool names found.
   */
  const names = new Set<string>();
  /**
   Whether the lines read now sit in a dependency list.
   */
  let inList = false;
  /**
   The dependency whose specifier line follows.
   */
  let pending = '';
  for (const line of importerText.split('\n',)) {
    /**
     The line without leading spaces.
     */
    const trimmed = line.trimStart();
    if ((trimmed === '') || trimmed.startsWith('#')) continue;
    /**
     How many spaces start the line.
     */
    const indent = line.length - trimmed.length;
    if (indent === DEPENDENCY_LIST_INDENT) {
      inList = trimmed.endsWith(':',)
        && DEPENDENCY_LISTS.has(unquoted(trimmed.slice(
          0,
          -1,
        ),),);
      pending = '';
      continue;
    }
    if (!inList) continue;
    if (indent === DEPENDENCY_NAME_INDENT) {
      pending = trimmed.endsWith(':',) ? unquoted(trimmed.slice(
        0,
        -1,
      ),) : '';
      continue;
    }
    if ((indent !== DEPENDENCY_FIELD_INDENT) || (pending === '')) continue;
    /**
     Where the field's name ends.
     */
    const colon = trimmed.indexOf(':',);
    if (colon === (-1)) continue;
    if (unquoted(trimmed.slice(
      0,
      colon,
    )
      .trim(),) !== 'specifier') continue;
    if (unquoted(trimmed.slice(colon + 1,)
      .trim(),).startsWith('catalog:',)) names.add(pending,);
  }
  return names;
}

/**
 What a change of `pnpm-workspace.yaml` reaches.

 @param before - the file at the start of the range

 @param after - the file at the commit under test

 @param lockText - `pnpm-lock.yaml` at the commit under test, which names each package's catalog tools

 @returns the packages declaring a changed catalog tool and their dependents' starting folders, or every package when
   the file changed outside its catalog or could not be read

 @example
 ```ts
 workspaceImpactOf({ before: 'catalog: {}', after: 'catalog: {}', lockText: '' });
 ```
 */
export function workspaceImpactOf({
  before,
  after,
  lockText,
}: {
  readonly before: string;
  readonly after: string;
  readonly lockText: string;
},): EntryImpact {
  /**
   The workspace file at each end.
   */
  const earlier = workspaceSectionsOf(before,);
  const later = workspaceSectionsOf(after,);
  if ((earlier.sections.size === 0) || (later.sections.size === 0)) return {
    all: true,
    reason: 'pnpm-workspace.yaml could not be read',
  };
  for (const name of new Set([
    ...earlier.sections
      .keys(),
    ...later.sections
      .keys(),
  ],)) {
    if (name === 'catalog') continue;
    if ((earlier.sections
      .get(name,)
      ?? []).join('\n',)
      !== (later.sections
        .get(name,)
        ?? []).join('\n',)) return {
      all: true,
      reason: `pnpm-workspace.yaml changed ${name}, which reaches every package`,
    };
  }
  if ((earlier.catalog === undefined) || (later.catalog === undefined)) return {
    all: true,
    reason: 'the catalog of pnpm-workspace.yaml could not be read',
  };
  /**
   The catalog tools whose version range changed.
   */
  const changedTools = [...new Set([
    ...earlier.catalog
      .keys(),
    ...later.catalog
      .keys(),
  ],),].filter(function differs(name: string,): boolean {
    return earlier.catalog
      ?.get(name,)
      !== later.catalog
        ?.get(name,);
  },);
  if (changedTools.length === 0) return {
    all: false,
    folders: [],
  };
  /**
   The lock read at the commit under test.
   */
  const lock = lockFileOf(lockText,);
  if (lock.importers.size === 0) return {
    all: true,
    reason: 'pnpm-workspace.yaml changed its catalog and pnpm-lock.yaml could not be read to tell which packages declare the changed tools',
  };
  /**
   The package folders declaring a changed tool from the catalog.
   */
  const folders: string[] = [];
  for (const [folder, entry,] of lock.importers) {
    /**
     The catalog tools this importer declares.
     */
    const declared = catalogDependenciesOf(entry.text,);
    if (!changedTools.some(function isDeclared(tool: string,): boolean {
      return declared.has(tool,);
    },)) continue;
    if (folder === ROOT_IMPORTER) return {
      all: true,
      reason: 'the repository root declares a changed catalog tool, which every package can reach',
    };
    if (!isPackageFolder(folder,)) return {
      all: true,
      reason: `pnpm-lock.yaml names ${folder}, which is no package folder`,
    };
    folders.push(folder,);
  }
  return {
    all: false,
    folders: folders.toSorted(),
  };
}

//endregion Reading pnpm-workspace.yaml and the lock
