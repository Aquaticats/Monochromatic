/**
 What a change of `pnpm-workspace.yaml` reaches: its `catalog` entries hold one tool each, which the packages declaring
 that tool from the catalog read, and every other setting of the file reaches every package.

 Imports only `node:` modules and sibling files that do, because the check chooser runs with the runner's own Node.

 @module
 */

import { lockFileOf, } from './ci-push-checks-per-package-lock-layout.ts';
import { isPackageFolder, } from './ci-push-checks-per-package-record-state.ts';
import { namedListOf, } from './ci-push-checks-reason-lists.ts';
import {
  ROOT_IMPORTER,
  type EntryImpact,
} from './ci-push-checks-package-tests-entry-impact.ts';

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

/**
 The dependency sections of an importer whose catalog tools pnpm reads.
 */
const DEPENDENCY_LISTS: ReadonlySet<string> = new Set([
  'dependencies',
  'devDependencies',
  'optionalDependencies',
],);

//endregion Constants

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
  readonly catalog?: ReadonlyMap<string, string>;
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
  const at = { current: '', };
  for (const line of text.split('\n',)) {
    /**
     The line without leading spaces.
     */
    const trimmed = line.trimStart();
    if ((trimmed === '') || trimmed.startsWith('#')) {
      sections.get(at.current,)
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
        at.current = '';
        continue;
      }
      at.current = unquoted(line.slice(
        0,
        colon,
      )
        .trim(),);
      sections.set(
        at.current,
        [line,],
      );
      continue;
    }
    sections.get(at.current,)
      ?.push(line,);
    if (at.current !== 'catalog') continue;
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
    ...(catalogReadable.value && sections.has('catalog',) ? { catalog, } : {}),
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
   Whether the lines read now sit in a dependency list, and the dependency whose specifier line follows.
   */
  const at = {
    inList: false,
    pending: '',
  };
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
      at.inList = trimmed.endsWith(':',)
        && DEPENDENCY_LISTS.has(
          unquoted(trimmed.slice(
            0,
            -1,
          ),),
        );
      at.pending = '';
      continue;
    }
    if (!at.inList) continue;
    if (indent === DEPENDENCY_NAME_INDENT) {
      at.pending = trimmed.endsWith(':',) ? unquoted(trimmed.slice(
        0,
        -1,
      ),) : '';
      continue;
    }
    if ((indent !== DEPENDENCY_FIELD_INDENT) || (at.pending === '')) continue;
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
      .trim(),)
      .startsWith('catalog:',)) names.add(at.pending,);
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
  /**
   The workspace file at the commit under test.
   */
  const later = workspaceSectionsOf(after,);
  /**
   The sections of `pnpm-workspace.yaml` at the start of the range.
   */
  const earlierSections = earlier.sections;
  /**
   The sections of `pnpm-workspace.yaml` at the commit under test.
   */
  const laterSections = later.sections;
  if ((earlierSections.size === 0) || (laterSections.size === 0)) return {
    all: true,
    reason: 'pnpm-workspace.yaml could not be read',
  };
  for (const name of new Set([
    ...earlierSections.keys(),
    ...laterSections.keys(),
  ],)) {
    if (name === 'catalog') continue;
    /**
     The earlier lines of this section.
     */
    const earlierLines = earlierSections.get(name,) ?? [];
    /**
     The later lines of this section.
     */
    const laterLines = laterSections.get(name,) ?? [];
    if (earlierLines.join('\n',) !== laterLines.join('\n',)) return {
      all: true,
      reason: `pnpm-workspace.yaml changed its ${name} section, which reaches every package`,
    };
  }
  if ((earlier.catalog === undefined) || (later.catalog === undefined)) return {
    all: true,
    reason: 'the catalog of pnpm-workspace.yaml could not be read',
  };
  /**
   The catalog entries at each end.
   */
  const earlierCatalog = earlier.catalog;
  /**
   The catalog entries at the commit under test.
   */
  const laterCatalog = later.catalog;
  /**
   The catalog tools whose version range changed.
   */
  const changedTools = [...new Set([
    ...earlierCatalog.keys(),
    ...laterCatalog.keys(),
  ],),].filter(function differs(name: string,): boolean {
    return earlierCatalog.get(name,) !== laterCatalog.get(name,);
  },);
  if (changedTools.length === 0) return {
    all: false,
    folders: [],
  };
  /**
   The lock read at the commit under test.
   */
  const lock = lockFileOf(lockText,);
  /**
   The lock's importer entries, one per package folder and the root.
   */
  const { importers, } = lock;
  if (importers.size === 0) return {
    all: true,
    reason: `pnpm-workspace.yaml changed the catalog entries ${namedListOf(changedTools,)}, and pnpm-lock.yaml could not be read to tell which packages declare them`,
  };
  /**
   The package folders declaring a changed tool from the catalog.
   */
  const folders: string[] = [];
  for (const [folder, entry,] of importers) {
    /**
     The catalog tools this importer declares.
     */
    const declared = catalogDependenciesOf(entry.text,);
    if (!changedTools.some(function isDeclared(tool: string,): boolean {
      return declared.has(tool,);
    },)) continue;
    if (folder === ROOT_IMPORTER) {
      /**
       The changed catalog tools the root importer declares.
       */
      const declaredChanged = changedTools.filter(function isDeclared(tool: string,): boolean {
        return declared.has(tool,);
      },);
      return {
        all: true,
        reason: `pnpm-workspace.yaml changed the catalog entries ${namedListOf(declaredChanged,)}, which the repository root declares, so every package can reach them`,
      };
    }
    if (!isPackageFolder(folder,)) return {
      all: true,
      reason: `pnpm-workspace.yaml changed the catalog entries ${namedListOf(changedTools,)}, and pnpm-lock.yaml names ${folder}, which is no package folder`,
    };
    folders.push(folder,);
  }
  return {
    all: false,
    folders: folders.toSorted(),
  };
}

//endregion Reading pnpm-workspace.yaml and the lock
